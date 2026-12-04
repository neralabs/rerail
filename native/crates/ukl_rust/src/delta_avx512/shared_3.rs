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
pub(super) unsafe fn i04b6254f32094872(cx: Cx) {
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
	let mut v177: R<2>;
	let mut v179: u32;
	let mut v180: R<2>;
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
	let mut v451: u64;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v444: u32;
	let mut v445: R<2>;
	let mut v447: u32;
	let mut v414: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v371: R<1>;
	let mut v372: u32;
	let mut v460: u32;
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
	let mut v472: R<1>;
	let mut v473: u32;
	let mut v474: u32;
	let mut v483: u32;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v391: R<1>;
	let mut v475: R<1>;
	let mut v476: R<2>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v485: u64;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v493: R<1>;
	let mut v436: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v981: u32;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v504: R<1>;
	let mut v985: u32;
	let mut v989: u32;
	let mut v505: R<1>;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v986: u32;
	let mut v995: u32;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v517: R<1>;
	let mut v518: u32;
	let mut v521: R<2>;
	let mut v581: R<1>;
	let mut v582: u32;
	let mut v583: R<1>;
	let mut v999: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v584: R<2>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v593: R<1>;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v598: u32;
	let mut v1001: u32;
	let mut v1098: u32;
	let mut v1099: R<2>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1105: u32;
	let mut v525: R<1>;
	let mut v526: u32;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v542: R<1>;
	let mut v543: u32;
	let mut v548: R<1>;
	let mut v550: R<2>;
	let mut v553: R<2>;
	let mut v554: R<1>;
	let mut v555: u32;
	let mut v557: R<2>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v1005: u32;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1107: bool;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v579: R<1>;
	let mut v609: R<2>;
	let mut v610: R<1>;
	let mut v1008: R<2>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1013: u32;
	let mut v1109: R<2>;
	let mut v1112: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1118: R<1>;
	let mut v1121: R<2>;
	let mut v1123: R<2>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1134: R<1>;
	let mut v1137: R<2>;
	let mut v1140: R<1>;
	let mut v1141: R<2>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1145: R<1>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v717: R<1>;
	let mut v718: u32;
	let mut v721: R<2>;
	let mut v775: R<1>;
	let mut v776: u32;
	let mut v777: R<1>;
	let mut v1020: bool;
	let mut v1148: R<2>;
	let mut v1153: R<1>;
	let mut v1154: u32;
	let mut v1155: R<1>;
	let mut v1151: R<2>;
	let mut v1194: R<1>;
	let mut v1195: u32;
	let mut v1196: R<1>;
	let mut v1337: u64;
	let mut v1342: u64;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v778: R<2>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v789: R<1>;
	let mut v791: R<1>;
	let mut v792: u32;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v623: R<1>;
	let mut v625: R<1>;
	let mut v635: R<1>;
	let mut v636: u32;
	let mut v637: R<1>;
	let mut v1028: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1162: R<1>;
	let mut v1164: R<1>;
	let mut v1166: R<1>;
	let mut v1167: u32;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1203: R<1>;
	let mut v1205: R<1>;
	let mut v1207: R<1>;
	let mut v1208: u32;
	let mut v725: R<1>;
	let mut v726: u32;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v736: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v742: R<1>;
	let mut v743: u32;
	let mut v748: R<1>;
	let mut v750: R<2>;
	let mut v753: R<2>;
	let mut v754: R<1>;
	let mut v755: u32;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v638: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v645: R<1>;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v650: u32;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: bool;
	let mut v1025: u32;
	let mut v1171: R<1>;
	let mut v1173: R<2>;
	let mut v1176: R<2>;
	let mut v1177: R<1>;
	let mut v1178: u32;
	let mut v1180: R<2>;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1214: R<1>;
	let mut v1215: bool;
	let mut v767: R<2>;
	let mut v772: R<1>;
	let mut v773: bool;
	let mut v803: R<2>;
	let mut v804: R<1>;
	let mut v654: R<2>;
	let mut v655: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v662: R<2>;
	let mut v663: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v694: u32;
	let mut v669: R<2>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v678: R<2>;
	let mut v682: u32;
	let mut v1045: R<1>;
	let mut v1052: R<1>;
	let mut v1050: R<1>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1192: bool;
	let mut v1219: R<2>;
	let mut v1220: R<1>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v685: u32;
	let mut v686: u32;
	let mut v1321: R<1>;
	let mut v1324: R<1>;
	let mut v934: u64;
	let mut v935: u32;
	let mut v908: bool;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v817: R<1>;
	let mut v819: R<1>;
	let mut v828: R<1>;
	let mut v829: u32;
	let mut v830: R<1>;
	let mut v689: u64;
	let mut v690: u32;
	let mut v692: u32;
	let mut v1058: R<1>;
	let mut v1063: R<1>;
	let mut v1061: R<1>;
	let mut v1330: R<2>;
	let mut v1331: R<1>;
	let mut v1332: u32;
	let mut v1333: u32;
	let mut v1335: u32;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1233: R<1>;
	let mut v1235: R<1>;
	let mut v1245: R<1>;
	let mut v1246: u32;
	let mut v1247: R<1>;
	let mut v910: u32;
	let mut v919: u64;
	let mut v920: u32;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v924: u64;
	let mut v925: R<1>;
	let mut v929: R<2>;
	let mut v930: R<1>;
	let mut v950: u64;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v955: u32;
	let mut v956: R<2>;
	let mut v958: R<1>;
	let mut v831: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v838: R<1>;
	let mut v840: R<1>;
	let mut v842: R<1>;
	let mut v843: u32;
	let mut v705: u32;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: bool;
	let mut v1248: R<1>;
	let mut v1250: R<1>;
	let mut v1251: R<1>;
	let mut v1253: R<1>;
	let mut v1255: R<1>;
	let mut v1257: R<1>;
	let mut v1258: u32;
	let mut v911: u64;
	let mut v912: u32;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<2>;
	let mut v964: R<2>;
	let mut v965: R<1>;
	let mut v966: u32;
	let mut v967: u32;
	let mut v968: R<2>;
	let mut v969: R<1>;
	let mut v970: u32;
	let mut v971: u32;
	let mut v972: u32;
	let mut v847: R<2>;
	let mut v848: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v855: R<2>;
	let mut v856: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v887: u32;
	let mut v862: R<2>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v871: R<2>;
	let mut v875: u32;
	let mut v1071: R<1>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v1076: R<1>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: bool;
	let mut v1262: R<2>;
	let mut v1263: R<1>;
	let mut v1265: R<1>;
	let mut v1266: R<1>;
	let mut v1270: R<2>;
	let mut v1271: R<1>;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1302: u32;
	let mut v1277: R<2>;
	let mut v1281: R<1>;
	let mut v1282: R<1>;
	let mut v1286: R<2>;
	let mut v1290: u32;
	let mut v941: u32;
	let mut v825: R<2>;
	let mut v878: u32;
	let mut v879: u32;
	let mut v1241: R<2>;
	let mut v1242: R<2>;
	let mut v1293: u32;
	let mut v1294: u32;
	let mut v944: u32;
	let mut v882: u64;
	let mut v883: u32;
	let mut v885: u32;
	let mut v1091: R<1>;
	let mut v1297: u64;
	let mut v1298: u32;
	let mut v1300: u32;
	let mut v898: u32;
	let mut v1313: u32;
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
				v177 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v103, splat(v176 as u32));
				v179 = (((v117.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v180 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v103, splat(v179 as u32));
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
				i416612b5ebd95157(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v181, v183);
				v223 = fla(cx.fp as u64 + 60928, 24);
				cpy(at((cx.fp as u64 + 39936), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v11, 24);
				cpy(at((cx.fp as u64 + 39168), iota(0), 24), at((cx.fp as u64 + 39936), iota(0), 24), &v11, 24);
				v226 = fla(cx.fp as u64 + 40704, 24);
				v227 = fla(cx.fp as u64 + 41472, 24);
				i416612b5ebd95157(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v181, v199);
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
								v266 = i614ad08cf8e81097(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v262, splat64(v181 as u64), v220, v255);
								v267 = cne_r(v266, splat(4294967295u32 as u32));
								v268 = v267;
								v269 = and_r(v262, v268);
								v270 = any(&v269);
								if v270 {
									v273 = fla(cx.fp as u64 + 44032, 4);
									v274 = i77926cb29b4e61f0(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v269, splat64(v181 as u64), v120, false, v266, v273);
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
									v315 = i99fb210409e8b5a2(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v308, splat64(v181 as u64), v226, splat64(v199 as u64), v313, v293, v314);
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
											v339 = i11abbfb9734854f3(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v321, v181, v183, v335, v337, v338, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v252);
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
									v451 = (l64(v177)[first(&v131)] as u64);
									v452 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v131, v451, v355);
									v455 = v452;
									break 'b85;
								} else {
									v455 = splat(4294967295u32 as u32);
									break 'b85;
								}
							}
							(((v439 as u64)) as *mut u32).write_unaligned((words1(v455)[last(&v131)] as u32));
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
							(v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474) = (0u32, splat(v47 as u32), splat(v63 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32, 0u32);
							'l92: loop {
								'b103: {
									v475 = add_r(splat(v460 as u32), v101);
									v476 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
									v479 = clt_r(v475, splat(v237 as u32));
									v480 = bic_r(v11, v479);
									v481 = any(&v479);
									if v481 {
										v489 = i614ad08cf8e81097(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v479, splat64(v181 as u64), v220, v475);
										v490 = bsl_r(v479, v489, v461);
										v493 = v490;
										break 'b103;
									} else {
										v493 = v461;
										break 'b103;
									}
								}
								'b109: {
									v494 = bsl_r(v480, splat(4294967295u32 as u32), v493);
									v496 = cne_r(v494, splat(4294967295u32 as u32));
									v497 = bic_r(v11, v496);
									v498 = any(&v496);
									if v498 {
										v500 = i77926cb29b4e61f0(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v496, splat64(v181 as u64), v120, false, v494, v476);
										v501 = bsl_r(v496, v500, v462);
										v504 = v501;
										break 'b109;
									} else {
										v504 = v462;
										break 'b109;
									}
								}
								'b131: {
									v505 = bsl_r(v497, splat((0i64 as i32) as u32), v504);
									v506 = fla(cx.fp as u64 + 46336, 8);
									v507 = cne_r(v505, splat((0i64 as i32) as u32));
									v508 = v507;
									v509 = bic_r(v11, v508);
									v511 = bsl_r(v509, splat(0u32 as u32), bsl_r(v508, splat(1u32 as u32), v463));
									if v304 {
										'b123: {
											v513 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v515 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v517 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v518 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v518 < 16u32)) {
												(v523, v524) = (v511, v464);
												'l122: loop {
													v525 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v526 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v527 = { let v = words1(v523); let l = words1(splat(v526 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v528 = iota(cx.lid0 % 32);
													v530 = cge_r(v528, splat(v526 as u32));
													v531 = bic_r(v11, v530);
													v533 = bsl_r(v531, v523, bsl_r(v530, v527, v524));
													v534 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v536 = cge_r(v301, v534);
													v538 = bsl_r(v536, add_r(v523, v533), v523);
													v539 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v539.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v542 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v543 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v543 < 16u32)) {
														(v523, v524) = (v538, v533);
														continue 'l122;
													} else {
														(v546, v547) = (v538, v533);
														break 'b123;
													}
												}
											} else {
												(v546, v547) = (v511, v464);
												break 'b123;
											}
										}
										v548 = { let v = words1(v546); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v548; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v550 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v546, v511), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v553 = fla(cx.fp as u64 + 50436, 8);
										v554 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v555 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v555 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v557 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										(v564, v565, v566, v567) = (v547, v465, v466, v467);
										break 'b131;
									} else {
										v521 = fla(cx.fp as u64 + 50688, 4);
										(v581, v582, v583) = (v511, 1u32, v465);
										'l119: loop {
											v584 = fla(cx.fp as u64 + 55296, 4);
											v585 = { let v = words1(v581); let l = words1(splat(v582 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v585; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v587 = iota(cx.lid0 % 32);
											v589 = cge_r(v587, splat(v582 as u32));
											v590 = bic_r(v11, v589);
											v591 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v593 = bsl_r(v590, v581, bsl_r(v589, v591, v583));
											v595 = cge_r(v301, splat(v582 as u32));
											v597 = bsl_r(v595, add_r(v581, v593), v581);
											v598 = v582.wrapping_shl(1u32 as u32);
											if ((v598 < 16u32)) {
												(v581, v582, v583) = (v597, v598, v593);
												continue 'l119;
											} else {
												'b140: {
													{ let v: R<1> = v597; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v604 = ceq_r(v301, splat(15u32 as u32));
													v605 = any(&v604);
													if v605 {
														v609 = add64(splat64(v45 as u64), mul64(cat_w(v302, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v610 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v302); stj_u32(v604, v610, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b140;
													} else {
														break 'b140;
													}
												}
												'b189: {
													if ((v303 <= 16u32)) {
														v618 = clt_r(v301, splat(v303 as u32));
														v619 = bic_r(v11, v618);
														v623 = ld_u32(base_on(&v618, 0u64.wrapping_add((v45 as u64))), ix_on(v618, v301), 4);
														v625 = bsl_r(v619, splat(0u32 as u32), bsl_r(v618, v623, v466));
														(v635, v636, v637) = (v625, 1u32, v467);
														'l159: loop {
															v638 = { let v = words1(v635); let l = words1(splat(v636 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v638; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v641 = cge_r(v587, splat(v636 as u32));
															v642 = bic_r(v11, v641);
															v643 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v645 = bsl_r(v642, v635, bsl_r(v641, v643, v637));
															v647 = cge_r(v301, splat(v636 as u32));
															v649 = bsl_r(v647, add_r(v635, v645), v635);
															v650 = v636.wrapping_shl(1u32 as u32);
															if ((v650 < 16u32)) {
																(v635, v636, v637) = (v649, v650, v645);
																continue 'l159;
															} else {
																v654 = fla(cx.fp as u64 + 50432, 8);
																v655 = sub_r(v649, v625);
																v657 = { let v = words1(v655); let l = words1(and_r(v302, splat(15u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v658 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v657, v658), v511), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v662 = fla(cx.fp as u64 + 50436, 8);
																v663 = { let v = words1(v649); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v663, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v628, v629) = (v625, v645);
																break 'b189;
															}
														}
													} else {
														'b178: {
															if v132 {
																'b192: {
																	if v132 {
																		if ((0u32 < v303)) {
																			(v685, v686) = (0u32, 0u32);
																			'l202: loop {
																				v689 = v45.wrapping_add((((v685 as u64)).wrapping_mul(4u64)));
																				v690 = (((v689 as u64)) as *const u32).read_unaligned();
																				(((v689 as u64)) as *mut u32).write_unaligned(v686);
																				v692 = v686.wrapping_add(v690);
																				if v132 {
																					v705 = v685.wrapping_add(1u32);
																					if v132 {
																						if ((v705 < v303)) {
																							(v685, v686) = (v705, v692);
																							continue 'l202;
																						} else {
																							v694 = v692;
																							break 'b192;
																						}
																					} else {
																						v694 = v692;
																						break 'b192;
																					}
																				} else {
																					v694 = v692;
																					break 'b192;
																				}
																			}
																		} else {
																			v694 = 0u32;
																			break 'b192;
																		}
																	} else {
																		v694 = 0u32;
																		break 'b192;
																	}
																}
																(((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v694);
																break 'b178;
															} else {
																break 'b178;
															}
														}
														v669 = fla(cx.fp as u64 + 50432, 8);
														v673 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v302, 4);
														v674 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v673, v674), v511), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v678 = fla(cx.fp as u64 + 50436, 8);
														v682 = (((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v682 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v628, v629) = (v466, v467);
														break 'b189;
													}
												}
												v631 = fla(cx.fp as u64 + 50432, 8);
												v632 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v564, v565, v566, v567) = (v464, v593, v628, v629);
												break 'b131;
											}
										}
									}
								}
								'b171: {
									v568 = fla(cx.fp as u64 + 51712, 8);
									v569 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v11, 8);
									v572 = fla(cx.fp as u64 + 46848, 8);
									v573 = v505;
									v576 = and_r(v507, ceq_r(v573, splat(v252 as u32)));
									v577 = bic_r(v11, v576);
									v579 = bsl_r(v577, splat(0u32 as u32), bsl_r(v576, splat(1u32 as u32), v468));
									if v304 {
										'b156: {
											v713 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v715 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v717 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v718 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v718 < 16u32)) {
												(v723, v724) = (v579, v469);
												'l155: loop {
													v725 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v726 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v727 = { let v = words1(v723); let l = words1(splat(v726 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v728 = iota(cx.lid0 % 32);
													v730 = cge_r(v728, splat(v726 as u32));
													v731 = bic_r(v11, v730);
													v733 = bsl_r(v731, v723, bsl_r(v730, v727, v724));
													v734 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v736 = cge_r(v301, v734);
													v738 = bsl_r(v736, add_r(v723, v733), v723);
													v739 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v739.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v742 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v743 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v743 < 16u32)) {
														(v723, v724) = (v738, v733);
														continue 'l155;
													} else {
														(v746, v747) = (v738, v733);
														break 'b156;
													}
												}
											} else {
												(v746, v747) = (v579, v469);
												break 'b156;
											}
										}
										v748 = { let v = words1(v746); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v748; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v750 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v746, v579), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v753 = fla(cx.fp as u64 + 50436, 8);
										v754 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v755 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v755 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										(v763, v764, v765, v766) = (v747, v470, v471, v472);
										break 'b171;
									} else {
										v721 = fla(cx.fp as u64 + 50688, 4);
										(v775, v776, v777) = (v579, 1u32, v470);
										'l148: loop {
											v778 = fla(cx.fp as u64 + 55296, 4);
											v779 = { let v = words1(v775); let l = words1(splat(v776 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v779; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v781 = iota(cx.lid0 % 32);
											v783 = cge_r(v781, splat(v776 as u32));
											v784 = bic_r(v11, v783);
											v785 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v787 = bsl_r(v784, v775, bsl_r(v783, v785, v777));
											v789 = cge_r(v301, splat(v776 as u32));
											v791 = bsl_r(v789, add_r(v775, v787), v775);
											v792 = v776.wrapping_shl(1u32 as u32);
											if ((v792 < 16u32)) {
												(v775, v776, v777) = (v791, v792, v787);
												continue 'l148;
											} else {
												'b188: {
													{ let v: R<1> = v791; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v798 = ceq_r(v301, splat(15u32 as u32));
													v799 = any(&v798);
													if v799 {
														v803 = add64(splat64(v45 as u64), mul64(cat_w(v302, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v804 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v302); stj_u32(v798, v804, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b188;
													} else {
														break 'b188;
													}
												}
												'b242: {
													if ((v303 <= 16u32)) {
														v812 = clt_r(v301, splat(v303 as u32));
														v813 = bic_r(v11, v812);
														v817 = ld_u32(base_on(&v812, 0u64.wrapping_add((v45 as u64))), ix_on(v812, v301), 4);
														v819 = bsl_r(v813, splat(0u32 as u32), bsl_r(v812, v817, v471));
														(v828, v829, v830) = (v819, 1u32, v472);
														'l213: loop {
															v831 = { let v = words1(v828); let l = words1(splat(v829 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v831; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v834 = cge_r(v781, splat(v829 as u32));
															v835 = bic_r(v11, v834);
															v836 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v838 = bsl_r(v835, v828, bsl_r(v834, v836, v830));
															v840 = cge_r(v301, splat(v829 as u32));
															v842 = bsl_r(v840, add_r(v828, v838), v828);
															v843 = v829.wrapping_shl(1u32 as u32);
															if ((v843 < 16u32)) {
																(v828, v829, v830) = (v842, v843, v838);
																continue 'l213;
															} else {
																v847 = fla(cx.fp as u64 + 50432, 8);
																v848 = sub_r(v842, v819);
																v850 = { let v = words1(v848); let l = words1(and_r(v302, splat(15u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v851 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v850, v851), v579), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v855 = fla(cx.fp as u64 + 50436, 8);
																v856 = { let v = words1(v842); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v856, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v822, v823) = (v819, v838);
																break 'b242;
															}
														}
													} else {
														'b228: {
															if v132 {
																'b245: {
																	if v132 {
																		if ((0u32 < v303)) {
																			(v878, v879) = (0u32, 0u32);
																			'l257: loop {
																				v882 = v45.wrapping_add((((v878 as u64)).wrapping_mul(4u64)));
																				v883 = (((v882 as u64)) as *const u32).read_unaligned();
																				(((v882 as u64)) as *mut u32).write_unaligned(v879);
																				v885 = v879.wrapping_add(v883);
																				if v132 {
																					v898 = v878.wrapping_add(1u32);
																					if v132 {
																						if ((v898 < v303)) {
																							(v878, v879) = (v898, v885);
																							continue 'l257;
																						} else {
																							v887 = v885;
																							break 'b245;
																						}
																					} else {
																						v887 = v885;
																						break 'b245;
																					}
																				} else {
																					v887 = v885;
																					break 'b245;
																				}
																			}
																		} else {
																			v887 = 0u32;
																			break 'b245;
																		}
																	} else {
																		v887 = 0u32;
																		break 'b245;
																	}
																}
																(((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v887);
																break 'b228;
															} else {
																break 'b228;
															}
														}
														v862 = fla(cx.fp as u64 + 50432, 8);
														v866 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v302, 4);
														v867 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v866, v867), v579), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v871 = fla(cx.fp as u64 + 50436, 8);
														v875 = (((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v875 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v822, v823) = (v471, v472);
														break 'b242;
													}
												}
												v825 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v763, v764, v765, v766) = (v469, v787, v822, v823);
												break 'b171;
											}
										}
									}
								}
								'b199: {
									v767 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v11, 8);
									v772 = and_r(v507, splat(if ((v444 != 4294967295u32)) { u32::MAX } else { 0 }));
									v773 = any(&v772);
									if v773 {
										'b210: {
											if v773 {
												v934 = v120.wrapping_add(32u64);
												v935 = (((v934 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v935)) {
													v910 = 0u32;
													'l222: loop {
														v911 = (l64(v177)[first(&v772)] as u64);
														v912 = v444.wrapping_add(v473);
														v913 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v914 = add_r(splat(v912 as u32), v913);
														v915 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
														v916 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v772, v181, v915, v494, splat(v910 as u32));
														i85083f27229e644e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v772, v911, v914, splat(v910 as u32), v916);
														if v773 {
															v941 = v910.wrapping_add(1u32);
															if v773 {
																v944 = (((v934 as u64)) as *const u32).read_unaligned();
																if ((v941 < v944)) {
																	v910 = v941;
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
										v919 = (l64(v177)[first(&v772)] as u64);
										v920 = v444.wrapping_add(v473);
										v921 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v922 = add_r(splat(v920 as u32), v921);
										v924 = (((v919.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v925 = mul_r(splat(4u32 as u32), v922);
										v929 = add64(splat64(v919 as u64), add64(splat64(v924 as u64), cat_w(v925, R([vdupq_n_u32(0); 1]))));
										v930 = v573;
										{ let i = words1(v925); stj_u32(v772, v930, |j| ((0u64.wrapping_add((v924 as u64)).wrapping_add((v919 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i2abcfbca10251669(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v772, v919, v922, v930);
										break 'b199;
									} else {
										break 'b199;
									}
								}
								'b223: {
									v908 = any(&v576);
									if v908 {
										v950 = (l64(v180)[first(&v576)] as u64);
										v951 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v952 = add_r(splat(v474 as u32), v951);
										v953 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v955 = (((v120.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v956 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v576, v181, v953, v494, splat(v955 as u32));
										v958 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v952));
										{ let i = words1(v958); stj_u64(v576, v956, |j| ((0u64.wrapping_add((v950 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b223;
									} else {
										break 'b223;
									}
								}
								v964 = fla(cx.fp as u64 + 46340, 8);
								v965 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v966 = (((cx.fp as u64 + 46340).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v967 = v473.wrapping_add(v966);
								v968 = fla(cx.fp as u64 + 46852, 8);
								v969 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v970 = (((cx.fp as u64 + 46852).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v971 = v474.wrapping_add(v970);
								v972 = v460.wrapping_add(v102);
								if ((v972 < v237)) {
									(v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474) = (v972, v494, v505, v511, v564, v565, v566, v567, v579, v763, v764, v765, v766, v967, v971);
									continue 'l92;
								} else {
									v483 = v971;
									break 'b93;
								}
							}
						} else {
							v483 = 0u32;
							break 'b93;
						}
					}
					'b104: {
						v485 = (l64(v180)[first(&v11)] as u64);
						if v132 {
							(((v144 as u64)) as *mut u32).write_unaligned(v483);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b111: {
						v981 = (((v144 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v981)) {
							v985 = 1u32;
							'l110: loop {
								v986 = v985.wrapping_shl(1u32 as u32);
								if ((v986 < v981)) {
									v985 = v986;
									continue 'l110;
								} else {
									v989 = v986;
									break 'b111;
								}
							}
						} else {
							v989 = 1u32;
							break 'b111;
						}
					}
					(v995, v996, v997) = (2u32, splat(v47 as u32), splat(v47 as u32));
					'l116: loop {
						v999 = ((v995 <= v989));
						if v999 {
							'b135: {
								v1001 = v995.wrapping_shr(1u32 as u32);
								if ((v1001 > 0u32)) {
									(v1005, v1006, v1007) = (v1001, v996, v997);
									'l134: loop {
										v1008 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v101; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										(v1017, v1018, v1019) = (v11, v1006, v1007);
										'l141: loop {
											'b164: {
												v1020 = any(&v1017);
												if v1020 {
													v1028 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
													v1031 = clt_r(v1028, splat(v989.checked_div(2u32).unwrap_or(0) as u32));
													v1032 = and_r(v1017, v1031);
													v1033 = any(&v1032);
													if v1033 {
														'b193: {
															v1036 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1037 = bsl_r(v1032, { let w0 = words1(v1036); let w1 = words1(splat(v1005 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1038 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1039 = bsl_r(v1032, { let w0 = words1(v1038); let w1 = words1(splat(v1005 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1040 = (v1005 == v1001);
															if v1040 {
																v1045 = bsl_r(v1032, add_r(mul_r(v1037, splat(v995 as u32)), v1039), v1018);
																v1052 = v1045;
																break 'b193;
															} else {
																v1050 = bsl_r(v1032, add_r(mul_r(mul_r(v1037, splat(2u32 as u32)), splat(v1005 as u32)), v1039), v1018);
																v1052 = v1050;
																break 'b193;
															}
														}
														'b218: {
															if v1040 {
																v1058 = bsl_r(v1032, sub_r(sub_r(add_r(mul_r(v1037, splat(v995 as u32)), splat(v995 as u32)), splat(1u32 as u32)), v1039), v1019);
																v1063 = v1058;
																break 'b218;
															} else {
																v1061 = bsl_r(v1032, add_r(v1052, splat(v1005 as u32)), v1019);
																v1063 = v1061;
																break 'b218;
															}
														}
														'b250: {
															v1065 = cge_r(v1063, splat(v981 as u32));
															v1066 = and_r(v1032, v1065);
															v1067 = bic_r(v1032, v1066);
															v1068 = any(&v1067);
															if v1068 {
																v1071 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1052));
																v1073 = add64(splat64(v485 as u64), cat_w(v1071, R([vdupq_n_u32(0); 1])));
																v1074 = ld_u64((0u64.wrapping_add((v485 as u64))) as *const u8, ix_on(v1067, v1071), 1);
																v1076 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1063));
																v1078 = add64(splat64(v485 as u64), cat_w(v1076, R([vdupq_n_u32(0); 1])));
																v1079 = ld_u64((0u64.wrapping_add((v485 as u64))) as *const u8, ix_on(v1067, v1076), 1);
																v1081 = lt64s(v1079, v1074);
																v1082 = and_r(v1067, v1081);
																v1083 = any(&v1082);
																if v1083 {
																	{ let i = words1(v1071); stj_u64(v1082, v1079, |j| ((0u64.wrapping_add((v485 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1076); stj_u64(v1082, v1074, |j| ((0u64.wrapping_add((v485 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b250;
																} else {
																	break 'b250;
																}
															} else {
																break 'b250;
															}
														}
														if v1033 {
															v1091 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1032, add_r(v1091, splat(v102 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															(v1017, v1018, v1019) = (v1032, v1052, v1063);
															continue 'l141;
														} else {
															(v1022, v1023) = (v1052, v1063);
															break 'b164;
														}
													} else {
														(v1022, v1023) = (v1018, v1019);
														break 'b164;
													}
												} else {
													(v1022, v1023) = (v1018, v1019);
													break 'b164;
												}
											}
											v1025 = v1005.wrapping_shr(1u32 as u32);
											if ((v1025 > 0u32)) {
												(v1005, v1006, v1007) = (v1025, v1022, v1023);
												continue 'l134;
											} else {
												(v1011, v1012) = (v1022, v1023);
												break 'b135;
											}
										}
									}
								} else {
									(v1011, v1012) = (v996, v997);
									break 'b135;
								}
							}
							v1013 = v995.wrapping_shl(1u32 as u32);
							(v995, v996, v997) = (v1013, v1011, v1012);
							continue 'l116;
						} else {
							(v1098, v1099, v1100, v1101, v1102, v1103, v1104, v1105) = (0u32, splat64(v64 as u64), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32);
							'l128: loop {
								v1107 = ((v1098 < v981));
								if v1107 {
									'b183: {
										v1109 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1098 as u32), v101); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1112 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1114 = clt_r(v1112, splat(v981 as u32));
										v1115 = bic_r(v11, v1114);
										v1116 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1118 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1116));
										v1121 = ld_u64(base_on(&v1114, 0u64.wrapping_add((v485 as u64))), ix_on(v1114, v1118), 1);
										v1123 = bsl_w(v1115, splat64((0i64 as i64) as u64), bsl_w(v1114, v1121, v1099));
										v1124 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1125 = clt_r(v1124, splat(v981 as u32));
										v1126 = v1125;
										v1127 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1128 = ceq_r(v1127, splat(0u32 as u32));
										v1129 = v1128;
										v1130 = bic_r(v1126, v1129);
										v1131 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1134 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1131, splat(1u32 as u32))));
										v1137 = ld_u64(base_on(&v1130, 0u64.wrapping_add((v485 as u64))), ix_on(v1130, v1134), 1);
										v1140 = and_r(v1125, orr_r(v1128, ne64(v1137, v1123)));
										v1141 = fla(cx.fp as u64 + 51456, 8);
										v1142 = v1140;
										v1143 = bic_r(v11, v1142);
										v1145 = bsl_r(v1143, splat(0u32 as u32), bsl_r(v1142, splat(1u32 as u32), v1100));
										if v304 {
											v1148 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											(v1153, v1154, v1155) = (v1145, 1u32, v1101);
											'l153: loop {
												v1156 = { let v = words1(v1153); let l = words1(splat(v1154 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1157 = iota(cx.lid0 % 32);
												v1159 = cge_r(v1157, splat(v1154 as u32));
												v1160 = bic_r(v11, v1159);
												v1162 = bsl_r(v1160, v1153, bsl_r(v1159, v1156, v1155));
												v1164 = cge_r(v301, splat(v1154 as u32));
												v1166 = bsl_r(v1164, add_r(v1153, v1162), v1153);
												v1167 = v1154.wrapping_shl(1u32 as u32);
												if ((v1167 < 16u32)) {
													(v1153, v1154, v1155) = (v1166, v1167, v1162);
													continue 'l153;
												} else {
													v1171 = { let v = words1(v1166); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1171; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1173 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1166, v1145), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1176 = fla(cx.fp as u64 + 55044, 8);
													v1177 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1178 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1178 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1180 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v11, 8);
													(v1183, v1184, v1185, v1186) = (v1162, v1102, v1103, v1104);
													break 'b183;
												}
											}
										} else {
											v1151 = fla(cx.fp as u64 + 55296, 4);
											(v1194, v1195, v1196) = (v1145, 1u32, v1102);
											'l154: loop {
												v1197 = { let v = words1(v1194); let l = words1(splat(v1195 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1198 = iota(cx.lid0 % 32);
												v1200 = cge_r(v1198, splat(v1195 as u32));
												v1201 = bic_r(v11, v1200);
												v1203 = bsl_r(v1201, v1194, bsl_r(v1200, v1197, v1196));
												v1205 = cge_r(v301, splat(v1195 as u32));
												v1207 = bsl_r(v1205, add_r(v1194, v1203), v1194);
												v1208 = v1195.wrapping_shl(1u32 as u32);
												if ((v1208 < 16u32)) {
													(v1194, v1195, v1196) = (v1207, v1208, v1203);
													continue 'l154;
												} else {
													'b196: {
														{ let v: R<1> = v1207; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
														v1214 = ceq_r(v301, splat(15u32 as u32));
														v1215 = any(&v1214);
														if v1215 {
															v1219 = add64(splat64(v45 as u64), mul64(cat_w(v302, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v1220 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(v302); stj_u32(v1214, v1220, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b196;
														} else {
															break 'b196;
														}
													}
													'b251: {
														if ((v303 <= 16u32)) {
															v1228 = clt_r(v301, splat(v303 as u32));
															v1229 = bic_r(v11, v1228);
															v1233 = ld_u32(base_on(&v1228, 0u64.wrapping_add((v45 as u64))), ix_on(v1228, v301), 4);
															v1235 = bsl_r(v1229, splat(0u32 as u32), bsl_r(v1228, v1233, v1103));
															(v1245, v1246, v1247) = (v1235, 1u32, v1104);
															'l219: loop {
																v1248 = { let v = words1(v1245); let l = words1(splat(v1246 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v1250 = cge_r(v1198, splat(v1246 as u32));
																v1251 = bic_r(v11, v1250);
																v1253 = bsl_r(v1251, v1245, bsl_r(v1250, v1248, v1247));
																v1255 = cge_r(v301, splat(v1246 as u32));
																v1257 = bsl_r(v1255, add_r(v1245, v1253), v1245);
																v1258 = v1246.wrapping_shl(1u32 as u32);
																if ((v1258 < 16u32)) {
																	(v1245, v1246, v1247) = (v1257, v1258, v1253);
																	continue 'l219;
																} else {
																	v1262 = fla(cx.fp as u64 + 55040, 8);
																	v1263 = sub_r(v1257, v1235);
																	v1265 = { let v = words1(v1263); let l = words1(and_r(v302, splat(15u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1266 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1265, v1266), v1145), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1270 = fla(cx.fp as u64 + 55044, 8);
																	v1271 = { let v = words1(v1257); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v1271, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1238, v1239) = (v1235, v1253);
																	break 'b251;
																}
															}
														} else {
															'b237: {
																if v132 {
																	'b254: {
																		if v132 {
																			if ((0u32 < v303)) {
																				(v1293, v1294) = (0u32, 0u32);
																				'l260: loop {
																					v1297 = v45.wrapping_add((((v1293 as u64)).wrapping_mul(4u64)));
																					v1298 = (((v1297 as u64)) as *const u32).read_unaligned();
																					(((v1297 as u64)) as *mut u32).write_unaligned(v1294);
																					v1300 = v1294.wrapping_add(v1298);
																					if v132 {
																						v1313 = v1293.wrapping_add(1u32);
																						if v132 {
																							if ((v1313 < v303)) {
																								(v1293, v1294) = (v1313, v1300);
																								continue 'l260;
																							} else {
																								v1302 = v1300;
																								break 'b254;
																							}
																						} else {
																							v1302 = v1300;
																							break 'b254;
																						}
																					} else {
																						v1302 = v1300;
																						break 'b254;
																					}
																				}
																			} else {
																				v1302 = 0u32;
																				break 'b254;
																			}
																		} else {
																			v1302 = 0u32;
																			break 'b254;
																		}
																	}
																	(((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1302);
																	break 'b237;
																} else {
																	break 'b237;
																}
															}
															v1277 = fla(cx.fp as u64 + 55040, 8);
															v1281 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v302, 4);
															v1282 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1281, v1282), v1145), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1286 = fla(cx.fp as u64 + 55044, 8);
															v1290 = (((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1290 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v1238, v1239) = (v1103, v1104);
															break 'b251;
														}
													}
													v1241 = fla(cx.fp as u64 + 55040, 8);
													v1242 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v11, 8);
													(v1183, v1184, v1185, v1186) = (v1101, v1203, v1238, v1239);
													break 'b183;
												}
											}
										}
									}
									'b205: {
										v1187 = fla(cx.fp as u64 + 56320, 8);
										v1188 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 56320), iota(0), 8), &v11, 8);
										cpy(at((cx.fp as u64 + 51456), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
										v1192 = any(&v1142);
										if v1192 {
											v1321 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v1324 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1105 as u32), v1321)));
											{ let i = words1(v1324); stj_u64(v1142, v1123, |j| ((0u64.wrapping_add((v485 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b205;
										} else {
											break 'b205;
										}
									}
									v1330 = fla(cx.fp as u64 + 51460, 8);
									v1331 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v1332 = (((cx.fp as u64 + 51460).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
									v1333 = v1105.wrapping_add(v1332);
									v1335 = v1098.wrapping_add(v102);
									(v1098, v1099, v1100, v1101, v1102, v1103, v1104, v1105) = (v1335, v1123, v1145, v1183, v1184, v1185, v1186, v1333);
									continue 'l128;
								} else {
									if v132 {
										v1337 = v485.wrapping_add(320u64);
										(((v1337 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1105)) as u64)));
										v1342 = v485.wrapping_add(328u64);
										(((v1342 as u64)) as *mut u64).write_unaligned(((v1105 as u64)));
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

/// `wave_retract_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0501c41b07867817(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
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
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i232c52364ebe9c9d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
		ie1d5f60d8188a5ec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

