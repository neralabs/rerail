//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c8383dca6d7326f(cx: Cx) {
	let mut v11: R<1>;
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
	let mut v39: u64;
	let mut v40: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v63: i32;
	let mut v64: i64;
	let mut v66: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: u32;
	let mut v103: u64;
	let mut v104: u64;
	let mut v106: u64;
	let mut v109: u32;
	let mut v90: u32;
	let mut v95: u32;
	let mut v113: u32;
	let mut v117: u64;
	let mut v120: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v134: u64;
	let mut v139: u32;
	let mut v140: bool;
	let mut v154: R<1>;
	let mut v151: u32;
	let mut v152: bool;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: bool;
	let mut v155: bool;
	let mut v163: R<1>;
	let mut v159: u32;
	let mut v161: R<1>;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v186: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v199: u64;
	let mut v202: u64;
	let mut v206: u64;
	let mut v210: u64;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: bool;
	let mut v171: u32;
	let mut v165: i32;
	let mut v167: R<1>;
	let mut v219: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: u32;
	let mut v237: u32;
	let mut v241: bool;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v246: bool;
	let mut v249: bool;
	let mut v251: i32;
	let mut v252: u32;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v297: bool;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v313: u32;
	let mut v314: R<2>;
	let mut v315: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: u32;
	let mut v304: bool;
	let mut v289: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v348: u32;
	let mut v355: u32;
	let mut v350: u32;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v335: u32;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v345: R<1>;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v364: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v439: u64;
	let mut v409: R<2>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v451: R<1>;
	let mut v454: R<1>;
	let mut v444: u32;
	let mut v445: R<2>;
	let mut v447: u32;
	let mut v414: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v371: R<1>;
	let mut v372: u32;
	let mut v459: u32;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: u32;
	let mut v473: u32;
	let mut v482: u32;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v391: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v436: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v976: u32;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v502: R<1>;
	let mut v980: u32;
	let mut v984: u32;
	let mut v503: R<1>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v981: u32;
	let mut v990: u32;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v515: R<1>;
	let mut v516: u32;
	let mut v519: R<2>;
	let mut v579: R<1>;
	let mut v580: u32;
	let mut v581: R<1>;
	let mut v994: bool;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v582: R<2>;
	let mut v583: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v591: R<1>;
	let mut v593: R<1>;
	let mut v595: R<1>;
	let mut v596: u32;
	let mut v996: u32;
	let mut v1093: u32;
	let mut v1094: R<2>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: u32;
	let mut v523: R<1>;
	let mut v524: u32;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v540: R<1>;
	let mut v541: u32;
	let mut v546: R<1>;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v553: u32;
	let mut v555: R<2>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v602: R<1>;
	let mut v603: bool;
	let mut v1000: u32;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1102: bool;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v570: R<2>;
	let mut v571: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v607: R<2>;
	let mut v608: R<1>;
	let mut v1003: R<2>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1008: u32;
	let mut v1104: R<2>;
	let mut v1107: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1113: R<1>;
	let mut v1116: R<2>;
	let mut v1118: R<2>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1129: R<1>;
	let mut v1132: R<2>;
	let mut v1135: R<1>;
	let mut v1136: R<2>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1140: R<1>;
	let mut v711: R<2>;
	let mut v713: R<2>;
	let mut v715: R<1>;
	let mut v716: u32;
	let mut v719: R<2>;
	let mut v773: R<1>;
	let mut v774: u32;
	let mut v775: R<1>;
	let mut v1015: bool;
	let mut v1143: R<2>;
	let mut v1148: R<1>;
	let mut v1149: u32;
	let mut v1150: R<1>;
	let mut v1146: R<2>;
	let mut v1189: R<1>;
	let mut v1190: u32;
	let mut v1191: R<1>;
	let mut v1332: u64;
	let mut v1337: u64;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v776: R<2>;
	let mut v777: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v789: R<1>;
	let mut v790: u32;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v633: R<1>;
	let mut v634: u32;
	let mut v635: R<1>;
	let mut v1023: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: bool;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1157: R<1>;
	let mut v1159: R<1>;
	let mut v1161: R<1>;
	let mut v1162: u32;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1195: R<1>;
	let mut v1196: R<1>;
	let mut v1198: R<1>;
	let mut v1200: R<1>;
	let mut v1202: R<1>;
	let mut v1203: u32;
	let mut v723: R<1>;
	let mut v724: u32;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v740: R<1>;
	let mut v741: u32;
	let mut v746: R<1>;
	let mut v748: R<2>;
	let mut v751: R<2>;
	let mut v752: R<1>;
	let mut v753: u32;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v636: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v643: R<1>;
	let mut v645: R<1>;
	let mut v647: R<1>;
	let mut v648: u32;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1035: bool;
	let mut v1020: u32;
	let mut v1166: R<1>;
	let mut v1168: R<2>;
	let mut v1171: R<2>;
	let mut v1172: R<1>;
	let mut v1173: u32;
	let mut v1175: R<2>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1209: R<1>;
	let mut v1210: bool;
	let mut v765: R<2>;
	let mut v770: R<1>;
	let mut v771: bool;
	let mut v801: R<2>;
	let mut v802: R<1>;
	let mut v652: R<2>;
	let mut v653: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v660: R<2>;
	let mut v661: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v692: u32;
	let mut v667: R<2>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v676: R<2>;
	let mut v680: u32;
	let mut v1040: R<1>;
	let mut v1047: R<1>;
	let mut v1045: R<1>;
	let mut v1182: R<2>;
	let mut v1183: R<2>;
	let mut v1187: bool;
	let mut v1214: R<2>;
	let mut v1215: R<1>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v683: u32;
	let mut v684: u32;
	let mut v1316: R<1>;
	let mut v1319: R<1>;
	let mut v930: u64;
	let mut v931: u32;
	let mut v906: bool;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v826: R<1>;
	let mut v827: u32;
	let mut v828: R<1>;
	let mut v687: u64;
	let mut v688: u32;
	let mut v690: u32;
	let mut v1053: R<1>;
	let mut v1058: R<1>;
	let mut v1056: R<1>;
	let mut v1325: R<2>;
	let mut v1326: R<1>;
	let mut v1327: u32;
	let mut v1328: u32;
	let mut v1330: u32;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1228: R<1>;
	let mut v1230: R<1>;
	let mut v1240: R<1>;
	let mut v1241: u32;
	let mut v1242: R<1>;
	let mut v908: u32;
	let mut v916: u32;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v920: u64;
	let mut v921: R<1>;
	let mut v925: R<2>;
	let mut v926: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v950: u32;
	let mut v951: R<2>;
	let mut v953: R<1>;
	let mut v829: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v836: R<1>;
	let mut v838: R<1>;
	let mut v840: R<1>;
	let mut v841: u32;
	let mut v703: u32;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1063: bool;
	let mut v1243: R<1>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1248: R<1>;
	let mut v1250: R<1>;
	let mut v1252: R<1>;
	let mut v1253: u32;
	let mut v909: u32;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<2>;
	let mut v959: R<2>;
	let mut v960: R<1>;
	let mut v961: u32;
	let mut v962: u32;
	let mut v963: R<2>;
	let mut v964: R<1>;
	let mut v965: u32;
	let mut v966: u32;
	let mut v967: u32;
	let mut v845: R<2>;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v853: R<2>;
	let mut v854: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v885: u32;
	let mut v860: R<2>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v869: R<2>;
	let mut v873: u32;
	let mut v1066: R<1>;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1071: R<1>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v1257: R<2>;
	let mut v1258: R<1>;
	let mut v1260: R<1>;
	let mut v1261: R<1>;
	let mut v1265: R<2>;
	let mut v1266: R<1>;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1297: u32;
	let mut v1272: R<2>;
	let mut v1276: R<1>;
	let mut v1277: R<1>;
	let mut v1281: R<2>;
	let mut v1285: u32;
	let mut v937: u32;
	let mut v823: R<2>;
	let mut v876: u32;
	let mut v877: u32;
	let mut v1236: R<2>;
	let mut v1237: R<2>;
	let mut v1288: u32;
	let mut v1289: u32;
	let mut v940: u32;
	let mut v880: u64;
	let mut v881: u32;
	let mut v883: u32;
	let mut v1086: R<1>;
	let mut v1292: u64;
	let mut v1293: u32;
	let mut v1295: u32;
	let mut v896: u32;
	let mut v1308: u32;
	'b5: {
		v11 = R([vdupq_n_u32(u32::MAX); 1]);
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v45 = (cx.tg as u64 + 0);
		v46 = (cx.tg as u64 + 272);
		v47 = 0u32;
		v63 = 0i32;
		v64 = 0i64;
		v66 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v39 != 0)) {
			v72 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v76 = (((v39.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v72 >= v76)) {
				return;
			} else {
				v81 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v86 = (((v39.wrapping_add((((v40.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v81 >= v86)) {
					return;
				} else {
					v90 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v95 = (((v39.wrapping_add((((v40.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v90 >= v95)) {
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
	v100 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v101 = iota(cx.lid0);
	v102 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v103 = (cx.fp as u64 + 16896);
	v104 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v12, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38);
	v106 = (cx.fp as u64 + 46592);
	{ let f = [(v106 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v104 as u64) as *mut u8, 176); }
	{ let f = [(v104 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v103 as u64) as *mut u8, 176); }
	v109 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v17, v15, v100);
	if ((v109 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v113 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v17, v15, v109);
			v117 = v13.wrapping_add((((v109.wrapping_mul(v66) as u64)).wrapping_mul(4u64)));
			v120 = v14.wrapping_add(((v109.wrapping_mul(v68) as u64)));
			v126 = ((v109.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v127 = v16.wrapping_add(v126);
			v128 = v17.wrapping_add(v126);
			v129 = v100.wrapping_sub(v113);
			v131 = ceq_r(v101, splat(0u32 as u32));
			v132 = any(&v131);
			if v132 {
				'b17: {
					v134 = v45.wrapping_add(0u64);
					v139 = (((v127.wrapping_add((((0u32.wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v140 = (v129 >= v139);
					if v140 {
						v154 = splat(if v140 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v151 = (((v128.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v152 = (v151 != 0u32);
							if v152 {
								v163 = splat(if v152 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v159 = (((v128.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v161 = bsl_r(v131, splat(if ((v159 != 0u32)) { u32::MAX } else { 0 }), splat(if v152 { u32::MAX } else { 0 }));
								v163 = v161;
								break 'b24;
							}
						}
						v165 = (words1(and_r(v163, splat(1)))[first(&v131)] as i32);
						v167 = bsl_r(v131, splat(if ((v165 != 0)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
						v154 = v167;
						break 'b17;
					}
				}
				'b27: {
					v155 = (words1(v154)[first(&v131)] != 0);
					if v155 {
						v171 = 1u32;
						break 'b27;
					} else {
						v171 = 0u32;
						break 'b27;
					}
				}
				(((v134 as u64)) as *mut u32).write_unaligned(v171);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v144 = v45.wrapping_add(0u64);
		v145 = (((v144 as u64)) as *const u32).read_unaligned();
		v146 = (v145 != 0u32);
		if v146 {
			return;
		} else {
			'b28: {
				v176 = (((v117.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v177 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v103, v176);
				v179 = (((v117.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v180 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v103, v179);
				v181 = (cx.fp as u64 + 29696);
				{ let f = [(v103 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v181 as u64) as *mut u8, 176); }
				v183 = (cx.fp as u64 + 37632);
				v184 = (cx.fp as u64 + 48896);
				core::ptr::write_bytes((v184 as u64) as *mut u8, 0, 8);
				v186 = (((v120 as u64)) as *const u64).read_unaligned();
				(((v184 as u64)) as *mut u32).write_unaligned(((v186 as u32)));
				v189 = (cx.fp as u64 + 48900);
				v191 = (((v120.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				(((v189 as u64)) as *mut u32).write_unaligned(((v191 as u32)));
				v194 = (cx.fp as u64 + 49152);
				{ let f = [(v184 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v194 as u64) as *mut u8, 8); }
				v196 = (cx.fp as u64 + 37888);
				{ let f = [(v194 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v196 as u64) as *mut u8, 8); }
				{ let f = [(v196 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v183 as u64) as *mut u8, 8); }
				v199 = (cx.fp as u64 + 38144);
				core::ptr::write_bytes((v184 as u64) as *mut u8, 0, 8);
				v202 = (((v120.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				(((v184 as u64)) as *mut u32).write_unaligned(((v202 as u32)));
				v206 = (((v120.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				(((v189 as u64)) as *mut u32).write_unaligned(((v206 as u32)));
				{ let f = [(v184 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v194 as u64) as *mut u8, 8); }
				v210 = (cx.fp as u64 + 38400);
				{ let f = [(v194 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v210 as u64) as *mut u8, 8); }
				{ let f = [(v210 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v199 as u64) as *mut u8, 8); }
				v213 = (cx.fp as u64 + 37636);
				v214 = (((v213 as u64)) as *const u32).read_unaligned();
				v215 = (v214 != 4294967295u32);
				if v215 {
					v219 = true;
					break 'b28;
				} else {
					v219 = v215;
					break 'b28;
				}
			}
			'b31: {
				v220 = fla(cx.fp as u64 + 39168, 24);
				v221 = fla(cx.fp as u64 + 39936, 24);
				i2ea9cc25c5b8c7ac(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v181, v183);
				v223 = fla(cx.fp as u64 + 60928, 24);
				cpyb((cx.fp as u64 + 39936), (cx.fp as u64 + 60928), &v11, 24);
				cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 39936), &v11, 24);
				v226 = fla(cx.fp as u64 + 40704, 24);
				v227 = fla(cx.fp as u64 + 41472, 24);
				i2ea9cc25c5b8c7ac(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v181, v199);
				cpyb((cx.fp as u64 + 41472), (cx.fp as u64 + 60928), &v11, 24);
				cpyb((cx.fp as u64 + 40704), (cx.fp as u64 + 41472), &v11, 24);
				if v219 {
					v232 = fla(cx.fp as u64 + 39184, 24);
					v233 = ld_u32(((cx.fp as u64 + 39184)) as *const u8, iota(0), 24);
					v234 = (((cx.fp as u64 + 39184).wrapping_add(first(&v11) as u64 * 24)) as *const u32).read_unaligned();
					v237 = v234;
					break 'b31;
				} else {
					v237 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				if v219 {
					v241 = false;
					break 'b34;
				} else {
					v241 = v219;
					break 'b34;
				}
			}
			'b37: {
				if v241 {
					v243 = fla(cx.fp as u64 + 39188, 24);
					v244 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v245 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v11) as u64 * 24)) as *const u8).read_unaligned() != 0);
					v246 = (!v245);
					v249 = v246;
					break 'b37;
				} else {
					v249 = v241;
					break 'b37;
				}
			}
			v251 = (((v120.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
			v252 = (v251 as u32);
			(v254, v255, v256, v257) = (v11, v101, splat(v47 as u32), splat(0u32 as u32));
			'l38: loop {
				'b43: {
					v258 = any(&v254);
					if v258 {
						v261 = clt_r(v255, splat(v237 as u32));
						v262 = and_r(v254, v261);
						v263 = any(&v262);
						if v263 {
							'b48: {
								v266 = ia8657a4c4483cf7a(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v262, splat64(v181 as u64), v220, v255);
								v267 = cne_r(v266, splat(4294967295u32 as u32));
								v268 = v267;
								v269 = and_r(v262, v268);
								v270 = any(&v269);
								if v270 {
									v273 = fla(cx.fp as u64 + 44032, 4);
									v274 = iaa927797798b27ce(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v269, splat64(v181 as u64), v120, false, v266, v273);
									v276 = bsl_r(v269, cne_r(v274, splat((0i64 as i32) as u32)), v267);
									v279 = v276;
									break 'b48;
								} else {
									v279 = v267;
									break 'b48;
								}
							}
							v280 = v279;
							v281 = and_r(v262, v280);
							v282 = bic_r(v262, v280);
							v284 = bsl_r(v282, splat(0u32 as u32), bsl_r(v281, splat(1u32 as u32), v256));
							v286 = bsl_r(v262, add_r(v257, v284), v257);
							if v263 {
								v289 = bsl_r(v262, add_r(v255, splat(v102 as u32)), v255);
								(v254, v255, v256, v257) = (v262, v289, v284, v286);
								continue 'l38;
							} else {
								(v292, v293, v294, v295, v296) = (v11, v101, splat(v47 as u32), splat(0u32 as u32), v286);
								break 'b43;
							}
						} else {
							(v292, v293, v294, v295, v296) = (v11, v101, splat(v47 as u32), splat(0u32 as u32), v257);
							break 'b43;
						}
					} else {
						(v292, v293, v294, v295, v296) = (v11, v101, splat(v47 as u32), splat(0u32 as u32), v257);
						break 'b43;
					}
				}
				'l43: loop {
					'b51: {
						v297 = any(&v292);
						if v297 {
							v307 = clt_r(v293, splat(0u32 as u32));
							v308 = and_r(v292, v307);
							v309 = any(&v308);
							if v309 {
								'b60: {
									v313 = (((v120.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v314 = fla(cx.fp as u64 + 44032, 8);
									v315 = i5d2b69827b5858e5(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v308, splat64(v181 as u64), v226, splat64(v199 as u64), v313, v293, v314);
									v319 = ceq_r(v315, splat((0i64 as i32) as u32));
									v320 = and_r(v308, v319);
									v321 = bic_r(v308, v320);
									v322 = any(&v321);
									if v322 {
										v325 = bsl_r(v321, splat(0u32 as u32), v294);
										v327 = bsl_r(v321, add_r(v295, v325), v295);
										if v249 {
											v335 = (((v120.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v337 = (((v120.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v338 = ld64n((cx.fp as u64 + 44032) as u64);
											v339 = i8031f98447e536b1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v321, v181, v183, v335, v337, v338, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v252);
											v341 = bsl_r(v321, add_r(v296, v339), v296);
											(v330, v331, v332) = (v325, v327, v341);
											break 'b60;
										} else {
											(v330, v331, v332) = (v325, v327, v296);
											break 'b60;
										}
									} else {
										(v330, v331, v332) = (v294, v295, v296);
										break 'b60;
									}
								}
								if v309 {
									v345 = bsl_r(v308, add_r(v293, splat(v102 as u32)), v293);
									(v292, v293, v294, v295, v296) = (v308, v345, v330, v331, v332);
									continue 'l43;
								} else {
									(v299, v300) = (v332, v331);
									break 'b51;
								}
							} else {
								(v299, v300) = (v296, v295);
								break 'b51;
							}
						} else {
							(v299, v300) = (v296, v295);
							break 'b51;
						}
					}
					'b61: {
						v301 = and_r(v101, splat(15));
						v302 = R(core::array::from_fn(|r| vshlq_u32(v101.0[r], vdupq_n_s32(-4))));
						v303 = v102.checked_div(16u32).unwrap_or(0);
						v304 = (v303 <= 1u32);
						if v304 {
							v348 = { let v = words1(v299); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v355 = v348;
							break 'b61;
						} else {
							'b68: {
								v350 = { let v = words1(v299); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v352 = ceq_r(v301, splat(0u32 as u32));
								v353 = any(&v352);
								if v353 {
									{ let i = words1(v302); stj_u32(v352, splat(v350 as u32), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b68;
								} else {
									break 'b68;
								}
							}
							v364 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
							(v367, v368) = (v11, v301);
							'l72: loop {
								'b84: {
									v369 = any(&v367);
									if v369 {
										v376 = clt_r(v368, splat(v303 as u32));
										v377 = and_r(v367, v376);
										v378 = any(&v377);
										if v378 {
											v384 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v377, v368), 4);
											v385 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v377, add_r(v385, v384), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v378 {
												v391 = bsl_r(v377, add_r(v368, splat(16u32 as u32)), v368);
												(v367, v368) = (v377, v391);
												continue 'l72;
											} else {
												break 'b84;
											}
										} else {
											break 'b84;
										}
									} else {
										break 'b84;
									}
								}
								v371 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
								v372 = { let v = words1(v371); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v355 = v372;
								break 'b61;
							}
						}
					}
					'b69: {
						if v304 {
							v394 = { let v = words1(v300); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							break 'b69;
						} else {
							'b75: {
								v396 = { let v = words1(v300); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v398 = ceq_r(v301, splat(0u32 as u32));
								v399 = any(&v398);
								if v399 {
									{ let i = words1(v302); stj_u32(v398, splat(v396 as u32), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b75;
								} else {
									break 'b75;
								}
							}
							v409 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
							(v412, v413) = (v11, v301);
							'l81: loop {
								'b96: {
									v414 = any(&v412);
									if v414 {
										v421 = clt_r(v413, splat(v303 as u32));
										v422 = and_r(v412, v421);
										v423 = any(&v422);
										if v423 {
											v429 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v422, v413), 4);
											v430 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v422, add_r(v430, v429), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v423 {
												v436 = bsl_r(v422, add_r(v413, splat(16u32 as u32)), v413);
												(v412, v413) = (v422, v436);
												continue 'l81;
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
								v416 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
								v417 = { let v = words1(v416); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								break 'b69;
							}
						}
					}
					'b80: {
						if v132 {
							'b85: {
								v439 = v46.wrapping_add(0u64);
								if v219 {
									v451 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v131, v177, v355);
									v454 = v451;
									break 'b85;
								} else {
									v454 = splat(4294967295u32 as u32);
									break 'b85;
								}
							}
							(((v439 as u64)) as *mut u32).write_unaligned((words1(v454)[last(&v131)] as u32));
							(((v46.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
							break 'b80;
						} else {
							break 'b80;
						}
					}
					'b93: {
						v444 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v445 = fla(cx.fp as u64 + 44032, 4);
						v447 = (((v46.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						{ let v: R<1> = splat(v447 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44032)) as *mut u32).add(16 * r), v.0[r]); } }
						if ((0u32 < v237)) {
							(v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (0u32, splat(v47 as u32), splat(v63 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32, 0u32);
							'l92: loop {
								'b103: {
									v474 = add_r(splat(v459 as u32), v101);
									v475 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
									v478 = clt_r(v474, splat(v237 as u32));
									v479 = bic_r(v11, v478);
									v480 = any(&v478);
									if v480 {
										v487 = ia8657a4c4483cf7a(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v478, splat64(v181 as u64), v220, v474);
										v488 = bsl_r(v478, v487, v460);
										v491 = v488;
										break 'b103;
									} else {
										v491 = v460;
										break 'b103;
									}
								}
								'b109: {
									v492 = bsl_r(v479, splat(4294967295u32 as u32), v491);
									v494 = cne_r(v492, splat(4294967295u32 as u32));
									v495 = bic_r(v11, v494);
									v496 = any(&v494);
									if v496 {
										v498 = iaa927797798b27ce(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v494, splat64(v181 as u64), v120, false, v492, v475);
										v499 = bsl_r(v494, v498, v461);
										v502 = v499;
										break 'b109;
									} else {
										v502 = v461;
										break 'b109;
									}
								}
								'b131: {
									v503 = bsl_r(v495, splat((0i64 as i32) as u32), v502);
									v504 = fla(cx.fp as u64 + 46336, 8);
									v505 = cne_r(v503, splat((0i64 as i32) as u32));
									v506 = v505;
									v507 = bic_r(v11, v506);
									v509 = bsl_r(v507, splat(0u32 as u32), bsl_r(v506, splat(1u32 as u32), v462));
									if v304 {
										'b123: {
											v511 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v513 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v515 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v516 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v516 < 16u32)) {
												(v521, v522) = (v509, v463);
												'l122: loop {
													v523 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v524 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v525 = { let v = words1(v521); let l = words1(splat(v524 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v526 = iota(cx.lid0 % 32);
													v528 = cge_r(v526, splat(v524 as u32));
													v529 = bic_r(v11, v528);
													v531 = bsl_r(v529, v521, bsl_r(v528, v525, v522));
													v532 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v534 = cge_r(v301, v532);
													v536 = bsl_r(v534, add_r(v521, v531), v521);
													v537 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v537.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v540 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v541 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v541 < 16u32)) {
														(v521, v522) = (v536, v531);
														continue 'l122;
													} else {
														(v544, v545) = (v536, v531);
														break 'b123;
													}
												}
											} else {
												(v544, v545) = (v509, v463);
												break 'b123;
											}
										}
										v546 = { let v = words1(v544); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v546; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v548 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v544, v509), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v551 = fla(cx.fp as u64 + 50436, 8);
										v552 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v553 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v553 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v555 = fla(cx.fp as u64 + 51712, 8);
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
										(v562, v563, v564, v565) = (v545, v464, v465, v466);
										break 'b131;
									} else {
										v519 = fla(cx.fp as u64 + 50688, 4);
										(v579, v580, v581) = (v509, 1u32, v464);
										'l119: loop {
											v582 = fla(cx.fp as u64 + 55296, 4);
											v583 = { let v = words1(v579); let l = words1(splat(v580 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v583; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v585 = iota(cx.lid0 % 32);
											v587 = cge_r(v585, splat(v580 as u32));
											v588 = bic_r(v11, v587);
											v589 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v591 = bsl_r(v588, v579, bsl_r(v587, v589, v581));
											v593 = cge_r(v301, splat(v580 as u32));
											v595 = bsl_r(v593, add_r(v579, v591), v579);
											v596 = v580.wrapping_shl(1u32 as u32);
											if ((v596 < 16u32)) {
												(v579, v580, v581) = (v595, v596, v591);
												continue 'l119;
											} else {
												'b140: {
													{ let v: R<1> = v595; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v602 = ceq_r(v301, splat(15u32 as u32));
													v603 = any(&v602);
													if v603 {
														v607 = add64(splat64(v45 as u64), mul64(cat_w(v302, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v608 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v302); stj_u32(v602, v608, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b140;
													} else {
														break 'b140;
													}
												}
												'b189: {
													if ((v303 <= 16u32)) {
														v616 = clt_r(v301, splat(v303 as u32));
														v617 = bic_r(v11, v616);
														v621 = ld_u32(base_on(&v616, 0u64.wrapping_add((v45 as u64))), ix_on(v616, v301), 4);
														v623 = bsl_r(v617, splat(0u32 as u32), bsl_r(v616, v621, v465));
														(v633, v634, v635) = (v623, 1u32, v466);
														'l159: loop {
															v636 = { let v = words1(v633); let l = words1(splat(v634 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v636; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v639 = cge_r(v585, splat(v634 as u32));
															v640 = bic_r(v11, v639);
															v641 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v643 = bsl_r(v640, v633, bsl_r(v639, v641, v635));
															v645 = cge_r(v301, splat(v634 as u32));
															v647 = bsl_r(v645, add_r(v633, v643), v633);
															v648 = v634.wrapping_shl(1u32 as u32);
															if ((v648 < 16u32)) {
																(v633, v634, v635) = (v647, v648, v643);
																continue 'l159;
															} else {
																v652 = fla(cx.fp as u64 + 50432, 8);
																v653 = sub_r(v647, v623);
																v655 = { let v = words1(v653); let l = words1(and_r(v302, splat(15u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v656 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v655, v656), v509), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v660 = fla(cx.fp as u64 + 50436, 8);
																v661 = { let v = words1(v647); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v661, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v626, v627) = (v623, v643);
																break 'b189;
															}
														}
													} else {
														'b178: {
															if v132 {
																'b192: {
																	if v132 {
																		if ((0u32 < v303)) {
																			(v683, v684) = (0u32, 0u32);
																			'l202: loop {
																				v687 = v45.wrapping_add((((v683 as u64)).wrapping_mul(4u64)));
																				v688 = (((v687 as u64)) as *const u32).read_unaligned();
																				(((v687 as u64)) as *mut u32).write_unaligned(v684);
																				v690 = v684.wrapping_add(v688);
																				if v132 {
																					v703 = v683.wrapping_add(1u32);
																					if v132 {
																						if ((v703 < v303)) {
																							(v683, v684) = (v703, v690);
																							continue 'l202;
																						} else {
																							v692 = v690;
																							break 'b192;
																						}
																					} else {
																						v692 = v690;
																						break 'b192;
																					}
																				} else {
																					v692 = v690;
																					break 'b192;
																				}
																			}
																		} else {
																			v692 = 0u32;
																			break 'b192;
																		}
																	} else {
																		v692 = 0u32;
																		break 'b192;
																	}
																}
																(((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v692);
																break 'b178;
															} else {
																break 'b178;
															}
														}
														v667 = fla(cx.fp as u64 + 50432, 8);
														v671 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v302, 4);
														v672 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v671, v672), v509), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v676 = fla(cx.fp as u64 + 50436, 8);
														v680 = (((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v680 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v626, v627) = (v465, v466);
														break 'b189;
													}
												}
												v629 = fla(cx.fp as u64 + 50432, 8);
												v630 = fla(cx.fp as u64 + 51712, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
												(v562, v563, v564, v565) = (v463, v591, v626, v627);
												break 'b131;
											}
										}
									}
								}
								'b171: {
									v566 = fla(cx.fp as u64 + 51712, 8);
									v567 = fla(cx.fp as u64 + 46592, 8);
									cpyb((cx.fp as u64 + 46592), (cx.fp as u64 + 51712), &v11, 8);
									cpyb((cx.fp as u64 + 46336), (cx.fp as u64 + 46592), &v11, 8);
									v570 = fla(cx.fp as u64 + 46848, 8);
									v571 = v503;
									v574 = and_r(v505, ceq_r(v571, splat(v252 as u32)));
									v575 = bic_r(v11, v574);
									v577 = bsl_r(v575, splat(0u32 as u32), bsl_r(v574, splat(1u32 as u32), v467));
									if v304 {
										'b156: {
											v711 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v713 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v715 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v716 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v716 < 16u32)) {
												(v721, v722) = (v577, v468);
												'l155: loop {
													v723 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v724 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v725 = { let v = words1(v721); let l = words1(splat(v724 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v726 = iota(cx.lid0 % 32);
													v728 = cge_r(v726, splat(v724 as u32));
													v729 = bic_r(v11, v728);
													v731 = bsl_r(v729, v721, bsl_r(v728, v725, v722));
													v732 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v734 = cge_r(v301, v732);
													v736 = bsl_r(v734, add_r(v721, v731), v721);
													v737 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v737.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v740 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v741 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v741 < 16u32)) {
														(v721, v722) = (v736, v731);
														continue 'l155;
													} else {
														(v744, v745) = (v736, v731);
														break 'b156;
													}
												}
											} else {
												(v744, v745) = (v577, v468);
												break 'b156;
											}
										}
										v746 = { let v = words1(v744); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v746; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v748 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v744, v577), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v751 = fla(cx.fp as u64 + 50436, 8);
										v752 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v753 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v753 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
										(v761, v762, v763, v764) = (v745, v469, v470, v471);
										break 'b171;
									} else {
										v719 = fla(cx.fp as u64 + 50688, 4);
										(v773, v774, v775) = (v577, 1u32, v469);
										'l148: loop {
											v776 = fla(cx.fp as u64 + 55296, 4);
											v777 = { let v = words1(v773); let l = words1(splat(v774 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v777; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v779 = iota(cx.lid0 % 32);
											v781 = cge_r(v779, splat(v774 as u32));
											v782 = bic_r(v11, v781);
											v783 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v785 = bsl_r(v782, v773, bsl_r(v781, v783, v775));
											v787 = cge_r(v301, splat(v774 as u32));
											v789 = bsl_r(v787, add_r(v773, v785), v773);
											v790 = v774.wrapping_shl(1u32 as u32);
											if ((v790 < 16u32)) {
												(v773, v774, v775) = (v789, v790, v785);
												continue 'l148;
											} else {
												'b188: {
													{ let v: R<1> = v789; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v796 = ceq_r(v301, splat(15u32 as u32));
													v797 = any(&v796);
													if v797 {
														v801 = add64(splat64(v45 as u64), mul64(cat_w(v302, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v802 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v302); stj_u32(v796, v802, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b188;
													} else {
														break 'b188;
													}
												}
												'b242: {
													if ((v303 <= 16u32)) {
														v810 = clt_r(v301, splat(v303 as u32));
														v811 = bic_r(v11, v810);
														v815 = ld_u32(base_on(&v810, 0u64.wrapping_add((v45 as u64))), ix_on(v810, v301), 4);
														v817 = bsl_r(v811, splat(0u32 as u32), bsl_r(v810, v815, v470));
														(v826, v827, v828) = (v817, 1u32, v471);
														'l213: loop {
															v829 = { let v = words1(v826); let l = words1(splat(v827 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v829; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v832 = cge_r(v779, splat(v827 as u32));
															v833 = bic_r(v11, v832);
															v834 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v836 = bsl_r(v833, v826, bsl_r(v832, v834, v828));
															v838 = cge_r(v301, splat(v827 as u32));
															v840 = bsl_r(v838, add_r(v826, v836), v826);
															v841 = v827.wrapping_shl(1u32 as u32);
															if ((v841 < 16u32)) {
																(v826, v827, v828) = (v840, v841, v836);
																continue 'l213;
															} else {
																v845 = fla(cx.fp as u64 + 50432, 8);
																v846 = sub_r(v840, v817);
																v848 = { let v = words1(v846); let l = words1(and_r(v302, splat(15u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v849 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v848, v849), v577), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v853 = fla(cx.fp as u64 + 50436, 8);
																v854 = { let v = words1(v840); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v854, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v820, v821) = (v817, v836);
																break 'b242;
															}
														}
													} else {
														'b228: {
															if v132 {
																'b245: {
																	if v132 {
																		if ((0u32 < v303)) {
																			(v876, v877) = (0u32, 0u32);
																			'l257: loop {
																				v880 = v45.wrapping_add((((v876 as u64)).wrapping_mul(4u64)));
																				v881 = (((v880 as u64)) as *const u32).read_unaligned();
																				(((v880 as u64)) as *mut u32).write_unaligned(v877);
																				v883 = v877.wrapping_add(v881);
																				if v132 {
																					v896 = v876.wrapping_add(1u32);
																					if v132 {
																						if ((v896 < v303)) {
																							(v876, v877) = (v896, v883);
																							continue 'l257;
																						} else {
																							v885 = v883;
																							break 'b245;
																						}
																					} else {
																						v885 = v883;
																						break 'b245;
																					}
																				} else {
																					v885 = v883;
																					break 'b245;
																				}
																			}
																		} else {
																			v885 = 0u32;
																			break 'b245;
																		}
																	} else {
																		v885 = 0u32;
																		break 'b245;
																	}
																}
																(((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v885);
																break 'b228;
															} else {
																break 'b228;
															}
														}
														v860 = fla(cx.fp as u64 + 50432, 8);
														v864 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v302, 4);
														v865 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v864, v865), v577), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v869 = fla(cx.fp as u64 + 50436, 8);
														v873 = (((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v873 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v820, v821) = (v470, v471);
														break 'b242;
													}
												}
												v823 = fla(cx.fp as u64 + 50432, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
												(v761, v762, v763, v764) = (v468, v785, v820, v821);
												break 'b171;
											}
										}
									}
								}
								'b199: {
									v765 = fla(cx.fp as u64 + 47104, 8);
									cpyb((cx.fp as u64 + 47104), (cx.fp as u64 + 51712), &v11, 8);
									cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 47104), &v11, 8);
									v770 = and_r(v505, splat(if ((v444 != 4294967295u32)) { u32::MAX } else { 0 }));
									v771 = any(&v770);
									if v771 {
										'b210: {
											if v771 {
												v930 = v120.wrapping_add(32u64);
												v931 = (((v930 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v931)) {
													v908 = 0u32;
													'l222: loop {
														v909 = v444.wrapping_add(v472);
														v910 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v911 = add_r(splat(v909 as u32), v910);
														v912 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
														v913 = i321d6cce1407f050(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v770, v181, v912, v492, v908);
														ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v770, v177, v911, v908, v913);
														if v771 {
															v937 = v908.wrapping_add(1u32);
															if v771 {
																v940 = (((v930 as u64)) as *const u32).read_unaligned();
																if ((v937 < v940)) {
																	v908 = v937;
																	continue 'l222;
																} else {
																	break 'b210;
																}
															} else {
																break 'b210;
															}
														} else {
															break 'b210;
														}
													}
												} else {
													break 'b210;
												}
											} else {
												break 'b210;
											}
										}
										v916 = v444.wrapping_add(v472);
										v917 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v918 = add_r(splat(v916 as u32), v917);
										v920 = (((v177.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v921 = mul_r(splat(4u32 as u32), v918);
										v925 = add64(splat64(v177 as u64), add64(splat64(v920 as u64), cat_w(v921, R([vdupq_n_u32(0); 1]))));
										v926 = v571;
										{ let i = words1(v921); stj_u32(v770, v926, |j| ((0u64.wrapping_add((v920 as u64)).wrapping_add((v177 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ib042596540107bef(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v770, v177, v918, v926);
										break 'b199;
									} else {
										break 'b199;
									}
								}
								'b223: {
									v906 = any(&v574);
									if v906 {
										v946 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v947 = add_r(splat(v473 as u32), v946);
										v948 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v950 = (((v120.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v951 = i321d6cce1407f050(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v574, v181, v948, v492, v950);
										v953 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v947));
										{ let i = words1(v953); stj_u64(v574, v951, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b223;
									} else {
										break 'b223;
									}
								}
								v959 = fla(cx.fp as u64 + 46340, 8);
								v960 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v961 = (((cx.fp as u64 + 46340).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v962 = v472.wrapping_add(v961);
								v963 = fla(cx.fp as u64 + 46852, 8);
								v964 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v965 = (((cx.fp as u64 + 46852).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v966 = v473.wrapping_add(v965);
								v967 = v459.wrapping_add(v102);
								if ((v967 < v237)) {
									(v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v967, v492, v503, v509, v562, v563, v564, v565, v577, v761, v762, v763, v764, v962, v966);
									continue 'l92;
								} else {
									v482 = v966;
									break 'b93;
								}
							}
						} else {
							v482 = 0u32;
							break 'b93;
						}
					}
					'b104: {
						if v132 {
							(((v144 as u64)) as *mut u32).write_unaligned(v482);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b111: {
						v976 = (((v144 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v976)) {
							v980 = 1u32;
							'l110: loop {
								v981 = v980.wrapping_shl(1u32 as u32);
								if ((v981 < v976)) {
									v980 = v981;
									continue 'l110;
								} else {
									v984 = v981;
									break 'b111;
								}
							}
						} else {
							v984 = 1u32;
							break 'b111;
						}
					}
					(v990, v991, v992) = (2u32, splat(v47 as u32), splat(v47 as u32));
					'l116: loop {
						v994 = ((v990 <= v984));
						if v994 {
							'b135: {
								v996 = v990.wrapping_shr(1u32 as u32);
								if ((v996 > 0u32)) {
									(v1000, v1001, v1002) = (v996, v991, v992);
									'l134: loop {
										v1003 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v101; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										(v1012, v1013, v1014) = (v11, v1001, v1002);
										'l141: loop {
											'b164: {
												v1015 = any(&v1012);
												if v1015 {
													v1023 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
													v1026 = clt_r(v1023, splat(v984.checked_div(2u32).unwrap_or(0) as u32));
													v1027 = and_r(v1012, v1026);
													v1028 = any(&v1027);
													if v1028 {
														'b193: {
															v1031 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1032 = bsl_r(v1027, { let w0 = words1(v1031); let w1 = words1(splat(v1000 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1033 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1034 = bsl_r(v1027, { let w0 = words1(v1033); let w1 = words1(splat(v1000 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1035 = (v1000 == v996);
															if v1035 {
																v1040 = bsl_r(v1027, add_r(mul_r(v1032, splat(v990 as u32)), v1034), v1013);
																v1047 = v1040;
																break 'b193;
															} else {
																v1045 = bsl_r(v1027, add_r(mul_r(mul_r(v1032, splat(2u32 as u32)), splat(v1000 as u32)), v1034), v1013);
																v1047 = v1045;
																break 'b193;
															}
														}
														'b218: {
															if v1035 {
																v1053 = bsl_r(v1027, sub_r(sub_r(add_r(mul_r(v1032, splat(v990 as u32)), splat(v990 as u32)), splat(1u32 as u32)), v1034), v1014);
																v1058 = v1053;
																break 'b218;
															} else {
																v1056 = bsl_r(v1027, add_r(v1047, splat(v1000 as u32)), v1014);
																v1058 = v1056;
																break 'b218;
															}
														}
														'b250: {
															v1060 = cge_r(v1058, splat(v976 as u32));
															v1061 = and_r(v1027, v1060);
															v1062 = bic_r(v1027, v1061);
															v1063 = any(&v1062);
															if v1063 {
																v1066 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1047));
																v1068 = add64(splat64(v180 as u64), cat_w(v1066, R([vdupq_n_u32(0); 1])));
																v1069 = ld_u64((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v1062, v1066), 1);
																v1071 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1058));
																v1073 = add64(splat64(v180 as u64), cat_w(v1071, R([vdupq_n_u32(0); 1])));
																v1074 = ld_u64((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v1062, v1071), 1);
																v1076 = lt64s(v1074, v1069);
																v1077 = and_r(v1062, v1076);
																v1078 = any(&v1077);
																if v1078 {
																	{ let i = words1(v1066); stj_u64(v1077, v1074, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1071); stj_u64(v1077, v1069, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b250;
																} else {
																	break 'b250;
																}
															} else {
																break 'b250;
															}
														}
														if v1028 {
															v1086 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1027, add_r(v1086, splat(v102 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															(v1012, v1013, v1014) = (v1027, v1047, v1058);
															continue 'l141;
														} else {
															(v1017, v1018) = (v1047, v1058);
															break 'b164;
														}
													} else {
														(v1017, v1018) = (v1013, v1014);
														break 'b164;
													}
												} else {
													(v1017, v1018) = (v1013, v1014);
													break 'b164;
												}
											}
											v1020 = v1000.wrapping_shr(1u32 as u32);
											if ((v1020 > 0u32)) {
												(v1000, v1001, v1002) = (v1020, v1017, v1018);
												continue 'l134;
											} else {
												(v1006, v1007) = (v1017, v1018);
												break 'b135;
											}
										}
									}
								} else {
									(v1006, v1007) = (v991, v992);
									break 'b135;
								}
							}
							v1008 = v990.wrapping_shl(1u32 as u32);
							(v990, v991, v992) = (v1008, v1006, v1007);
							continue 'l116;
						} else {
							(v1093, v1094, v1095, v1096, v1097, v1098, v1099, v1100) = (0u32, splat64(v64 as u64), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32);
							'l128: loop {
								v1102 = ((v1093 < v976));
								if v1102 {
									'b183: {
										v1104 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1093 as u32), v101); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1107 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1109 = clt_r(v1107, splat(v976 as u32));
										v1110 = bic_r(v11, v1109);
										v1111 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1113 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1111));
										v1116 = ld_u64(base_on(&v1109, 0u64.wrapping_add((v180 as u64))), ix_on(v1109, v1113), 1);
										v1118 = bsl_w(v1110, splat64((0i64 as i64) as u64), bsl_w(v1109, v1116, v1094));
										v1119 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1120 = clt_r(v1119, splat(v976 as u32));
										v1121 = v1120;
										v1122 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1123 = ceq_r(v1122, splat(0u32 as u32));
										v1124 = v1123;
										v1125 = bic_r(v1121, v1124);
										v1126 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1129 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1126, splat(1u32 as u32))));
										v1132 = ld_u64(base_on(&v1125, 0u64.wrapping_add((v180 as u64))), ix_on(v1125, v1129), 1);
										v1135 = and_r(v1120, orr_r(v1123, ne64(v1132, v1118)));
										v1136 = fla(cx.fp as u64 + 51456, 8);
										v1137 = v1135;
										v1138 = bic_r(v11, v1137);
										v1140 = bsl_r(v1138, splat(0u32 as u32), bsl_r(v1137, splat(1u32 as u32), v1095));
										if v304 {
											v1143 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											(v1148, v1149, v1150) = (v1140, 1u32, v1096);
											'l153: loop {
												v1151 = { let v = words1(v1148); let l = words1(splat(v1149 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1152 = iota(cx.lid0 % 32);
												v1154 = cge_r(v1152, splat(v1149 as u32));
												v1155 = bic_r(v11, v1154);
												v1157 = bsl_r(v1155, v1148, bsl_r(v1154, v1151, v1150));
												v1159 = cge_r(v301, splat(v1149 as u32));
												v1161 = bsl_r(v1159, add_r(v1148, v1157), v1148);
												v1162 = v1149.wrapping_shl(1u32 as u32);
												if ((v1162 < 16u32)) {
													(v1148, v1149, v1150) = (v1161, v1162, v1157);
													continue 'l153;
												} else {
													v1166 = { let v = words1(v1161); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1166; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1168 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1161, v1140), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1171 = fla(cx.fp as u64 + 55044, 8);
													v1172 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1173 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1173 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1175 = fla(cx.fp as u64 + 56320, 8);
													cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 55040), &v11, 8);
													(v1178, v1179, v1180, v1181) = (v1157, v1097, v1098, v1099);
													break 'b183;
												}
											}
										} else {
											v1146 = fla(cx.fp as u64 + 55296, 4);
											(v1189, v1190, v1191) = (v1140, 1u32, v1097);
											'l154: loop {
												v1192 = { let v = words1(v1189); let l = words1(splat(v1190 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1193 = iota(cx.lid0 % 32);
												v1195 = cge_r(v1193, splat(v1190 as u32));
												v1196 = bic_r(v11, v1195);
												v1198 = bsl_r(v1196, v1189, bsl_r(v1195, v1192, v1191));
												v1200 = cge_r(v301, splat(v1190 as u32));
												v1202 = bsl_r(v1200, add_r(v1189, v1198), v1189);
												v1203 = v1190.wrapping_shl(1u32 as u32);
												if ((v1203 < 16u32)) {
													(v1189, v1190, v1191) = (v1202, v1203, v1198);
													continue 'l154;
												} else {
													'b196: {
														{ let v: R<1> = v1202; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
														v1209 = ceq_r(v301, splat(15u32 as u32));
														v1210 = any(&v1209);
														if v1210 {
															v1214 = add64(splat64(v45 as u64), mul64(cat_w(v302, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v1215 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(v302); stj_u32(v1209, v1215, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b196;
														} else {
															break 'b196;
														}
													}
													'b251: {
														if ((v303 <= 16u32)) {
															v1223 = clt_r(v301, splat(v303 as u32));
															v1224 = bic_r(v11, v1223);
															v1228 = ld_u32(base_on(&v1223, 0u64.wrapping_add((v45 as u64))), ix_on(v1223, v301), 4);
															v1230 = bsl_r(v1224, splat(0u32 as u32), bsl_r(v1223, v1228, v1098));
															(v1240, v1241, v1242) = (v1230, 1u32, v1099);
															'l219: loop {
																v1243 = { let v = words1(v1240); let l = words1(splat(v1241 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v1245 = cge_r(v1193, splat(v1241 as u32));
																v1246 = bic_r(v11, v1245);
																v1248 = bsl_r(v1246, v1240, bsl_r(v1245, v1243, v1242));
																v1250 = cge_r(v301, splat(v1241 as u32));
																v1252 = bsl_r(v1250, add_r(v1240, v1248), v1240);
																v1253 = v1241.wrapping_shl(1u32 as u32);
																if ((v1253 < 16u32)) {
																	(v1240, v1241, v1242) = (v1252, v1253, v1248);
																	continue 'l219;
																} else {
																	v1257 = fla(cx.fp as u64 + 55040, 8);
																	v1258 = sub_r(v1252, v1230);
																	v1260 = { let v = words1(v1258); let l = words1(and_r(v302, splat(15u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1261 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1260, v1261), v1140), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1265 = fla(cx.fp as u64 + 55044, 8);
																	v1266 = { let v = words1(v1252); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v1266, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1233, v1234) = (v1230, v1248);
																	break 'b251;
																}
															}
														} else {
															'b237: {
																if v132 {
																	'b254: {
																		if v132 {
																			if ((0u32 < v303)) {
																				(v1288, v1289) = (0u32, 0u32);
																				'l260: loop {
																					v1292 = v45.wrapping_add((((v1288 as u64)).wrapping_mul(4u64)));
																					v1293 = (((v1292 as u64)) as *const u32).read_unaligned();
																					(((v1292 as u64)) as *mut u32).write_unaligned(v1289);
																					v1295 = v1289.wrapping_add(v1293);
																					if v132 {
																						v1308 = v1288.wrapping_add(1u32);
																						if v132 {
																							if ((v1308 < v303)) {
																								(v1288, v1289) = (v1308, v1295);
																								continue 'l260;
																							} else {
																								v1297 = v1295;
																								break 'b254;
																							}
																						} else {
																							v1297 = v1295;
																							break 'b254;
																						}
																					} else {
																						v1297 = v1295;
																						break 'b254;
																					}
																				}
																			} else {
																				v1297 = 0u32;
																				break 'b254;
																			}
																		} else {
																			v1297 = 0u32;
																			break 'b254;
																		}
																	}
																	(((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1297);
																	break 'b237;
																} else {
																	break 'b237;
																}
															}
															v1272 = fla(cx.fp as u64 + 55040, 8);
															v1276 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v302, 4);
															v1277 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1276, v1277), v1140), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1281 = fla(cx.fp as u64 + 55044, 8);
															v1285 = (((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1285 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v1233, v1234) = (v1098, v1099);
															break 'b251;
														}
													}
													v1236 = fla(cx.fp as u64 + 55040, 8);
													v1237 = fla(cx.fp as u64 + 56320, 8);
													cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 55040), &v11, 8);
													(v1178, v1179, v1180, v1181) = (v1096, v1198, v1233, v1234);
													break 'b183;
												}
											}
										}
									}
									'b205: {
										v1182 = fla(cx.fp as u64 + 56320, 8);
										v1183 = fla(cx.fp as u64 + 51712, 8);
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 56320), &v11, 8);
										cpyb((cx.fp as u64 + 51456), (cx.fp as u64 + 51712), &v11, 8);
										v1187 = any(&v1137);
										if v1187 {
											v1316 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v1319 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1100 as u32), v1316)));
											{ let i = words1(v1319); stj_u64(v1137, v1118, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b205;
										} else {
											break 'b205;
										}
									}
									v1325 = fla(cx.fp as u64 + 51460, 8);
									v1326 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v1327 = (((cx.fp as u64 + 51460).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
									v1328 = v1100.wrapping_add(v1327);
									v1330 = v1093.wrapping_add(v102);
									(v1093, v1094, v1095, v1096, v1097, v1098, v1099, v1100) = (v1330, v1118, v1140, v1178, v1179, v1180, v1181, v1328);
									continue 'l128;
								} else {
									if v132 {
										v1332 = v180.wrapping_add(320u64);
										(((v1332 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1100)) as u64)));
										v1337 = v180.wrapping_add(328u64);
										(((v1337 as u64)) as *mut u64).write_unaligned(((v1100 as u64)));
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

/// `docs_of_docs_of_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ccf8dbfa5adcada(cx: Cx) {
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
	ie70e117623c7bd2a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `kill_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cfd90d907d7be76(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	'b3: {
		v0 = k;
		v7 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v12 = mul_r(splat(4u32 as u32), a1);
		v13 = add_r(splat(v9 as u32), v12);
		v16 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v13), 1);
		v17 = mul_r(splat(4u32 as u32), a2);
		v18 = add_r(splat(v9 as u32), v17);
		v21 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v18), 1);
		v23 = cne_r(v16, v21);
		v24 = and_r(v0, v23);
		v25 = clt_r(v16, v21);
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = add_r(splat(v11 as u32), v12);
			v32 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v29), 1);
			v33 = add_r(splat(v11 as u32), v17);
			v36 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v33), 1);
			v38 = cne_r(v32, v36);
			v39 = and_r(v26, v38);
			v41 = bsl_r(v39, clt_r(v32, v36), v25);
			v42 = orr_r(v24, v39);
			v43 = bic_r(v26, v42);
			v45 = bsl_r(v43, clt_r(a1, a2), v41);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v25;
			break 'b3;
		}
	}
	return v48;
}

/// `member_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d255afe6c0911eb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v40: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v84: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v86: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = ib4d5cdf535c2f234(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v3, v19, 0u32, add_r(splat(v28 as u32), a2), 1u32, 0u64);
			v32 = lo::<1, 2>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = i188aea2998c11a4b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = i779acf4345e9dbbd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v37, v20, a2);
					v44 = bsl_r(v37, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v35);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v35;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = bic_r(v3, v49);
			v51 = any(&v50);
			if v51 {
				v53 = fla(cx.fp as u64 + 8448, 352);
				v54 = fla(cx.fp as u64 + 19712, 352);
				i19c46680895d6e21(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, a0, v22, v20, a2, v24);
				v56 = fla(cx.fp as u64 + 50688, 352);
				cpyb((cx.fp as u64 + 19712), (cx.fp as u64 + 50688), &v50, 352);
				cpyb((cx.fp as u64 + 8448), (cx.fp as u64 + 19712), &v50, 352);
				v59 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, v53);
				(v62, v63, v64, v65) = (v50, v59, v49, splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								(v81, v82, v83) = (v75, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
								'l15: loop {
									'b20: {
										v84 = any(&v81);
										if v84 {
											v97 = and_r(clt_r(v82, splat(v24 as u32)), v83);
											v98 = and_r(v81, v97);
											v99 = any(&v98);
											if v99 {
												v103 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v98, add64(v53, splat64(184u64 as u64)), v63, v82);
												v104 = i157d8000cbf044be(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v98, v20, a2, v82);
												v106 = bsl_r(v98, eq64(v103, v104), v83);
												v107 = bic_r(v98, v64);
												v108 = any(&v107);
												if v108 {
													v112 = bsl_r(v107, add_r(v82, splat(1u32 as u32)), v82);
													(v81, v82, v83) = (v107, v112, v106);
													continue 'l15;
												} else {
													v86 = v106;
													break 'b20;
												}
											} else {
												v86 = v83;
												break 'b20;
											}
										} else {
											v86 = v83;
											break 'b20;
										}
									}
									v87 = bic_r(v75, v64);
									v88 = v86;
									v89 = and_r(v87, v88);
									v90 = bsl_r(v89, v63, v65);
									v91 = orr_r(v64, v89);
									v92 = bic_r(v75, v91);
									v93 = any(&v92);
									if v93 {
										v115 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v92, v53);
										v116 = bsl_r(v92, v115, v63);
										(v62, v63, v64, v65) = (v92, v116, v91, v90);
										continue 'l9;
									} else {
										(v68, v69) = (v91, v90);
										break 'b14;
									}
								}
							} else {
								(v68, v69) = (v64, v65);
								break 'b14;
							}
						} else {
							(v68, v69) = (v64, v65);
							break 'b14;
						}
					}
					v70 = bic_r(v50, v68);
					v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
					v40 = v71;
					break 'b3;
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `rr_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d41b77645fc83a3(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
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
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i0ed98e5fa6da1de1(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v11, v12, v13, a1);
	v16 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v14));
	v19 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v16), 1);
	return v19;
}

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d6b80304aa19a4b(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 208);
				v25 = fla(cx.fp as u64 + 14080, 208);
				v26 = any(&v16);
				if v26 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
				v63 = (((v42 as u64)) as *const u32).read_unaligned();
				v64 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v63 as u32));
				v65 = fla(cx.fp as u64 + 25088, 104);
				v67 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v68 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v67 as u32));
				v69 = fla(cx.fp as u64 + 32256, 64);
				cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
				v71 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v73 = lda_u32(add64(v71, splat64(4u64 as u64)), v3);
				v74 = fla(cx.fp as u64 + 28416, 104);
				v75 = (l64(v68)[first(&v3)] as u64);
				v77 = eq64(v68, splat64(v75 as u64));
				v78 = bic_r(v3, v77);
				v79 = (l64(v24)[first(&v3)] as u64);
				v81 = eq64(v24, splat64(v79 as u64));
				v82 = bic_r(v3, v81);
				v83 = orr_r(v78, v82);
				v84 = any(&v83);
				if v84 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v68, v24, v73);
					v87 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
					break 'b12;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v75, v79, v73);
					v91 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v3, 104);
			cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
			v96 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v98 = lda_u32(add64(v96, splat64(8u64 as u64)), v3);
			v100 = cne_r(v98, splat(0u32 as u32));
			v101 = bic_r(v3, v100);
			v102 = fla(cx.fp as u64 + 25164, 104);
			v103 = ld_u32(((cx.fp as u64 + 25164)) as *const u8, iota(0), 104);
			v104 = mul_r(splat(2u32 as u32), v103);
			v105 = fla(cx.fp as u64 + 25180, 104);
			v106 = ld_u32(((cx.fp as u64 + 25180)) as *const u8, iota(0), 104);
			v108 = bsl_r(v101, mul_r(v104, v106), splat(0u32 as u32));
			v30 = v108;
			break 'b5;
		} else {
			v28 = i755e65a987aedd7a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `semi_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d8245305bef8656(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: R<1>, a4: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u32;
	let mut v52: i32;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: u32;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v88: R<1>;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v102: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v127: R<1>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v19 = (cx.fp as u64 + 6656);
		v20 = (cx.fp as u64 + 9984);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v22 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v22 as u32)));
		v25 = (cx.fp as u64 + 9988);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (cx.fp as u64 + 10240);
		{ let f = [(v20 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 8); }
		v32 = (cx.fp as u64 + 6912);
		{ let f = [(v30 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v32 as u64) as *mut u8, 8); }
		{ let f = [(v32 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v19 as u64) as *mut u8, 8); }
		v35 = (cx.fp as u64 + 7168);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		{ let f = [(v20 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 8); }
		v46 = (cx.fp as u64 + 7424);
		{ let f = [(v30 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v46 as u64) as *mut u8, 8); }
		{ let f = [(v46 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v35 as u64) as *mut u8, 8); }
		v50 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v50 != 0u32)) as i32);
		v53 = (((v19 as u64)) as *const u32).read_unaligned();
		v54 = ica083ea5cfe77d85(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v53 as u32), a3);
		v55 = (cx.fp as u64 + 6660);
		v56 = (((v55 as u64)) as *const u32).read_unaligned();
		v57 = ica083ea5cfe77d85(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v56 as u32), a3);
		v60 = and_r(v54, ceq_r(v57, R([vdupq_n_u32(0); 1])));
		v61 = and_r(v0, v60);
		v62 = any(&v61);
		if v62 {
			'b6: {
				v64 = (((v19 as u64)) as *const u32).read_unaligned();
				(((a4 as u64)) as *mut u32).write_unaligned(v64);
				v66 = (!a2);
				if v66 {
					v88 = splat(if v66 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v75 = (((v35 as u64)) as *const u32).read_unaligned();
					v77 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v78 = (((v19 as u64)) as *const u32).read_unaligned();
					v80 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v81 = ia036021d7ec5c288(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v61, a0, splat(v78 as u32), a3, splat(v80 as u32));
					v82 = ia9123bd24e07fd6a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v61, a0, v75, v77, v81);
					v86 = bsl_r(v61, cne_r(and_r(cne_r(v82, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v66 { u32::MAX } else { 0 }));
					v88 = v86;
					break 'b6;
				}
			}
			v89 = v88;
			v90 = bic_r(v61, v89);
			v91 = bsl_r(v90, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v69, v70) = (v61, v91);
			break 'b5;
		} else {
			(v69, v70) = (v6, splat(v16 as u32));
			break 'b5;
		}
	}
	'b11: {
		v71 = bic_r(v0, v69);
		v72 = any(&v71);
		if v72 {
			'b14: {
				v93 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
				v95 = and_r(v57, v93);
				v96 = and_r(v71, v95);
				v97 = any(&v96);
				if v97 {
					'b15: {
						v102 = (((v55 as u64)) as *const u32).read_unaligned();
						(((a4 as u64)) as *mut u32).write_unaligned(v102);
						v104 = (!a2);
						if v104 {
							v127 = splat(if v104 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v113 = (cx.fp as u64 + 7172);
							v114 = (((v113 as u64)) as *const u32).read_unaligned();
							v116 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v117 = (((v55 as u64)) as *const u32).read_unaligned();
							v119 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v120 = ia036021d7ec5c288(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v96, a0, splat(v117 as u32), a3, splat(v119 as u32));
							v121 = ia9123bd24e07fd6a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v96, a0, v114, v116, v120);
							v125 = bsl_r(v96, cne_r(and_r(cne_r(v121, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v104 { u32::MAX } else { 0 }));
							v127 = v125;
							break 'b15;
						}
					}
					v128 = v127;
					v129 = bic_r(v96, v128);
					v131 = bsl_r(v96, bsl_r(v129, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v70);
					v132 = orr_r(v69, v96);
					(v107, v108) = (v132, v131);
					break 'b14;
				} else {
					(v107, v108) = (v69, v70);
					break 'b14;
				}
			}
			v109 = bic_r(v71, v107);
			v110 = any(&v109);
			if v110 {
				v136 = orr_r(v93, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v137 = and_r(v109, v136);
				v138 = bsl_r(v137, splat((0i64 as i32) as u32), v108);
				v139 = orr_r(v107, v137);
				v140 = bic_r(v109, v139);
				v141 = any(&v140);
				if v141 {
					v144 = (((v55 as u64)) as *const u32).read_unaligned();
					(((a4 as u64)) as *mut u32).write_unaligned(v144);
					v146 = (((v55 as u64)) as *const u32).read_unaligned();
					v148 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v149 = ia036021d7ec5c288(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v140, a0, splat(v146 as u32), a3, splat(v148 as u32));
					v150 = (((v35 as u64)) as *const u32).read_unaligned();
					v151 = a1.wrapping_add(44u64);
					v152 = (((v151 as u64)) as *const u32).read_unaligned();
					v153 = ia9123bd24e07fd6a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v150, v152, v149);
					v155 = and_r(cne_r(v153, splat(4294967295u32 as u32)), splat(1));
					v156 = (cx.fp as u64 + 7172);
					v157 = (((v156 as u64)) as *const u32).read_unaligned();
					v158 = (((v151 as u64)) as *const u32).read_unaligned();
					v159 = ia9123bd24e07fd6a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v157, v158, v149);
					v161 = and_r(cne_r(v159, splat(4294967295u32 as u32)), splat(1));
					v163 = ceq_r(v161, v155);
					v164 = and_r(v140, v163);
					v165 = bsl_r(v164, splat((0i64 as i32) as u32), v138);
					v166 = orr_r(v139, v164);
					v167 = bic_r(v140, v166);
					v169 = cne_r(v161, splat(v52 as u32));
					v170 = bic_r(v167, v169);
					v172 = bsl_r(v167, bsl_r(v170, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v165);
					v100 = v172;
					break 'b11;
				} else {
					v100 = v138;
					break 'b11;
				}
			} else {
				v100 = v108;
				break 'b11;
			}
		} else {
			v100 = v70;
			break 'b11;
		}
	}
	return v100;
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

/// `state_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4db609b5cf03611f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = ic635dc5db2702610(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 18432), &v0, 80);
	v10 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), a3);
	return v10;
}

/// `chains_finish_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4dc1efe882f56684(cx: Cx) {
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
	ib5088d593c3fb5a1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4df9e7a4f7514df0(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 208);
				v21 = fla(cx.fp as u64 + 14080, 208);
				v22 = any(&v12);
				if v22 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
					v29 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v1, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, a1, a2, true);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v1, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v1, 208);
				v37 = fla(cx.fp as u64 + 20736, 64);
				v38 = a1.wrapping_add(4u64);
				v39 = (((v38 as u64)) as *const u32).read_unaligned();
				v40 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7628, 208);
				v42 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v43 = fla(cx.fp as u64 + 22784, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v59 as u32));
			v61 = fla(cx.fp as u64 + 20748, 64);
			v62 = ld_u32(((cx.fp as u64 + 20748)) as *const u8, iota(0), 64);
			v26 = v62;
			break 'b5;
		} else {
			v24 = i7a5228561a924bb7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `wv_wave`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e45d9e1fabf1809(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v18 = lda_u32(add64(a0, cat_w(add_r(v13, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v22 = lda_u32(add64(a0, cat_w(add_r(v18, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v26 = v22;
			break 'b3;
		} else {
			v24 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

