//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_header`'s chunk of every lane.
pub(super) unsafe fn i88c5016b387b1a16(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i929488f70ef4e73d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `named_blocks_named_blocks`'s chunk of every lane.
pub(super) unsafe fn i8947ded968b6ebbf(cx: Cx) {
	let mut v10: R<2>;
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
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v88: u32;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v142: R<2>;
	let mut v139: u32;
	let mut v140: bool;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: bool;
	let mut v143: bool;
	let mut v151: R<2>;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<2>;
	let mut v177: u32;
	let mut v178: u32;
	let mut v179: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v645: u32;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v649: u32;
	let mut v653: u32;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: u32;
	let mut v225: bool;
	let mut v650: u32;
	let mut v659: u32;
	let mut v227: R<4>;
	let mut v229: R<4>;
	let mut v231: R<2>;
	let mut v232: u32;
	let mut v235: R<4>;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v661: bool;
	let mut v237: R<2>;
	let mut v258: R<2>;
	let mut v286: R<4>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: u32;
	let mut v663: u32;
	let mut v748: u32;
	let mut v749: u32;
	let mut v238: R<2>;
	let mut v239: u32;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v259: R<2>;
	let mut v261: R<4>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v266: u32;
	let mut v268: R<4>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v667: u32;
	let mut v751: bool;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v279: R<4>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v310: R<4>;
	let mut v311: R<2>;
	let mut v668: R<4>;
	let mut v673: R<2>;
	let mut v746: u32;
	let mut v753: R<4>;
	let mut v756: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v765: R<4>;
	let mut v766: R<4>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v777: R<2>;
	let mut v780: R<4>;
	let mut v783: R<2>;
	let mut v784: R<4>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: u32;
	let mut v409: R<4>;
	let mut v411: R<4>;
	let mut v413: R<2>;
	let mut v414: u32;
	let mut v417: R<4>;
	let mut v460: R<2>;
	let mut v461: u32;
	let mut v674: bool;
	let mut v794: R<4>;
	let mut v799: R<2>;
	let mut v800: u32;
	let mut v797: R<4>;
	let mut v834: R<2>;
	let mut v835: u32;
	let mut v970: u64;
	let mut v975: u64;
	let mut v419: R<2>;
	let mut v440: R<2>;
	let mut v462: R<4>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: u32;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v333: R<2>;
	let mut v334: u32;
	let mut v676: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: bool;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v811: u32;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v843: R<2>;
	let mut v845: R<2>;
	let mut v846: u32;
	let mut v420: R<2>;
	let mut v421: u32;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v437: u32;
	let mut v441: R<2>;
	let mut v443: R<4>;
	let mut v446: R<4>;
	let mut v447: R<2>;
	let mut v448: u32;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v346: u32;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: bool;
	let mut v741: u32;
	let mut v815: R<2>;
	let mut v817: R<4>;
	let mut v820: R<4>;
	let mut v821: R<2>;
	let mut v822: u32;
	let mut v824: R<4>;
	let mut v852: R<2>;
	let mut v853: bool;
	let mut v456: R<4>;
	let mut v584: u32;
	let mut v585: R<2>;
	let mut v486: R<4>;
	let mut v487: R<2>;
	let mut v350: R<4>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v358: R<4>;
	let mut v359: R<2>;
	let mut v390: u32;
	let mut v365: R<4>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v374: R<4>;
	let mut v378: u32;
	let mut v692: R<2>;
	let mut v698: R<2>;
	let mut v696: R<2>;
	let mut v827: R<4>;
	let mut v828: R<4>;
	let mut v832: bool;
	let mut v857: R<4>;
	let mut v858: R<2>;
	let mut v985: u32;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v329: R<4>;
	let mut v330: R<4>;
	let mut v381: u32;
	let mut v382: u32;
	let mut v954: R<2>;
	let mut v957: R<2>;
	let mut v989: u32;
	let mut v993: u32;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v598: u64;
	let mut v600: R<2>;
	let mut v601: R<4>;
	let mut v603: R<2>;
	let mut v609: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v385: u64;
	let mut v386: u32;
	let mut v388: u32;
	let mut v703: R<2>;
	let mut v707: R<2>;
	let mut v705: R<2>;
	let mut v963: R<4>;
	let mut v964: R<2>;
	let mut v965: u32;
	let mut v966: u32;
	let mut v968: u32;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v880: R<2>;
	let mut v881: u32;
	let mut v990: u32;
	let mut v999: u32;
	let mut v610: u32;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v521: u32;
	let mut v401: u32;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v882: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v888: R<2>;
	let mut v890: R<2>;
	let mut v891: u32;
	let mut v1001: bool;
	let mut v614: bool;
	let mut v525: R<4>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v565: u32;
	let mut v540: R<4>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v549: R<4>;
	let mut v553: u32;
	let mut v715: R<2>;
	let mut v717: R<4>;
	let mut v718: R<4>;
	let mut v720: R<2>;
	let mut v722: R<4>;
	let mut v723: R<4>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: bool;
	let mut v895: R<4>;
	let mut v896: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v903: R<4>;
	let mut v904: R<2>;
	let mut v935: u32;
	let mut v910: R<4>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v919: R<4>;
	let mut v923: u32;
	let mut v1003: u32;
	let mut v1088: u32;
	let mut v1089: u32;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: u64;
	let mut v619: u32;
	let mut v620: R<4>;
	let mut v622: R<2>;
	let mut v505: R<4>;
	let mut v556: u32;
	let mut v557: u32;
	let mut v876: R<4>;
	let mut v877: R<4>;
	let mut v926: u32;
	let mut v927: u32;
	let mut v1007: u32;
	let mut v1091: bool;
	let mut v628: R<4>;
	let mut v629: R<2>;
	let mut v630: u32;
	let mut v631: u32;
	let mut v632: R<4>;
	let mut v633: R<2>;
	let mut v634: u32;
	let mut v635: u32;
	let mut v636: u32;
	let mut v560: u64;
	let mut v561: u32;
	let mut v563: u32;
	let mut v735: R<2>;
	let mut v930: u64;
	let mut v931: u32;
	let mut v933: u32;
	let mut v1008: R<4>;
	let mut v1013: R<2>;
	let mut v1086: u32;
	let mut v1093: R<4>;
	let mut v1096: R<2>;
	let mut v1098: R<2>;
	let mut v1099: R<2>;
	let mut v1100: R<2>;
	let mut v1102: R<2>;
	let mut v1105: R<4>;
	let mut v1106: R<4>;
	let mut v1107: R<2>;
	let mut v1108: R<2>;
	let mut v1109: R<2>;
	let mut v1110: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1117: R<2>;
	let mut v1120: R<4>;
	let mut v1123: R<2>;
	let mut v1124: R<4>;
	let mut v1125: R<2>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1130: u32;
	let mut v576: u32;
	let mut v946: u32;
	let mut v1014: bool;
	let mut v1134: R<4>;
	let mut v1139: R<2>;
	let mut v1140: u32;
	let mut v1137: R<4>;
	let mut v1174: R<2>;
	let mut v1175: u32;
	let mut v1310: u64;
	let mut v1315: u64;
	let mut v1016: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1021: bool;
	let mut v1141: R<2>;
	let mut v1142: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1146: R<2>;
	let mut v1148: R<2>;
	let mut v1150: R<2>;
	let mut v1151: u32;
	let mut v1176: R<2>;
	let mut v1177: R<2>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1183: R<2>;
	let mut v1185: R<2>;
	let mut v1186: u32;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: bool;
	let mut v1081: u32;
	let mut v1155: R<2>;
	let mut v1157: R<4>;
	let mut v1160: R<4>;
	let mut v1161: R<2>;
	let mut v1162: u32;
	let mut v1164: R<4>;
	let mut v1192: R<2>;
	let mut v1193: bool;
	let mut v1032: R<2>;
	let mut v1038: R<2>;
	let mut v1036: R<2>;
	let mut v1167: R<4>;
	let mut v1168: R<4>;
	let mut v1172: bool;
	let mut v1197: R<4>;
	let mut v1198: R<2>;
	let mut v1294: R<2>;
	let mut v1297: R<2>;
	let mut v1043: R<2>;
	let mut v1047: R<2>;
	let mut v1045: R<2>;
	let mut v1303: R<4>;
	let mut v1304: R<2>;
	let mut v1305: u32;
	let mut v1306: u32;
	let mut v1308: u32;
	let mut v1206: R<2>;
	let mut v1207: R<2>;
	let mut v1211: R<2>;
	let mut v1212: R<2>;
	let mut v1220: R<2>;
	let mut v1221: u32;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1051: R<2>;
	let mut v1052: bool;
	let mut v1222: R<2>;
	let mut v1224: R<2>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1228: R<2>;
	let mut v1230: R<2>;
	let mut v1231: u32;
	let mut v1055: R<2>;
	let mut v1057: R<4>;
	let mut v1058: R<4>;
	let mut v1060: R<2>;
	let mut v1062: R<4>;
	let mut v1063: R<4>;
	let mut v1065: R<2>;
	let mut v1066: R<2>;
	let mut v1067: bool;
	let mut v1235: R<4>;
	let mut v1236: R<2>;
	let mut v1238: R<2>;
	let mut v1239: R<2>;
	let mut v1243: R<4>;
	let mut v1244: R<2>;
	let mut v1275: u32;
	let mut v1250: R<4>;
	let mut v1254: R<2>;
	let mut v1255: R<2>;
	let mut v1259: R<4>;
	let mut v1263: u32;
	let mut v1216: R<4>;
	let mut v1217: R<4>;
	let mut v1266: u32;
	let mut v1267: u32;
	let mut v1075: R<2>;
	let mut v1270: u64;
	let mut v1271: u32;
	let mut v1273: u32;
	let mut v1286: u32;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 2]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v54 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v78 >= v83)) {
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
	v88 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v89 = iota(cx.lid0);
	v90 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v91 = (cx.fp as u64 + 16896);
	v92 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v94 = (cx.fp as u64 + 53248);
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v16, v14, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v16, v14, v97);
			v105 = v12.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v13.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v15.wrapping_add(v114);
			v116 = v16.wrapping_add(v114);
			v117 = v88.wrapping_sub(v101);
			v119 = ceq_r(v89, splat(0u32 as u32));
			v120 = any(&v119);
			if v120 {
				'b17: {
					v122 = v43.wrapping_add(0u64);
					v127 = (((v115.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v128 = (v117 >= v127);
					if v128 {
						v142 = splat(if v128 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v139 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v140 = (v139 != 0u32);
							if v140 {
								v151 = splat(if v140 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v147 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v149 = bsl_r(v119, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
								v151 = v149;
								break 'b24;
							}
						}
						v153 = (words2(and_r(v151, splat(1)))[first(&v119)] as i32);
						v155 = bsl_r(v119, splat(if ((v153 != 0)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v142 = v155;
						break 'b17;
					}
				}
				'b27: {
					v143 = (words2(v142)[first(&v119)] != 0);
					if v143 {
						v159 = 1u32;
						break 'b27;
					} else {
						v159 = 0u32;
						break 'b27;
					}
				}
				(((v122 as u64)) as *mut u32).write_unaligned(v159);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v132 = v43.wrapping_add(0u64);
		v133 = (((v132 as u64)) as *const u32).read_unaligned();
		v134 = (v133 != 0u32);
		if v134 {
			return;
		} else {
			'b29: {
				v163 = (cx.fp as u64 + 29184);
				{ let f = [(v108 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v163 as u64) as *mut u8, 40); }
				v166 = (((v105.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v91, v166);
				v169 = (((v105.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v170 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v91, v169);
				v171 = (((v163 as u64)) as *const u64).read_unaligned();
				v172 = (v171 as u32);
				v173 = i14bbab4b666cc2d3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v91, v172);
				v174 = (words2(v173)[first(&v10)] as u32);
				if ((0u32 < v174)) {
					(v177, v178, v179) = (0u32, 0u32, 0u32);
					'l28: loop {
						'b34: {
							v180 = add_r(splat(v177 as u32), v89);
							v181 = fla(cx.fp as u64 + 32512, 12);
							zro(at((cx.fp as u64 + 32512), iota(0), 12), &v10, 12);
							{ let i = words2(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32512)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v184 = fla(cx.fp as u64 + 32516, 12);
							{ let i = words2(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32516)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v186 = fla(cx.fp as u64 + 32520, 12);
							{ let i = words2(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32520)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v188 = clt_r(v180, v173);
							v189 = v188;
							v190 = any(&v189);
							if v190 {
								v198 = idcc83c02d1cc97d4(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v189, v91, v172, v180);
								v199 = bsl_r(v189, v198, v188);
								v202 = v199;
								break 'b34;
							} else {
								v202 = v188;
								break 'b34;
							}
						}
						'b40: {
							v203 = v202;
							v204 = any(&v203);
							if v204 {
								v206 = ib08c7138cfed11c0(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v203, splat64(v91 as u64), splat64(v163 as u64), v180, v181);
								v207 = bsl_r(v203, v206, splat(0u32 as u32));
								v210 = v207;
								break 'b40;
							} else {
								v210 = splat(0u32 as u32);
								break 'b40;
							}
						}
						'b62: {
							v211 = and_r(v210, splat(1u32 as u32));
							v214 = add_r(v211, and_r(R(core::array::from_fn(|r| vshlq_u32(v210.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v217 = add_r(v214, and_r(R(core::array::from_fn(|r| vshlq_u32(v210.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v220 = and_r(v202, cne_r(and_r(v210, splat(3u32 as u32)), splat(3u32 as u32)));
							v221 = fla(cx.fp as u64 + 34048, 8);
							v222 = and_r(v89, splat(7));
							v223 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-3))));
							v224 = v90.checked_div(8u32).unwrap_or(0);
							v225 = (v224 <= 1u32);
							if v225 {
								'b54: {
									v227 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(4 * r), v.0[r]); } }
									v229 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<2> = splat(1u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
									v231 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
									v232 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
									if ((v232 < 8u32)) {
										v237 = v217;
										'l53: loop {
											v238 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
											v239 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											v240 = { let v = words2(v237); let l = words2(splat(v239 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v241 = iota(cx.lid0 % 32);
											v243 = cge_r(v241, splat(v239 as u32));
											v244 = bic_r(v10, v243);
											v245 = bsl_r(v244, v237, v240);
											v246 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
											v248 = cge_r(v222, v246);
											v250 = bsl_r(v248, add_r(v237, v245), v237);
											v251 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
											{ let v: R<2> = R(core::array::from_fn(|r| vshlq_u32(v251.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
											v254 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
											v255 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v255 < 8u32)) {
												v237 = v250;
												continue 'l53;
											} else {
												v258 = v250;
												break 'b54;
											}
										}
									} else {
										v258 = v217;
										break 'b54;
									}
								}
								v259 = { let v = words2(v258); let l = words2(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								{ let v: R<2> = v259; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(4 * r), v.0[r]); } }
								v261 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words2(iota(0)); stjf_u32(sub_r(v258, v217), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v264 = fla(cx.fp as u64 + 38148, 8);
								v265 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
								v266 = (((cx.fp as u64 + 38400).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words2(iota(0)); stjf_u32(splat(v266 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v268 = fla(cx.fp as u64 + 39424, 8);
								cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v10, 8);
								break 'b62;
							} else {
								v235 = fla(cx.fp as u64 + 38400, 4);
								(v284, v285) = (v217, 1u32);
								'l50: loop {
									v286 = fla(cx.fp as u64 + 43008, 4);
									v287 = { let v = words2(v284); let l = words2(splat(v285 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									{ let v: R<2> = v287; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
									v289 = iota(cx.lid0 % 32);
									v291 = cge_r(v289, splat(v285 as u32));
									v292 = bic_r(v10, v291);
									v293 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
									v294 = bsl_r(v292, v284, v293);
									v296 = cge_r(v222, splat(v285 as u32));
									v298 = bsl_r(v296, add_r(v284, v294), v284);
									v299 = v285.wrapping_shl(1u32 as u32);
									if ((v299 < 8u32)) {
										(v284, v285) = (v298, v299);
										continue 'l50;
									} else {
										'b71: {
											{ let v: R<2> = v298; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(4 * r), v.0[r]); } }
											v305 = ceq_r(v222, splat(7u32 as u32));
											v306 = any(&v305);
											if v306 {
												v310 = add64(splat64(v43 as u64), mul64(cat_w(v223, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v311 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
												{ let i = words2(v223); stj_u32(v305, v311, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b71;
											} else {
												break 'b71;
											}
										}
										'b123: {
											if ((v224 <= 8u32)) {
												v319 = clt_r(v222, splat(v224 as u32));
												v320 = bic_r(v10, v319);
												v324 = ld_u32(base_on(&v319, 0u64.wrapping_add((v43 as u64))), ix_on(v319, v222), 4);
												v325 = bsl_r(v320, splat(0u32 as u32), v324);
												(v333, v334) = (v325, 1u32);
												'l91: loop {
													v335 = { let v = words2(v333); let l = words2(splat(v334 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													{ let v: R<2> = v335; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
													v338 = cge_r(v289, splat(v334 as u32));
													v339 = bic_r(v10, v338);
													v340 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
													v341 = bsl_r(v339, v333, v340);
													v343 = cge_r(v222, splat(v334 as u32));
													v345 = bsl_r(v343, add_r(v333, v341), v333);
													v346 = v334.wrapping_shl(1u32 as u32);
													if ((v346 < 8u32)) {
														(v333, v334) = (v345, v346);
														continue 'l91;
													} else {
														v350 = fla(cx.fp as u64 + 38144, 8);
														v351 = sub_r(v345, v325);
														v353 = { let v = words2(v351); let l = words2(and_r(v223, splat(7u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v354 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v353, v354), v217), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v358 = fla(cx.fp as u64 + 38148, 8);
														v359 = { let v = words2(v345); let l = words2(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v359, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b123;
													}
												}
											} else {
												'b112: {
													if v120 {
														'b126: {
															if v120 {
																if ((0u32 < v224)) {
																	(v381, v382) = (0u32, 0u32);
																	'l137: loop {
																		v385 = v43.wrapping_add((((v381 as u64)).wrapping_mul(4u64)));
																		v386 = (((v385 as u64)) as *const u32).read_unaligned();
																		(((v385 as u64)) as *mut u32).write_unaligned(v382);
																		v388 = v382.wrapping_add(v386);
																		if v120 {
																			v401 = v381.wrapping_add(1u32);
																			if v120 {
																				if ((v401 < v224)) {
																					(v381, v382) = (v401, v388);
																					continue 'l137;
																				} else {
																					v390 = v388;
																					break 'b126;
																				}
																			} else {
																				v390 = v388;
																				break 'b126;
																			}
																		} else {
																			v390 = v388;
																			break 'b126;
																		}
																	}
																} else {
																	v390 = 0u32;
																	break 'b126;
																}
															} else {
																v390 = 0u32;
																break 'b126;
															}
														}
														(((v43.wrapping_add((((v224 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v390);
														break 'b112;
													} else {
														break 'b112;
													}
												}
												v365 = fla(cx.fp as u64 + 38144, 8);
												v369 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v223, 4);
												v370 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v369, v370), v217), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v374 = fla(cx.fp as u64 + 38148, 8);
												v378 = (((v43.wrapping_add((((v224 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v378 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b123;
											}
										}
										v329 = fla(cx.fp as u64 + 38144, 8);
										v330 = fla(cx.fp as u64 + 39424, 8);
										cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v10, 8);
										break 'b62;
									}
								}
							}
						}
						'b105: {
							v275 = fla(cx.fp as u64 + 39424, 8);
							v276 = fla(cx.fp as u64 + 34304, 8);
							cpy(at((cx.fp as u64 + 34304), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v10, 8);
							cpy(at((cx.fp as u64 + 34048), iota(0), 8), at((cx.fp as u64 + 34304), iota(0), 8), &v10, 8);
							v279 = fla(cx.fp as u64 + 34560, 8);
							v280 = v220;
							v281 = bic_r(v10, v280);
							v282 = bsl_r(v281, splat(0u32 as u32), splat(1u32 as u32));
							if v225 {
								'b88: {
									v409 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(4 * r), v.0[r]); } }
									v411 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<2> = splat(1u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
									v413 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
									v414 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
									if ((v414 < 8u32)) {
										v419 = v282;
										'l87: loop {
											v420 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
											v421 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											v422 = { let v = words2(v419); let l = words2(splat(v421 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v423 = iota(cx.lid0 % 32);
											v425 = cge_r(v423, splat(v421 as u32));
											v426 = bic_r(v10, v425);
											v427 = bsl_r(v426, v419, v422);
											v428 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
											v430 = cge_r(v222, v428);
											v432 = bsl_r(v430, add_r(v419, v427), v419);
											v433 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
											{ let v: R<2> = R(core::array::from_fn(|r| vshlq_u32(v433.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
											v436 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
											v437 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v437 < 8u32)) {
												v419 = v432;
												continue 'l87;
											} else {
												v440 = v432;
												break 'b88;
											}
										}
									} else {
										v440 = v282;
										break 'b88;
									}
								}
								v441 = { let v = words2(v440); let l = words2(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								{ let v: R<2> = v441; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(4 * r), v.0[r]); } }
								v443 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words2(iota(0)); stjf_u32(sub_r(v440, v282), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v446 = fla(cx.fp as u64 + 38148, 8);
								v447 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
								v448 = (((cx.fp as u64 + 38400).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words2(iota(0)); stjf_u32(splat(v448 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v10, 8);
								break 'b105;
							} else {
								v417 = fla(cx.fp as u64 + 38400, 4);
								(v460, v461) = (v282, 1u32);
								'l79: loop {
									v462 = fla(cx.fp as u64 + 43008, 4);
									v463 = { let v = words2(v460); let l = words2(splat(v461 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									{ let v: R<2> = v463; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
									v465 = iota(cx.lid0 % 32);
									v467 = cge_r(v465, splat(v461 as u32));
									v468 = bic_r(v10, v467);
									v469 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
									v470 = bsl_r(v468, v460, v469);
									v472 = cge_r(v222, splat(v461 as u32));
									v474 = bsl_r(v472, add_r(v460, v470), v460);
									v475 = v461.wrapping_shl(1u32 as u32);
									if ((v475 < 8u32)) {
										(v460, v461) = (v474, v475);
										continue 'l79;
									} else {
										'b122: {
											{ let v: R<2> = v474; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(4 * r), v.0[r]); } }
											v481 = ceq_r(v222, splat(7u32 as u32));
											v482 = any(&v481);
											if v482 {
												v486 = add64(splat64(v43 as u64), mul64(cat_w(v223, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v487 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
												{ let i = words2(v223); stj_u32(v481, v487, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b122;
											} else {
												break 'b122;
											}
										}
										'b178: {
											if ((v224 <= 8u32)) {
												v495 = clt_r(v222, splat(v224 as u32));
												v496 = bic_r(v10, v495);
												v500 = ld_u32(base_on(&v495, 0u64.wrapping_add((v43 as u64))), ix_on(v495, v222), 4);
												v501 = bsl_r(v496, splat(0u32 as u32), v500);
												(v508, v509) = (v501, 1u32);
												'l146: loop {
													v510 = { let v = words2(v508); let l = words2(splat(v509 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													{ let v: R<2> = v510; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
													v513 = cge_r(v465, splat(v509 as u32));
													v514 = bic_r(v10, v513);
													v515 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
													v516 = bsl_r(v514, v508, v515);
													v518 = cge_r(v222, splat(v509 as u32));
													v520 = bsl_r(v518, add_r(v508, v516), v508);
													v521 = v509.wrapping_shl(1u32 as u32);
													if ((v521 < 8u32)) {
														(v508, v509) = (v520, v521);
														continue 'l146;
													} else {
														v525 = fla(cx.fp as u64 + 38144, 8);
														v526 = sub_r(v520, v501);
														v528 = { let v = words2(v526); let l = words2(and_r(v223, splat(7u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v529 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v528, v529), v282), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v533 = fla(cx.fp as u64 + 38148, 8);
														v534 = { let v = words2(v520); let l = words2(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v534, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b178;
													}
												}
											} else {
												'b164: {
													if v120 {
														'b181: {
															if v120 {
																if ((0u32 < v224)) {
																	(v556, v557) = (0u32, 0u32);
																	'l195: loop {
																		v560 = v43.wrapping_add((((v556 as u64)).wrapping_mul(4u64)));
																		v561 = (((v560 as u64)) as *const u32).read_unaligned();
																		(((v560 as u64)) as *mut u32).write_unaligned(v557);
																		v563 = v557.wrapping_add(v561);
																		if v120 {
																			v576 = v556.wrapping_add(1u32);
																			if v120 {
																				if ((v576 < v224)) {
																					(v556, v557) = (v576, v563);
																					continue 'l195;
																				} else {
																					v565 = v563;
																					break 'b181;
																				}
																			} else {
																				v565 = v563;
																				break 'b181;
																			}
																		} else {
																			v565 = v563;
																			break 'b181;
																		}
																	}
																} else {
																	v565 = 0u32;
																	break 'b181;
																}
															} else {
																v565 = 0u32;
																break 'b181;
															}
														}
														(((v43.wrapping_add((((v224 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v565);
														break 'b164;
													} else {
														break 'b164;
													}
												}
												v540 = fla(cx.fp as u64 + 38144, 8);
												v544 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v223, 4);
												v545 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v544, v545), v282), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v549 = fla(cx.fp as u64 + 38148, 8);
												v553 = (((v43.wrapping_add((((v224 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v553 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b178;
											}
										}
										v505 = fla(cx.fp as u64 + 38144, 8);
										cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v10, 8);
										break 'b105;
									}
								}
							}
						}
						v456 = fla(cx.fp as u64 + 34816, 8);
						cpy(at((cx.fp as u64 + 34816), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v10, 8);
						cpy(at((cx.fp as u64 + 34560), iota(0), 8), at((cx.fp as u64 + 34816), iota(0), 8), &v10, 8);
						(v584, v585) = (0u32, splat(0u32 as u32));
						'l121: loop {
							'b145: {
								v589 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v210.0[r], vdupq_n_s32(-(((v584 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v590 = any(&v589);
								if v590 {
									v592 = ld_u32(((cx.fp as u64 + 34048)) as *const u8, iota(0), 8);
									v593 = add_r(splat(v178 as u32), v592);
									v595 = bsl_r(v589, add_r(v585, splat(1u32 as u32)), v585);
									v596 = add_r(v593, v585);
									v598 = ((v584 as u64)).wrapping_mul(4u64);
									v600 = ld_u32(((cx.fp as u64 + 32512).wrapping_add((v598 as u64))) as *const u8, iota(0), 12);
									v601 = cat_w(v600, R([vdupq_n_u32(0); 2]));
									v603 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v596));
									{ let i = words2(v603); stj_u64(v589, v601, |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v609 = v595;
									break 'b145;
								} else {
									v609 = v585;
									break 'b145;
								}
							}
							v610 = v584.wrapping_add(1u32);
							if ((v610 < 3u32)) {
								(v584, v585) = (v610, v609);
								continue 'l121;
							} else {
								'b194: {
									v614 = any(&v280);
									if v614 {
										v616 = ld_u32(((cx.fp as u64 + 34560)) as *const u8, iota(0), 8);
										v617 = add_r(splat(v179 as u32), v616);
										v618 = (cx.fp as u64 + 29204);
										v619 = (((v618 as u64)) as *const u32).read_unaligned();
										v620 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v280, v91, v172, v180, v619);
										v622 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v617));
										{ let i = words2(v622); stj_u64(v280, v620, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b194;
									} else {
										break 'b194;
									}
								}
								v628 = fla(cx.fp as u64 + 34052, 8);
								v629 = ld_u32(((cx.fp as u64 + 34052)) as *const u8, iota(0), 8);
								v630 = (((cx.fp as u64 + 34052).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v631 = v178.wrapping_add(v630);
								v632 = fla(cx.fp as u64 + 34564, 8);
								v633 = ld_u32(((cx.fp as u64 + 34564)) as *const u8, iota(0), 8);
								v634 = (((cx.fp as u64 + 34564).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v635 = v179.wrapping_add(v634);
								v636 = v177.wrapping_add(v90);
								if ((v636 < v174)) {
									(v177, v178, v179) = (v636, v631, v635);
									continue 'l28;
								} else {
									(v192, v193) = (v631, v635);
									break 'b29;
								}
							}
						}
					}
				} else {
					(v192, v193) = (0u32, 0u32);
					break 'b29;
				}
			}
			'b35: {
				if v120 {
					(((v132 as u64)) as *mut u32).write_unaligned(v192);
					break 'b35;
				} else {
					break 'b35;
				}
			}
			'b42: {
				v645 = (((v132 as u64)) as *const u32).read_unaligned();
				if ((1u32 < v645)) {
					v649 = 1u32;
					'l41: loop {
						v650 = v649.wrapping_shl(1u32 as u32);
						if ((v650 < v645)) {
							v649 = v650;
							continue 'l41;
						} else {
							v653 = v650;
							break 'b42;
						}
					}
				} else {
					v653 = 1u32;
					break 'b42;
				}
			}
			v659 = 2u32;
			'l47: loop {
				v661 = ((v659 <= v653));
				if v661 {
					'b66: {
						v663 = v659.wrapping_shr(1u32 as u32);
						if ((v663 > 0u32)) {
							v667 = v663;
							'l65: loop {
								v668 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<2> = v89; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(4 * r), v.0[r]); } }
								v673 = v10;
								'l72: loop {
									'b96: {
										v674 = any(&v673);
										if v674 {
											v676 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
											v679 = clt_r(v676, splat(v653.checked_div(2u32).unwrap_or(0) as u32));
											v680 = and_r(v673, v679);
											v681 = any(&v680);
											if v681 {
												'b127: {
													v684 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
													v685 = bsl_r(v680, { let w0 = words2(v684); let w1 = words2(splat(v667 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
													v686 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
													v687 = bsl_r(v680, { let w0 = words2(v686); let w1 = words2(splat(v667 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
													v688 = (v667 == v663);
													if v688 {
														v692 = add_r(mul_r(v685, splat(v659 as u32)), v687);
														v698 = v692;
														break 'b127;
													} else {
														v696 = add_r(mul_r(mul_r(v685, splat(2u32 as u32)), splat(v667 as u32)), v687);
														v698 = v696;
														break 'b127;
													}
												}
												'b151: {
													if v688 {
														v703 = sub_r(sub_r(add_r(mul_r(v685, splat(v659 as u32)), splat(v659 as u32)), splat(1u32 as u32)), v687);
														v707 = v703;
														break 'b151;
													} else {
														v705 = add_r(v698, splat(v667 as u32));
														v707 = v705;
														break 'b151;
													}
												}
												'b186: {
													v709 = cge_r(v707, splat(v645 as u32));
													v710 = and_r(v680, v709);
													v711 = bic_r(v680, v710);
													v712 = any(&v711);
													if v712 {
														v715 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v698));
														v717 = add64(splat64(v167 as u64), cat_w(v715, R([vdupq_n_u32(0); 2])));
														v718 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v711, v715), 1);
														v720 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v707));
														v722 = add64(splat64(v167 as u64), cat_w(v720, R([vdupq_n_u32(0); 2])));
														v723 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v711, v720), 1);
														v725 = lt64s(v723, v718);
														v726 = and_r(v711, v725);
														v727 = any(&v726);
														if v727 {
															{ let i = words2(v715); stj_u64(v726, v723, |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															{ let i = words2(v720); stj_u64(v726, v718, |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b186;
														} else {
															break 'b186;
														}
													} else {
														break 'b186;
													}
												}
												if v681 {
													v735 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
													{ let i = words2(iota(0)); stj_u32(v680, add_r(v735, splat(v90 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v673 = v680;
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
									v741 = v667.wrapping_shr(1u32 as u32);
									if ((v741 > 0u32)) {
										v667 = v741;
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
					v746 = v659.wrapping_shl(1u32 as u32);
					v659 = v746;
					continue 'l47;
				} else {
					(v748, v749) = (0u32, 0u32);
					'l59: loop {
						v751 = ((v748 < v645));
						if v751 {
							'b117: {
								v753 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<2> = add_r(splat(v748 as u32), v89); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(4 * r), v.0[r]); } }
								v756 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
								v758 = clt_r(v756, splat(v645 as u32));
								v759 = bic_r(v10, v758);
								v760 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
								v762 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v760));
								v765 = ld_u64(base_on(&v758, 0u64.wrapping_add((v167 as u64))), ix_on(v758, v762), 1);
								v766 = bsl_w(v759, splat64((0i64 as i64) as u64), v765);
								v767 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
								v768 = clt_r(v767, splat(v645 as u32));
								v769 = v768;
								v770 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
								v771 = ceq_r(v770, splat(0u32 as u32));
								v772 = v771;
								v773 = bic_r(v769, v772);
								v774 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
								v777 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v774, splat(1u32 as u32))));
								v780 = ld_u64(base_on(&v773, 0u64.wrapping_add((v167 as u64))), ix_on(v773, v777), 1);
								v783 = and_r(v768, orr_r(v771, ne64(v780, v766)));
								v784 = fla(cx.fp as u64 + 39168, 8);
								v785 = v783;
								v786 = bic_r(v10, v785);
								v787 = bsl_r(v786, splat(0u32 as u32), splat(1u32 as u32));
								v788 = and_r(v89, splat(7));
								v789 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-3))));
								v790 = v90.checked_div(8u32).unwrap_or(0);
								if ((v790 <= 1u32)) {
									v794 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
									(v799, v800) = (v787, 1u32);
									'l84: loop {
										v801 = { let v = words2(v799); let l = words2(splat(v800 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
										v802 = iota(cx.lid0 % 32);
										v804 = cge_r(v802, splat(v800 as u32));
										v805 = bic_r(v10, v804);
										v806 = bsl_r(v805, v799, v801);
										v808 = cge_r(v788, splat(v800 as u32));
										v810 = bsl_r(v808, add_r(v799, v806), v799);
										v811 = v800.wrapping_shl(1u32 as u32);
										if ((v811 < 8u32)) {
											(v799, v800) = (v810, v811);
											continue 'l84;
										} else {
											v815 = { let v = words2(v810); let l = words2(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
											{ let v: R<2> = v815; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
											v817 = fla(cx.fp as u64 + 42752, 8);
											{ let i = words2(iota(0)); stjf_u32(sub_r(v810, v787), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v820 = fla(cx.fp as u64 + 42756, 8);
											v821 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
											v822 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words2(iota(0)); stjf_u32(splat(v822 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v824 = fla(cx.fp as u64 + 44032, 8);
											cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v10, 8);
											break 'b117;
										}
									}
								} else {
									v797 = fla(cx.fp as u64 + 43008, 4);
									(v834, v835) = (v787, 1u32);
									'l85: loop {
										v836 = { let v = words2(v834); let l = words2(splat(v835 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
										v837 = iota(cx.lid0 % 32);
										v839 = cge_r(v837, splat(v835 as u32));
										v840 = bic_r(v10, v839);
										v841 = bsl_r(v840, v834, v836);
										v843 = cge_r(v788, splat(v835 as u32));
										v845 = bsl_r(v843, add_r(v834, v841), v834);
										v846 = v835.wrapping_shl(1u32 as u32);
										if ((v846 < 8u32)) {
											(v834, v835) = (v845, v846);
											continue 'l85;
										} else {
											'b130: {
												{ let v: R<2> = v845; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
												v852 = ceq_r(v788, splat(7u32 as u32));
												v853 = any(&v852);
												if v853 {
													v857 = add64(splat64(v43 as u64), mul64(cat_w(v789, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v858 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
													{ let i = words2(v789); stj_u32(v852, v858, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b130;
												} else {
													break 'b130;
												}
											}
											'b187: {
												if ((v790 <= 8u32)) {
													v866 = clt_r(v788, splat(v790 as u32));
													v867 = bic_r(v10, v866);
													v871 = ld_u32(base_on(&v866, 0u64.wrapping_add((v43 as u64))), ix_on(v866, v788), 4);
													v872 = bsl_r(v867, splat(0u32 as u32), v871);
													(v880, v881) = (v872, 1u32);
													'l152: loop {
														v882 = { let v = words2(v880); let l = words2(splat(v881 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
														v884 = cge_r(v837, splat(v881 as u32));
														v885 = bic_r(v10, v884);
														v886 = bsl_r(v885, v880, v882);
														v888 = cge_r(v788, splat(v881 as u32));
														v890 = bsl_r(v888, add_r(v880, v886), v880);
														v891 = v881.wrapping_shl(1u32 as u32);
														if ((v891 < 8u32)) {
															(v880, v881) = (v890, v891);
															continue 'l152;
														} else {
															v895 = fla(cx.fp as u64 + 42752, 8);
															v896 = sub_r(v890, v872);
															v898 = { let v = words2(v896); let l = words2(and_r(v789, splat(7u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
															v899 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
															{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v898, v899), v787), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v903 = fla(cx.fp as u64 + 42756, 8);
															v904 = { let v = words2(v890); let l = words2(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
															{ let i = words2(iota(0)); stjf_u32(v904, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b187;
														}
													}
												} else {
													'b173: {
														if v120 {
															'b190: {
																if v120 {
																	if ((0u32 < v790)) {
																		(v926, v927) = (0u32, 0u32);
																		'l198: loop {
																			v930 = v43.wrapping_add((((v926 as u64)).wrapping_mul(4u64)));
																			v931 = (((v930 as u64)) as *const u32).read_unaligned();
																			(((v930 as u64)) as *mut u32).write_unaligned(v927);
																			v933 = v927.wrapping_add(v931);
																			if v120 {
																				v946 = v926.wrapping_add(1u32);
																				if v120 {
																					if ((v946 < v790)) {
																						(v926, v927) = (v946, v933);
																						continue 'l198;
																					} else {
																						v935 = v933;
																						break 'b190;
																					}
																				} else {
																					v935 = v933;
																					break 'b190;
																				}
																			} else {
																				v935 = v933;
																				break 'b190;
																			}
																		}
																	} else {
																		v935 = 0u32;
																		break 'b190;
																	}
																} else {
																	v935 = 0u32;
																	break 'b190;
																}
															}
															(((v43.wrapping_add((((v790 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v935);
															break 'b173;
														} else {
															break 'b173;
														}
													}
													v910 = fla(cx.fp as u64 + 42752, 8);
													v914 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v789, 4);
													v915 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
													{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v914, v915), v787), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v919 = fla(cx.fp as u64 + 42756, 8);
													v923 = (((v43.wrapping_add((((v790 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words2(iota(0)); stjf_u32(splat(v923 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b187;
												}
											}
											v876 = fla(cx.fp as u64 + 42752, 8);
											v877 = fla(cx.fp as u64 + 44032, 8);
											cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v10, 8);
											break 'b117;
										}
									}
								}
							}
							'b140: {
								v827 = fla(cx.fp as u64 + 44032, 8);
								v828 = fla(cx.fp as u64 + 39424, 8);
								cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 44032), iota(0), 8), &v10, 8);
								cpy(at((cx.fp as u64 + 39168), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v10, 8);
								v832 = any(&v785);
								if v832 {
									v954 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
									v957 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v749 as u32), v954)));
									{ let i = words2(v957); stj_u64(v785, v766, |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b140;
								} else {
									break 'b140;
								}
							}
							v963 = fla(cx.fp as u64 + 39172, 8);
							v964 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
							v965 = (((cx.fp as u64 + 39172).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
							v966 = v749.wrapping_add(v965);
							v968 = v748.wrapping_add(v90);
							(v748, v749) = (v968, v966);
							continue 'l59;
						} else {
							'b86: {
								if v120 {
									v970 = v167.wrapping_add(320u64);
									(((v970 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v749)) as u64)));
									v975 = v167.wrapping_add(328u64);
									(((v975 as u64)) as *mut u64).write_unaligned(((v749 as u64)));
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b120: {
								if v120 {
									(((v132 as u64)) as *mut u32).write_unaligned(v193);
									break 'b120;
								} else {
									break 'b120;
								}
							}
							'b144: {
								v985 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((1u32 < v985)) {
									v989 = 1u32;
									'l143: loop {
										v990 = v989.wrapping_shl(1u32 as u32);
										if ((v990 < v985)) {
											v989 = v990;
											continue 'l143;
										} else {
											v993 = v990;
											break 'b144;
										}
									}
								} else {
									v993 = 1u32;
									break 'b144;
								}
							}
							v999 = 2u32;
							'l157: loop {
								v1001 = ((v999 <= v993));
								if v1001 {
									'b200: {
										v1003 = v999.wrapping_shr(1u32 as u32);
										if ((v1003 > 0u32)) {
											v1007 = v1003;
											'l199: loop {
												v1008 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<2> = v89; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(4 * r), v.0[r]); } }
												v1013 = v10;
												'l209: loop {
													'b228: {
														v1014 = any(&v1013);
														if v1014 {
															v1016 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
															v1019 = clt_r(v1016, splat(v993.checked_div(2u32).unwrap_or(0) as u32));
															v1020 = and_r(v1013, v1019);
															v1021 = any(&v1020);
															if v1021 {
																'b240: {
																	v1024 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
																	v1025 = bsl_r(v1020, { let w0 = words2(v1024); let w1 = words2(splat(v1007 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
																	v1026 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
																	v1027 = bsl_r(v1020, { let w0 = words2(v1026); let w1 = words2(splat(v1007 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
																	v1028 = (v1007 == v1003);
																	if v1028 {
																		v1032 = add_r(mul_r(v1025, splat(v999 as u32)), v1027);
																		v1038 = v1032;
																		break 'b240;
																	} else {
																		v1036 = add_r(mul_r(mul_r(v1025, splat(2u32 as u32)), splat(v1007 as u32)), v1027);
																		v1038 = v1036;
																		break 'b240;
																	}
																}
																'b249: {
																	if v1028 {
																		v1043 = sub_r(sub_r(add_r(mul_r(v1025, splat(v999 as u32)), splat(v999 as u32)), splat(1u32 as u32)), v1027);
																		v1047 = v1043;
																		break 'b249;
																	} else {
																		v1045 = add_r(v1038, splat(v1007 as u32));
																		v1047 = v1045;
																		break 'b249;
																	}
																}
																'b262: {
																	v1049 = cge_r(v1047, splat(v985 as u32));
																	v1050 = and_r(v1020, v1049);
																	v1051 = bic_r(v1020, v1050);
																	v1052 = any(&v1051);
																	if v1052 {
																		v1055 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1038));
																		v1057 = add64(splat64(v170 as u64), cat_w(v1055, R([vdupq_n_u32(0); 2])));
																		v1058 = ld_u64((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v1051, v1055), 1);
																		v1060 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1047));
																		v1062 = add64(splat64(v170 as u64), cat_w(v1060, R([vdupq_n_u32(0); 2])));
																		v1063 = ld_u64((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v1051, v1060), 1);
																		v1065 = lt64s(v1063, v1058);
																		v1066 = and_r(v1051, v1065);
																		v1067 = any(&v1066);
																		if v1067 {
																			{ let i = words2(v1055); stj_u64(v1066, v1063, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			{ let i = words2(v1060); stj_u64(v1066, v1058, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			break 'b262;
																		} else {
																			break 'b262;
																		}
																	} else {
																		break 'b262;
																	}
																}
																if v1021 {
																	v1075 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
																	{ let i = words2(iota(0)); stj_u32(v1020, add_r(v1075, splat(v90 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	v1013 = v1020;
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
													v1081 = v1007.wrapping_shr(1u32 as u32);
													if ((v1081 > 0u32)) {
														v1007 = v1081;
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
									v1086 = v999.wrapping_shl(1u32 as u32);
									v999 = v1086;
									continue 'l157;
								} else {
									(v1088, v1089) = (0u32, 0u32);
									'l193: loop {
										v1091 = ((v1088 < v985));
										if v1091 {
											'b237: {
												v1093 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<2> = add_r(splat(v1088 as u32), v89); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(4 * r), v.0[r]); } }
												v1096 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
												v1098 = clt_r(v1096, splat(v985 as u32));
												v1099 = bic_r(v10, v1098);
												v1100 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
												v1102 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1100));
												v1105 = ld_u64(base_on(&v1098, 0u64.wrapping_add((v170 as u64))), ix_on(v1098, v1102), 1);
												v1106 = bsl_w(v1099, splat64((0i64 as i64) as u64), v1105);
												v1107 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
												v1108 = clt_r(v1107, splat(v985 as u32));
												v1109 = v1108;
												v1110 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
												v1111 = ceq_r(v1110, splat(0u32 as u32));
												v1112 = v1111;
												v1113 = bic_r(v1109, v1112);
												v1114 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(4 * r))));
												v1117 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1114, splat(1u32 as u32))));
												v1120 = ld_u64(base_on(&v1113, 0u64.wrapping_add((v170 as u64))), ix_on(v1113, v1117), 1);
												v1123 = and_r(v1108, orr_r(v1111, ne64(v1120, v1106)));
												v1124 = fla(cx.fp as u64 + 39168, 8);
												v1125 = v1123;
												v1126 = bic_r(v10, v1125);
												v1127 = bsl_r(v1126, splat(0u32 as u32), splat(1u32 as u32));
												v1128 = and_r(v89, splat(7));
												v1129 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-3))));
												v1130 = v90.checked_div(8u32).unwrap_or(0);
												if ((v1130 <= 1u32)) {
													v1134 = fla(cx.fp as u64 + 43008, 4);
													{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
													(v1139, v1140) = (v1127, 1u32);
													'l220: loop {
														v1141 = { let v = words2(v1139); let l = words2(splat(v1140 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
														v1142 = iota(cx.lid0 % 32);
														v1144 = cge_r(v1142, splat(v1140 as u32));
														v1145 = bic_r(v10, v1144);
														v1146 = bsl_r(v1145, v1139, v1141);
														v1148 = cge_r(v1128, splat(v1140 as u32));
														v1150 = bsl_r(v1148, add_r(v1139, v1146), v1139);
														v1151 = v1140.wrapping_shl(1u32 as u32);
														if ((v1151 < 8u32)) {
															(v1139, v1140) = (v1150, v1151);
															continue 'l220;
														} else {
															v1155 = { let v = words2(v1150); let l = words2(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
															{ let v: R<2> = v1155; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
															v1157 = fla(cx.fp as u64 + 42752, 8);
															{ let i = words2(iota(0)); stjf_u32(sub_r(v1150, v1127), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1160 = fla(cx.fp as u64 + 42756, 8);
															v1161 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
															v1162 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words2(iota(0)); stjf_u32(splat(v1162 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1164 = fla(cx.fp as u64 + 44032, 8);
															cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v10, 8);
															break 'b237;
														}
													}
												} else {
													v1137 = fla(cx.fp as u64 + 43008, 4);
													(v1174, v1175) = (v1127, 1u32);
													'l221: loop {
														v1176 = { let v = words2(v1174); let l = words2(splat(v1175 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
														v1177 = iota(cx.lid0 % 32);
														v1179 = cge_r(v1177, splat(v1175 as u32));
														v1180 = bic_r(v10, v1179);
														v1181 = bsl_r(v1180, v1174, v1176);
														v1183 = cge_r(v1128, splat(v1175 as u32));
														v1185 = bsl_r(v1183, add_r(v1174, v1181), v1174);
														v1186 = v1175.wrapping_shl(1u32 as u32);
														if ((v1186 < 8u32)) {
															(v1174, v1175) = (v1185, v1186);
															continue 'l221;
														} else {
															'b243: {
																{ let v: R<2> = v1185; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(4 * r), v.0[r]); } }
																v1192 = ceq_r(v1128, splat(7u32 as u32));
																v1193 = any(&v1192);
																if v1193 {
																	v1197 = add64(splat64(v43 as u64), mul64(cat_w(v1129, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																	v1198 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
																	{ let i = words2(v1129); stj_u32(v1192, v1198, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b243;
																} else {
																	break 'b243;
																}
															}
															'b263: {
																if ((v1130 <= 8u32)) {
																	v1206 = clt_r(v1128, splat(v1130 as u32));
																	v1207 = bic_r(v10, v1206);
																	v1211 = ld_u32(base_on(&v1206, 0u64.wrapping_add((v43 as u64))), ix_on(v1206, v1128), 4);
																	v1212 = bsl_r(v1207, splat(0u32 as u32), v1211);
																	(v1220, v1221) = (v1212, 1u32);
																	'l250: loop {
																		v1222 = { let v = words2(v1220); let l = words2(splat(v1221 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
																		v1224 = cge_r(v1177, splat(v1221 as u32));
																		v1225 = bic_r(v10, v1224);
																		v1226 = bsl_r(v1225, v1220, v1222);
																		v1228 = cge_r(v1128, splat(v1221 as u32));
																		v1230 = bsl_r(v1228, add_r(v1220, v1226), v1220);
																		v1231 = v1221.wrapping_shl(1u32 as u32);
																		if ((v1231 < 8u32)) {
																			(v1220, v1221) = (v1230, v1231);
																			continue 'l250;
																		} else {
																			v1235 = fla(cx.fp as u64 + 42752, 8);
																			v1236 = sub_r(v1230, v1212);
																			v1238 = { let v = words2(v1236); let l = words2(and_r(v1129, splat(7u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																			v1239 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
																			{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v1238, v1239), v1127), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			v1243 = fla(cx.fp as u64 + 42756, 8);
																			v1244 = { let v = words2(v1230); let l = words2(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																			{ let i = words2(iota(0)); stjf_u32(v1244, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			break 'b263;
																		}
																	}
																} else {
																	'b259: {
																		if v120 {
																			'b266: {
																				if v120 {
																					if ((0u32 < v1130)) {
																						(v1266, v1267) = (0u32, 0u32);
																						'l269: loop {
																							v1270 = v43.wrapping_add((((v1266 as u64)).wrapping_mul(4u64)));
																							v1271 = (((v1270 as u64)) as *const u32).read_unaligned();
																							(((v1270 as u64)) as *mut u32).write_unaligned(v1267);
																							v1273 = v1267.wrapping_add(v1271);
																							if v120 {
																								v1286 = v1266.wrapping_add(1u32);
																								if v120 {
																									if ((v1286 < v1130)) {
																										(v1266, v1267) = (v1286, v1273);
																										continue 'l269;
																									} else {
																										v1275 = v1273;
																										break 'b266;
																									}
																								} else {
																									v1275 = v1273;
																									break 'b266;
																								}
																							} else {
																								v1275 = v1273;
																								break 'b266;
																							}
																						}
																					} else {
																						v1275 = 0u32;
																						break 'b266;
																					}
																				} else {
																					v1275 = 0u32;
																					break 'b266;
																				}
																			}
																			(((v43.wrapping_add((((v1130 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1275);
																			break 'b259;
																		} else {
																			break 'b259;
																		}
																	}
																	v1250 = fla(cx.fp as u64 + 42752, 8);
																	v1254 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v1129, 4);
																	v1255 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(4 * r))));
																	{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v1254, v1255), v1127), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1259 = fla(cx.fp as u64 + 42756, 8);
																	v1263 = (((v43.wrapping_add((((v1130 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words2(iota(0)); stjf_u32(splat(v1263 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b263;
																}
															}
															v1216 = fla(cx.fp as u64 + 42752, 8);
															v1217 = fla(cx.fp as u64 + 44032, 8);
															cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v10, 8);
															break 'b237;
														}
													}
												}
											}
											'b246: {
												v1167 = fla(cx.fp as u64 + 44032, 8);
												v1168 = fla(cx.fp as u64 + 39424, 8);
												cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 44032), iota(0), 8), &v10, 8);
												cpy(at((cx.fp as u64 + 39168), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v10, 8);
												v1172 = any(&v1125);
												if v1172 {
													v1294 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
													v1297 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1089 as u32), v1294)));
													{ let i = words2(v1297); stj_u64(v1125, v1106, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b246;
												} else {
													break 'b246;
												}
											}
											v1303 = fla(cx.fp as u64 + 39172, 8);
											v1304 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
											v1305 = (((cx.fp as u64 + 39172).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
											v1306 = v1089.wrapping_add(v1305);
											v1308 = v1088.wrapping_add(v90);
											(v1088, v1089) = (v1308, v1306);
											continue 'l193;
										} else {
											if v120 {
												v1310 = v170.wrapping_add(320u64);
												(((v1310 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1089)) as u64)));
												v1315 = v170.wrapping_add(328u64);
												(((v1315 as u64)) as *mut u64).write_unaligned(((v1089 as u64)));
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

/// `part_at`, called.
pub(super) unsafe fn i894d67b08ff66216(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 2304, 24);
	v8 = lda_u64(a0, v0);
	v9 = add64(a0, splat64(56u64 as u64));
	v10 = lda_u32(v9, v0);
	v15 = lda_u32(add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 2308, 24);
	v18 = lda_u64(a0, v0);
	v19 = lda_u32(v9, v0);
	v25 = lda_u32(add64(v18, cat_w(add_r(v19, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64 + 2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 2312, 24);
	v28 = lda_u64(a0, v0);
	v29 = add64(a0, splat64(48u64 as u64));
	v30 = lda_u32(v29, v0);
	v31 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v36 = lda_u32(add64(v28, cat_w(add_r(v30, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v36, |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 2316, 24);
	v39 = lda_u64(a0, v0);
	v40 = lda_u32(v29, v0);
	v41 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v46 = lda_u32(add64(v39, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 2]))), v0);
	v47 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v46, v47), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 2320, 24);
	v51 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v52 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v53 = sub_r(v51, v52);
	v54 = ld_u32(((cx.fp as u64 + 2316)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla(cx.fp as u64 + 2324, 24);
	v58 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v59 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v58, v59), |j| (((cx.fp as u64 + 2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 3072, 24);
	cpy(at((cx.fp as u64 + 3072), iota(0), 24), at((cx.fp as u64 + 2304), iota(0), 24), &v0, 24);
	return ;
}

/// `merge_open_items`'s chunk of every lane.
pub(super) unsafe fn i896c1ade37bc21d5(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	id1efc4b84b5bcb04(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sw_of`, called.
pub(super) unsafe fn i897e1a8cd2db1416(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v9: R<2>;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v56: u32;
	let mut v57: R<4>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v72: u32;
	let mut v73: R<4>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v94: u32;
	let mut v96: R<4>;
	let mut v98: u32;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v115: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v214: R<4>;
	v9 = k;
	v29 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v32 = fla(cx.fp as u64 + 7424, 104);
	{ let i = words2(iota(0)); stj_u64(v9, splat64(a0 as u64), |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 10752, 216);
	v35 = fla(cx.fp as u64 + 17664, 216);
	i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v9, a1);
	v37 = fla(cx.fp as u64 + 45568, 216);
	cpy(at((cx.fp as u64 + 17664), iota(0), 216), at((cx.fp as u64 + 45568), iota(0), 216), &v9, 216);
	cpy(at((cx.fp as u64 + 10752), iota(0), 216), at((cx.fp as u64 + 17664), iota(0), 216), &v9, 216);
	v40 = ld_u32(((cx.fp as u64 + 10752)) as *const u8, iota(0), 216);
	v41 = fla(cx.fp as u64 + 10760, 216);
	v42 = ld_u32(((cx.fp as u64 + 10760)) as *const u8, iota(0), 216);
	v44 = mul_r(add_r(v40, v42), a2);
	v45 = (!63u32);
	v47 = ((383u32 & v45)).wrapping_add(4194304u32);
	v50 = v29.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v51 = fla(cx.fp as u64 + 7432, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v47 as u32), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v56 = (v47.wrapping_add(8u32.wrapping_mul(v29)).wrapping_add(63u32) & v45);
	v57 = fla(cx.fp as u64 + 7436, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64 + 7436)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v63 = (v56.wrapping_add(8u32.wrapping_mul(v50.wrapping_add(1u32))).wrapping_add(63u32) & v45);
	v64 = fla(cx.fp as u64 + 7440, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v63 as u32), |j| (((cx.fp as u64 + 7440)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = (v63.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v29.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v45);
	v73 = fla(cx.fp as u64 + 7444, 104);
	{ let i = words2(iota(0)); stj_u32(v9, splat(v72 as u32), |j| (((cx.fp as u64 + 7444)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v78 = and_r(add_r(add_r(splat(v72 as u32), mul_r(splat(8u32 as u32), v44)), splat(63u32 as u32)), splat(v45 as u32));
	v79 = fla(cx.fp as u64 + 7448, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v78, |j| (((cx.fp as u64 + 7448)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = mul_r(splat(4u32 as u32), v44);
	v84 = and_r(add_r(add_r(v78, v81), splat(63u32 as u32)), splat(v45 as u32));
	v85 = fla(cx.fp as u64 + 7452, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v84, |j| (((cx.fp as u64 + 7452)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v89 = and_r(add_r(add_r(v84, v81), splat(63u32 as u32)), splat(v45 as u32));
	v90 = fla(cx.fp as u64 + 7488, 104);
	{ let i = words2(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64 + 7488)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v92 = fla(cx.fp as u64 + 7492, 104);
	v94 = (((v31.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v9, splat(v94 as u32), |j| (((cx.fp as u64 + 7492)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v96 = fla(cx.fp as u64 + 7496, 104);
	v98 = (((v31.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v9, splat(v98 as u32), |j| (((cx.fp as u64 + 7496)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v100 = fla(cx.fp as u64 + 7500, 104);
	v101 = fla(cx.fp as u64 + 10764, 216);
	v102 = ld_u32(((cx.fp as u64 + 10764)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v102, |j| (((cx.fp as u64 + 7500)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v104 = fla(cx.fp as u64 + 7504, 104);
	v105 = ld_u32(((cx.fp as u64 + 10760)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64 + 7504)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla(cx.fp as u64 + 7508, 104);
	v108 = ld_u32(((cx.fp as u64 + 10752)) as *const u8, iota(0), 216);
	{ let i = words2(iota(0)); stj_u32(v9, v108, |j| (((cx.fp as u64 + 7508)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v110 = fla(cx.fp as u64 + 7512, 104);
	v111 = add_r(a2, splat(128u32 as u32));
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v111, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7512)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v115 = fla(cx.fp as u64 + 7516, 104);
	{ let i = words2(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7516)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v118 = fla(cx.fp as u64 + 7520, 104);
	v119 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v121 = ceq_r(v119, splat(2u32 as u32));
	v122 = bic_r(v9, v121);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v122, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64 + 7520)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v128 = fla(cx.fp as u64 + 7524, 104);
	v129 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v131 = ceq_r(v129, splat(0u32 as u32));
	v132 = bic_r(v9, v131);
	v133 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v134 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	{ let i = words2(iota(0)); stj_u32(v9, bsl_r(v132, add_r(v133, mul_r(splat(2u32 as u32), v134)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 7524)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v139 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v141 = ceq_r(v139, splat(2u32 as u32));
	v142 = and_r(v9, v141);
	v143 = bic_r(v9, v141);
	v144 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v145 = mul_r(splat(2u32 as u32), v144);
	v146 = ld_u32(((cx.fp as u64 + 7520)) as *const u8, iota(0), 104);
	v147 = mul_r(v145, v146);
	v148 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v149 = mul_r(splat(4u32 as u32), v148);
	v150 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v153 = bsl_r(v143, add_r(v149, mul_r(splat(6u32 as u32), v150)), v147);
	v154 = fla(cx.fp as u64 + 7460, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v89, |j| (((cx.fp as u64 + 7460)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v156 = ld_u32(((cx.fp as u64 + 7524)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(384u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64 + 7512)) as *const u8, iota(0), 104);
	v162 = and_r(add_r(add_r(v89, mul_r(v157, v158)), splat(63u32 as u32)), splat(v45 as u32));
	v163 = fla(cx.fp as u64 + 7464, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v162, |j| (((cx.fp as u64 + 7464)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v165 = ld_u32(((cx.fp as u64 + 7524)) as *const u8, iota(0), 104);
	v166 = mul_r(splat(768u32 as u32), v165);
	v167 = ld_u32(((cx.fp as u64 + 7520)) as *const u8, iota(0), 104);
	v171 = and_r(add_r(add_r(v162, mul_r(v166, v167)), splat(63u32 as u32)), splat(v45 as u32));
	v172 = fla(cx.fp as u64 + 7468, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v171, |j| (((cx.fp as u64 + 7468)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v174 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v175 = mul_r(splat(128u32 as u32), v174);
	v176 = ld_u32(((cx.fp as u64 + 7516)) as *const u8, iota(0), 104);
	v180 = and_r(add_r(add_r(v171, mul_r(v175, v176)), splat(63u32 as u32)), splat(v45 as u32));
	v181 = fla(cx.fp as u64 + 7472, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v180, |j| (((cx.fp as u64 + 7472)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v183 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v187 = and_r(add_r(add_r(v180, mul_r(splat(256u32 as u32), v183)), splat(63u32 as u32)), splat(v45 as u32));
	v188 = fla(cx.fp as u64 + 7476, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v187, |j| (((cx.fp as u64 + 7476)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v190 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	v191 = mul_r(splat(4u32 as u32), v190);
	v196 = and_r(add_r(add_r(v187, mul_r(v191, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v45 as u32));
	v197 = fla(cx.fp as u64 + 7480, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v196, |j| (((cx.fp as u64 + 7480)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v199 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	v204 = and_r(add_r(add_r(v196, mul_r(mul_r(splat(8u32 as u32), v199), a2)), splat(63u32 as u32)), splat(v45 as u32));
	v205 = fla(cx.fp as u64 + 7484, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v204, |j| (((cx.fp as u64 + 7484)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v207 = add_r(v204, splat(64u32 as u32));
	v211 = and_r(add_r(add_r(v207, mul_r(splat(32u32 as u32), v153)), splat(63u32 as u32)), splat(v45 as u32));
	v212 = fla(cx.fp as u64 + 7456, 104);
	{ let i = words2(iota(0)); stj_u32(v9, v211, |j| (((cx.fp as u64 + 7456)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v214 = fla(cx.fp as u64 + 26112, 104);
	cpy(at((cx.fp as u64 + 26112), iota(0), 104), at((cx.fp as u64 + 7424), iota(0), 104), &v9, 104);
	return ;
}

/// `wv_xany`, called.
pub(super) unsafe fn i898441f2fe30f7e3(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: u32;
	let mut v42: u32;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v23 = add_r(a1, splat(4u32 as u32));
		v26 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v3, v23), 1);
		v27 = i71431aa99c991e87(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v16, v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = and_r(v3, v29);
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			v35 = (((v20.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v42 = (((v20.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v35.wrapping_mul(v22).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v44 = ie0391ae9f7b35aed(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v31, a0, v27, a2, ((v42 as i32)));
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = and_r(v31, v46);
			v48 = orr_r(v30, v47);
			v49 = bic_r(v31, v48);
			v50 = any(&v49);
			if v50 {
				v55 = fla(cx.fp as u64 + 9984, 368);
				v56 = fla(cx.fp as u64 + 21760, 368);
				ie76a72f4668cd0f0(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v49, a0, a1, v27, v44);
				v58 = fla(cx.fp as u64 + 69120, 368);
				cpy(at((cx.fp as u64 + 21760), iota(0), 368), at((cx.fp as u64 + 69120), iota(0), 368), &v49, 368);
				cpy(at((cx.fp as u64 + 9984), iota(0), 368), at((cx.fp as u64 + 21760), iota(0), 368), &v49, 368);
				v61 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v49, v55);
				(v64, v65, v66, v67) = (v49, v61, splat(if false { u32::MAX } else { 0 }), v48);
				'l6: loop {
					'b11: {
						v68 = any(&v64);
						if v68 {
							v76 = cne_r(v65, splat(4294967295u32 as u32));
							v77 = and_r(v64, v76);
							v78 = any(&v77);
							if v78 {
								v81 = i0c393d679caef12c(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v77, a0, a1, v27, v44, v65);
								v82 = v81;
								v83 = and_r(v77, v82);
								v84 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), v66);
								v85 = orr_r(v67, v83);
								v86 = bic_r(v77, v85);
								v87 = any(&v86);
								if v87 {
									v90 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v86, v55);
									v91 = bsl_r(v86, v90, v65);
									(v64, v65, v66, v67) = (v86, v91, v84, v85);
									continue 'l6;
								} else {
									(v70, v71) = (v85, v84);
									break 'b11;
								}
							} else {
								(v70, v71) = (v67, v66);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					}
					v72 = bic_r(v49, v70);
					v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v71);
					v53 = v73;
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v53;
}

