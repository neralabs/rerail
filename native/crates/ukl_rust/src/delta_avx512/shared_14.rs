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
pub(super) unsafe fn i2398cfba231c0779(cx: Cx) {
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
				ib7d179c2498065df(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v181, v183);
				v223 = fla(cx.fp as u64 + 60928, 24);
				cpy(at((cx.fp as u64 + 39936), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v11, 24);
				cpy(at((cx.fp as u64 + 39168), iota(0), 24), at((cx.fp as u64 + 39936), iota(0), 24), &v11, 24);
				v226 = fla(cx.fp as u64 + 40704, 24);
				v227 = fla(cx.fp as u64 + 41472, 24);
				ib7d179c2498065df(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v181, v199);
				cpy(at((cx.fp as u64 + 41472), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v11, 24);
				cpy(at((cx.fp as u64 + 40704), iota(0), 24), at((cx.fp as u64 + 41472), iota(0), 24), &v11, 24);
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
								v266 = i6d8597e9cb32de03(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v262, splat64(v181 as u64), v220, v255);
								v267 = cne_r(v266, splat(4294967295u32 as u32));
								v268 = v267;
								v269 = and_r(v262, v268);
								v270 = any(&v269);
								if v270 {
									v273 = fla(cx.fp as u64 + 44032, 4);
									v274 = i88e4015b99d50a6c(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v269, splat64(v181 as u64), v120, false, v266, v273);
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
									v315 = if33f70154cf6c1f9(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v308, splat64(v181 as u64), v226, splat64(v199 as u64), v313, v293, v314);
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
											v339 = i873d80d83c705acd(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v321, v181, v183, v335, v337, v338, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v252);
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
										v487 = i6d8597e9cb32de03(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v478, splat64(v181 as u64), v220, v474);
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
										v498 = i88e4015b99d50a6c(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v494, splat64(v181 as u64), v120, false, v492, v475);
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
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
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
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v562, v563, v564, v565) = (v463, v591, v626, v627);
												break 'b131;
											}
										}
									}
								}
								'b171: {
									v566 = fla(cx.fp as u64 + 51712, 8);
									v567 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v11, 8);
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
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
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
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v761, v762, v763, v764) = (v468, v785, v820, v821);
												break 'b171;
											}
										}
									}
								}
								'b199: {
									v765 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v11, 8);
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
														v913 = i34c6459356728b3e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v770, v181, v912, v492, v908);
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
										v951 = i34c6459356728b3e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v574, v181, v948, v492, v950);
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
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v11, 8);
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
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v11, 8);
													(v1178, v1179, v1180, v1181) = (v1096, v1198, v1233, v1234);
													break 'b183;
												}
											}
										}
									}
									'b205: {
										v1182 = fla(cx.fp as u64 + 56320, 8);
										v1183 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 56320), iota(0), 8), &v11, 8);
										cpy(at((cx.fp as u64 + 51456), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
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

/// `ch_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23a6f9abc625dcb9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v15: i64;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v32: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v56: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v61: R<1>;
	let mut v65: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v112: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v15 = 0i64;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30, v31) = (v1, splat(12u32 as u32), splat(v8 as u32), v6, splat64(v15 as u64));
			'l3: loop {
				'b9: {
					v32 = any(&v27);
					if v32 {
						v38 = clt_r(v28, a2);
						v39 = and_r(v27, v38);
						v40 = any(&v39);
						if v40 {
							v48 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v28, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v39);
							(v51, v52, v53, v54, v55) = (v39, splat(0u32 as u32), v29, v30, v31);
							'l10: loop {
								'b15: {
									v56 = any(&v51);
									if v56 {
										v68 = clt_r(v52, v48);
										v69 = and_r(v51, v68);
										v70 = any(&v69);
										if v70 {
											'b20: {
												v73 = add_r(v28, splat(8u32 as u32));
												v75 = add_r(v73, mul_r(splat(4u32 as u32), v52));
												v77 = cge_r(v75, a2);
												v78 = and_r(v69, v77);
												v79 = bsl_r(v78, splat(4294967295u32 as u32), v53);
												v80 = orr_r(v54, v78);
												v81 = bic_r(v69, v80);
												v82 = any(&v81);
												if v82 {
													'b21: {
														v89 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v75)), R([vdupq_n_u32(0); 1]))), v81);
														v90 = ceq_r(v89, splat(1u32 as u32));
														v91 = v90;
														v92 = and_r(v81, v91);
														v93 = any(&v92);
														if v93 {
															v104 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v75, splat(2u32 as u32))));
															v107 = lda_u32(add64(a0, cat_w(v104, R([vdupq_n_u32(0); 1]))), v92);
															v108 = cat_w(v107, R([vdupq_n_u32(0); 1]));
															v112 = lda_u32(add64(a0, cat_w(add_r(v104, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
															v117 = bsl_w(v92, orr_r(v108, shl64(cat_w(v112, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v55);
															v119 = bsl_r(v92, eq64(v117, a3), v90);
															(v122, v123) = (v119, v117);
															break 'b21;
														} else {
															(v122, v123) = (v90, v55);
															break 'b21;
														}
													}
													v124 = v122;
													v125 = and_r(v81, v124);
													v126 = bsl_r(v125, v75, v79);
													v127 = orr_r(v80, v125);
													(v96, v97, v98) = (v127, v126, v123);
													break 'b20;
												} else {
													(v96, v97, v98) = (v80, v79, v55);
													break 'b20;
												}
											}
											v99 = bic_r(v69, v96);
											v100 = any(&v99);
											if v100 {
												v130 = bsl_r(v99, add_r(v52, splat(1u32 as u32)), v52);
												(v51, v52, v53, v54, v55) = (v99, v130, v97, v96, v98);
												continue 'l10;
											} else {
												(v58, v59, v60) = (v96, v97, v98);
												break 'b15;
											}
										} else {
											(v58, v59, v60) = (v54, v53, v55);
											break 'b15;
										}
									} else {
										(v58, v59, v60) = (v54, v53, v55);
										break 'b15;
									}
								}
								v61 = bic_r(v39, v58);
								v65 = bsl_r(v61, add_r(v28, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v48))), v28);
								(v27, v28, v29, v30, v31) = (v61, v65, v59, v58, v60);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v34 = bic_r(v1, v30);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v29);
				v25 = v35;
				break 'b4;
			}
		} else {
			v23 = ib09915ea77994baa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, a1, a2, a3);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23eddca8be20f964(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v11: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v45: bool;
	let mut v58: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v98: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			'b8: {
				v24 = (a4 as u32);
				v28 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v32 = cne_r(and_r(ne64(v28, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v33 = and_r(v3, v32);
				v34 = bic_r(v3, v32);
				v35 = any(&v33);
				if v35 {
					'b10: {
						v41 = bsl_r(v33, splat(a1 as u32), splat(0u32 as u32));
						if v35 {
							(v47, v48, v49, v50, v51, v52, v53, v54) = (v33, v41, splat64(0u64 as u64), splat(v11 as u32), splat(v11 as u32), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v58 = lda_u32(add64(a0, cat_w(add_r(v48, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
									v62 = lda_u64(add64(a0, cat_w(add_r(v48, splat(144u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
									v63 = bsl_w(v47, v62, v49);
									v65 = and_r(clt_r(a2, v58), splat(1));
									v72 = cne_r(and_r(and_r(v65, and_r(ne64(v63, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v73 = and_r(v47, v72);
									v74 = bic_r(v47, v72);
									v75 = any(&v73);
									if v75 {
										v85 = lda_u32(add64(a0, cat_w(add_r(v48, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v73);
										v88 = cne_r(and_r(v85, splat(64u32 as u32)), splat(0u32 as u32));
										v89 = and_r(v73, v88);
										v90 = bic_r(v73, v88);
										v92 = bsl_r(v90, v48, bsl_r(v89, splat(v24 as u32), v50));
										v94 = add_r(v92, (lo::<1, 2>(v63)));
										v98 = lda_u64(add64(a0, cat_w(add_r(v48, splat(152u32 as u32)), R([vdupq_n_u32(0); 1]))), v73);
										v102 = lda_u32(add64(a0, cat_w(add_r(v48, splat(160u32 as u32)), R([vdupq_n_u32(0); 1]))), v73);
										v104 = and_r(ne64(v98, splat64(0u64 as u64)), splat(1));
										v108 = and_r(and_r(v104, and_r(clt_r(a2, v102), splat(1))), splat(0xff));
										v110 = add_r(v48, (lo::<1, 2>(v98)));
										v113 = cne_r(v108, splat((0i64 as i32) as u32));
										v114 = and_r(v73, v113);
										v115 = bic_r(v73, v113);
										v117 = bsl_r(v115, v94, bsl_r(v114, v110, v51));
										v118 = bsl_r(v73, v117, v48);
										(v121, v122, v123) = (v118, v92, v117);
										break 'b17;
									} else {
										(v121, v122, v123) = (v48, v50, v51);
										break 'b17;
									}
								}
								v124 = bsl_r(v74, v121, v52);
								v125 = bsl_r(v74, v58, v53);
								v126 = orr_r(v54, v74);
								v127 = bic_r(v47, v126);
								v128 = any(&v127);
								if v128 {
									(v47, v48, v49, v50, v51, v52, v53, v54) = (v127, v121, v63, v122, v123, v124, v125, v126);
									continue 'l9;
								} else {
									(v77, v78) = (v125, v124);
									break 'b10;
								}
							}
						} else {
							(v77, v78) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v35 {
						v132 = sub_r(a2, v77);
						v134 = i12f46a0b3b36863d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v33, a0, add_r(v78, splat(40u32 as u32)), v132, a3);
						v135 = bsl_w(v33, v134, splat64(0u64 as u64));
						v44 = v135;
						break 'b8;
					} else {
						v44 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v44 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v45 = any(&v34);
			if v45 {
				v141 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v34);
				v142 = sub_r(a2, v141);
				v144 = i12f46a0b3b36863d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v34, a0, splat(a1.wrapping_add(40u32) as u32), v142, a3);
				v145 = bsl_w(v34, v144, v44);
				v39 = v145;
				break 'b5;
			} else {
				v39 = v44;
				break 'b5;
			}
		} else {
			v37 = i77ab6283cb959622(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wave_gate_lowest_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23f0ddd7af049b52(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<1>;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v101: R<1>;
	let mut v97: u32;
	let mut v99: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v102: R<1>;
	let mut v105: u32;
	let mut v106: u64;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: u64;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37888);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v69 = a4.wrapping_add(v68);
			v70 = a5.wrapping_add(v68);
			v73 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v78 = (((v69.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v79 = cge_r(v73, splat(v78 as u32));
			v80 = v79;
			v81 = bic_r(v5, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v85 = (((v70.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v86 = (v85 != 0u32);
					if v86 {
						v101 = splat(if v86 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v97 = (((v70.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v99 = bsl_r(v81, splat(if ((v97 != 0u32)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
						v101 = v99;
						break 'b8;
					}
				}
				v102 = bsl_r(v81, v101, v79);
				v89 = v102;
				break 'b7;
			} else {
				v89 = v79;
				break 'b7;
			}
		}
		v90 = v89;
		v91 = and_r(v5, v90);
		v92 = bic_r(v5, v91);
		v93 = any(&v92);
		if v93 {
			v105 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v106 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v92, v48, v105);
			v107 = mul_r(splat(8u32 as u32), v73);
			v110 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v107, splat(5u32 as u32))));
			v113 = ld_u32((0u64.wrapping_add((v106 as u64))) as *const u8, ix_on(v92, v110), 1);
			v115 = ceq_r(v113, splat(1u32 as u32));
			v116 = and_r(v92, v115);
			v117 = any(&v116);
			if v117 {
				v120 = v106.wrapping_add(372u64);
				v123 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v107, splat(4u32 as u32))));
				v126 = ld_u32((0u64.wrapping_add((v106 as u64))) as *const u8, ix_on(v116, v123), 1);
				{ let b = bits(&v116); let xs = words1(sub_r(splat(4294967295u32 as u32), v126)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v120 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `layer_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2409ab61d1ea4511(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v6: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `wv_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2437745111504723(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v13: R<1>;
	let mut v16: u32;
	let mut v19: i64;
	let mut v32: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v105: R<2>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v398: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: u32;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: u32;
	let mut v259: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v348: R<1>;
	let mut v352: R<1>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<2>;
	let mut v366: bool;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: u32;
	let mut v373: R<1>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v19 = 0i64;
	v32 = false;
	v33 = 0u64;
	v34 = (((a3 as u64)) as *const u64).read_unaligned();
	v36 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v37 = a4.wrapping_add(324u64);
	v38 = (((v37 as u64)) as *const u32).read_unaligned();
	v42 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v38 as u32), a5), splat(0u32 as u32))));
	v45 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v42), 1);
	v47 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v49 = add_r(splat(v47 as u32), mul_r(splat(4u32 as u32), v45));
	v52 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v49), 1);
	v53 = add_r(v52, splat(24u32 as u32));
	v56 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v53), 1);
	v57 = fla(cx.fp as u64 + 8704, 256);
	v58 = fla(cx.fp as u64 + 35840, 256);
	cpy(at((cx.fp as u64 + 35840), iota(0), 256), [(a0 as u64); 16], &v5, 176);
	v60 = fla(cx.fp as u64 + 36016, 256);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a1 as u64), |j| (((cx.fp as u64 + 36016)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 36024, 256);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a2 as u64), |j| (((cx.fp as u64 + 36024)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 36032, 256);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(a4 as u64), |j| (((cx.fp as u64 + 36032)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 36040, 256);
	{ let i = words1(iota(0)); stj_u32(v5, a5, |j| (((cx.fp as u64 + 36040)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	cpy(at((cx.fp as u64 + 35840).wrapping_add(208u64), iota(0), 256), [(a3 as u64); 16], &v5, 48);
	v70 = fla(cx.fp as u64 + 44032, 256);
	cpy(at((cx.fp as u64 + 44032), iota(0), 256), at((cx.fp as u64 + 35840), iota(0), 256), &v5, 256);
	v72 = fla(cx.fp as u64 + 16896, 256);
	cpy(at((cx.fp as u64 + 16896), iota(0), 256), at((cx.fp as u64 + 44032), iota(0), 256), &v5, 256);
	cpy(at((cx.fp as u64 + 8704), iota(0), 256), at((cx.fp as u64 + 16896), iota(0), 256), &v5, 256);
	(v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v5, splat(0u32 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), v13, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v33 as u64), splat(v16 as u32), splat64(v19 as u64), splat64(v33 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v103 = any(&v76);
			if v103 {
				v109 = clt_r(v77, v56);
				v110 = and_r(v76, v109);
				v111 = any(&v110);
				if v111 {
					'b11: {
						v114 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v110, splat64(a1 as u64), v45, v77);
						v116 = add64(splat64(a1 as u64), cat_w(v114, R([vdupq_n_u32(0); 1])));
						v117 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v110, v114), 1);
						v118 = bsl_r(v110, v117, v78);
						v119 = ceq_r(v118, splat(6u32 as u32));
						v122 = bsl_r(v110, orr_r(v119, ceq_r(v118, splat(8u32 as u32))), v79);
						v123 = v122;
						v124 = and_r(v110, v123);
						v125 = orr_r(v80, v124);
						v126 = bic_r(v110, v125);
						v127 = any(&v126);
						if v127 {
							'b12: {
								v130 = add_r(v114, splat(24u32 as u32));
								v132 = add64(splat64(a1 as u64), cat_w(v130, R([vdupq_n_u32(0); 1])));
								v133 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v126, v130), 1);
								v134 = bsl_r(v126, v133, v81);
								v135 = ceq_r(v134, splat(4294967295u32 as u32));
								v136 = v135;
								v137 = bic_r(v126, v136);
								v138 = any(&v137);
								if v138 {
									v164 = add_r(v114, splat(12u32 as u32));
									v167 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v137, v164), 1);
									v169 = bsl_r(v137, and_r(v167, splat(255u32 as u32)), v82);
									v171 = bsl_r(v137, cne_r(v169, splat(255u32 as u32)), v135);
									(v174, v175) = (v171, v169);
									break 'b12;
								} else {
									(v174, v175) = (v135, v82);
									break 'b12;
								}
							}
							'b17: {
								v176 = v174;
								v177 = bic_r(v126, v176);
								v178 = any(&v177);
								if v178 {
									v180 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v177, v114), 1);
									v181 = bsl_r(v177, v180, v83);
									v183 = bsl_r(v177, ceq_r(v181, splat(7u32 as u32)), v174);
									(v186, v187) = (v183, v181);
									break 'b17;
								} else {
									(v186, v187) = (v174, v83);
									break 'b17;
								}
							}
							v188 = v186;
							v189 = and_r(v126, v188);
							v190 = bic_r(v126, v189);
							v191 = any(&v190);
							if v191 {
								'b22: {
									v193 = add_r(v114, splat(4u32 as u32));
									v196 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v190, v193), 1);
									v197 = bsl_r(v190, v196, v84);
									v198 = i0edc04eb6a76f480(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v190, splat64(a2 as u64), v197);
									v199 = ceq_r(v198, splat(4294967295u32 as u32));
									v200 = v199;
									v201 = bic_r(v190, v200);
									v202 = any(&v201);
									if v202 {
										v208 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v198), splat(4u32 as u32))));
										v211 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v201, v208), 1);
										v212 = bsl_r(v201, v211, v85);
										v214 = bsl_r(v201, ceq_r(v212, splat(4294967295u32 as u32)), v199);
										(v217, v218) = (v214, v212);
										break 'b22;
									} else {
										(v217, v218) = (v199, v85);
										break 'b22;
									}
								}
								'b25: {
									v219 = v217;
									v220 = bic_r(v190, v219);
									v221 = any(&v220);
									if v221 {
										v226 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v198), splat(4u32 as u32))));
										v229 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v220, v226), 1);
										v230 = bsl_r(v220, v229, v86);
										v232 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v235 = add_r(add_r(splat(v232 as u32), mul_r(splat(128u32 as u32), v230)), splat(8u32 as u32));
										v238 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v220, v235), 1);
										v240 = bsl_r(v220, cne_r(v238, splat(0u32 as u32)), v87);
										v242 = bsl_r(v220, ceq_r(v240, R([vdupq_n_u32(0); 1])), v217);
										(v245, v246, v247) = (v242, v230, v240);
										break 'b25;
									} else {
										(v245, v246, v247) = (v217, v86, v87);
										break 'b25;
									}
								}
								v248 = v245;
								v249 = and_r(v190, v248);
								v250 = orr_r(v189, v249);
								v251 = bic_r(v190, v125);
								v252 = bic_r(v251, v250);
								v253 = any(&v252);
								if v253 {
									'b30: {
										v255 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v252, v130), 1);
										v256 = bsl_r(v252, v255, v88);
										v257 = add_r(splat(4u32 as u32), v256);
										v258 = (((v37 as u64)) as *const u32).read_unaligned();
										v259 = bsl_r(v252, splat(v258 as u32), v89);
										v264 = bsl_r(v252, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v259, a5), v257))), v90);
										v267 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v252, v264), 1);
										v268 = add_r(v114, splat(12u32 as u32));
										v270 = add64(splat64(a1 as u64), cat_w(v268, R([vdupq_n_u32(0); 1])));
										v271 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v252, v268), 1);
										v274 = bsl_r(v252, and_r(R(core::array::from_fn(|r| vshlq_u32(v271.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v91);
										v276 = ceq_r(v274, splat(2u32 as u32));
										v277 = and_r(v252, v276);
										v278 = bic_r(v252, v276);
										v279 = any(&v277);
										if v279 {
											v282 = i30c6e2184892dbae(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v277, splat64(a2 as u64), splat64(a3 as u64), v198);
											v283 = bsl_r(v277, v282, v92);
											v286 = v283;
											break 'b30;
										} else {
											v286 = v92;
											break 'b30;
										}
									}
									'b33: {
										v287 = bsl_r(v278, splat(4294967295u32 as u32), v286);
										v288 = ceq_r(v287, splat(4294967295u32 as u32));
										v291 = and_r(v288, cne_r(and_r(v267, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v292 = v291;
										v293 = and_r(v252, v292);
										v294 = any(&v293);
										if v294 {
											v296 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v293, splat64(a2 as u64), splat64(a3 as u64), v198);
											v298 = bsl_r(v293, cne_r(v296, splat(4294967295u32 as u32)), v291);
											v301 = v298;
											break 'b33;
										} else {
											v301 = v291;
											break 'b33;
										}
									}
									'b36: {
										v302 = v301;
										v303 = and_r(v252, v302);
										v304 = bic_r(v252, v302);
										v305 = any(&v303);
										if v305 {
											v307 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v303, splat64(a2 as u64), splat64(a3 as u64), v198);
											v308 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v303, splat64(a2 as u64), splat64(a3 as u64), v198);
											v309 = add_r(splat(v36 as u32), v308);
											v313 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v303, v309), 4);
											v314 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v303, a0, v313);
											v315 = bsl_w(v303, v314, v93);
											v317 = lda_u32(add64(v315, splat64(344u64 as u64)), v303);
											v318 = bsl_r(v303, v317, v94);
											v320 = i36deb95b7157b0dd(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v303, a0, a3, v307, v267, sub_r(v318, splat(1u32 as u32)));
											v321 = bsl_w(v303, v320, v95);
											(v324, v325, v326) = (v321, v315, v318);
											break 'b36;
										} else {
											(v324, v325, v326) = (v95, v93, v94);
											break 'b36;
										}
									}
									'b41: {
										v327 = any(&v304);
										if v327 {
											'b42: {
												v330 = cne_r(v287, splat(4294967295u32 as u32));
												v331 = and_r(v304, v330);
												v332 = bic_r(v304, v330);
												v333 = any(&v331);
												if v333 {
													v348 = add_r(splat(v36 as u32), v287);
													v352 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v331, v348), 4);
													v353 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v331, a0, v352);
													v354 = bsl_w(v331, v353, v96);
													v356 = lda_u32(add64(v354, splat64(344u64 as u64)), v331);
													v357 = bsl_r(v331, v356, v97);
													v359 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v331, v354, v267, sub_r(v357, splat(1u32 as u32)));
													v360 = bsl_w(v331, v359, v324);
													(v363, v364, v365) = (v360, v354, v357);
													break 'b42;
												} else {
													(v363, v364, v365) = (v324, v96, v97);
													break 'b42;
												}
											}
											v366 = any(&v332);
											if v366 {
												v368 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v332, v268), 1);
												v371 = bsl_r(v332, and_r(R(core::array::from_fn(|r| vshlq_u32(v368.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v98);
												v372 = (((v37 as u64)) as *const u32).read_unaligned();
												v373 = bsl_r(v332, splat(v372 as u32), v99);
												v378 = bsl_r(v332, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v373, a5), splat(2u32 as u32)))), v100);
												v381 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v332, v378), 1);
												v383 = i985c5da37faf2a20(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v332, v57, v198, v371, v381);
												v387 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v198), splat(1u32 as u32))));
												v390 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v332, v387), 1);
												v391 = bsl_r(v332, v390, v101);
												v393 = i1f380180fbffb6b4(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v332, a0, v383, v267, sub_r(v391, splat(1u32 as u32)));
												v394 = bsl_w(v332, v393, v363);
												(v336, v337, v338, v339, v340, v341, v342) = (v394, v364, v365, v371, v373, v378, v391);
												break 'b41;
											} else {
												(v336, v337, v338, v339, v340, v341, v342) = (v363, v364, v365, v98, v99, v100, v101);
												break 'b41;
											}
										} else {
											(v336, v337, v338, v339, v340, v341, v342) = (v324, v96, v97, v98, v99, v100, v101);
											break 'b41;
										}
									}
									v344 = lt64s(v102, v336);
									v345 = and_r(v252, v344);
									v346 = bsl_w(v345, v336, v102);
									(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v134, v175, v187, v197, v218, v246, v247, v256, v259, v264, v274, v287, v325, v326, v336, v337, v338, v339, v340, v341, v342, v346);
									break 'b11;
								} else {
									(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v134, v175, v187, v197, v218, v246, v247, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
									break 'b11;
								}
							} else {
								(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v134, v175, v187, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
								break 'b11;
							}
						} else {
							(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
							break 'b11;
						}
					}
					if v127 {
						v398 = bsl_r(v126, add_r(v77, splat(1u32 as u32)), v77);
						(v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v126, v398, v118, v122, v125, v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162);
						continue 'l1;
					} else {
						v105 = v162;
						break 'b6;
					}
				} else {
					v105 = v102;
					break 'b6;
				}
			} else {
				v105 = v102;
				break 'b6;
			}
		}
		return add64(v105, splat64((1i64 as i64) as u64));
	}
}

