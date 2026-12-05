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
pub(super) unsafe fn i55538ba3f793a5aa(cx: Cx) {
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
	let mut v451: u32;
	let mut v454: u32;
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
	let mut v473: R<2>;
	let mut v474: u32;
	let mut v475: R<2>;
	let mut v484: u32;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v391: R<1>;
	let mut v476: R<1>;
	let mut v477: R<2>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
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
	let mut v998: u32;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v504: R<1>;
	let mut v1002: u32;
	let mut v1006: u32;
	let mut v505: R<1>;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v1003: u32;
	let mut v1012: u32;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v517: R<1>;
	let mut v518: u32;
	let mut v521: R<2>;
	let mut v581: R<1>;
	let mut v582: u32;
	let mut v583: R<1>;
	let mut v1016: bool;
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
	let mut v1018: u32;
	let mut v1115: u32;
	let mut v1116: R<2>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: u32;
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
	let mut v1022: u32;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1124: bool;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v579: R<1>;
	let mut v609: R<2>;
	let mut v610: R<1>;
	let mut v1025: R<2>;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1030: u32;
	let mut v1126: R<2>;
	let mut v1129: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1135: R<1>;
	let mut v1138: R<2>;
	let mut v1140: R<2>;
	let mut v1141: R<1>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1151: R<1>;
	let mut v1154: R<2>;
	let mut v1157: R<1>;
	let mut v1158: R<2>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1162: R<1>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v717: R<1>;
	let mut v718: u32;
	let mut v721: R<2>;
	let mut v775: R<1>;
	let mut v776: u32;
	let mut v777: R<1>;
	let mut v1037: bool;
	let mut v1165: R<2>;
	let mut v1170: R<1>;
	let mut v1171: u32;
	let mut v1172: R<1>;
	let mut v1168: R<2>;
	let mut v1211: R<1>;
	let mut v1212: u32;
	let mut v1213: R<1>;
	let mut v1354: u64;
	let mut v1359: u64;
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
	let mut v1045: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1050: bool;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1179: R<1>;
	let mut v1181: R<1>;
	let mut v1183: R<1>;
	let mut v1184: u32;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1220: R<1>;
	let mut v1222: R<1>;
	let mut v1224: R<1>;
	let mut v1225: u32;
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
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1057: bool;
	let mut v1042: u32;
	let mut v1188: R<1>;
	let mut v1190: R<2>;
	let mut v1193: R<2>;
	let mut v1194: R<1>;
	let mut v1195: u32;
	let mut v1197: R<2>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1202: R<1>;
	let mut v1203: R<1>;
	let mut v1231: R<1>;
	let mut v1232: bool;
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
	let mut v1062: R<1>;
	let mut v1069: R<1>;
	let mut v1067: R<1>;
	let mut v1204: R<2>;
	let mut v1205: R<2>;
	let mut v1209: bool;
	let mut v1236: R<2>;
	let mut v1237: R<1>;
	let mut v908: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v685: u32;
	let mut v686: u32;
	let mut v1338: R<1>;
	let mut v1341: R<1>;
	let mut v943: u64;
	let mut v944: u32;
	let mut v928: R<2>;
	let mut v909: bool;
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
	let mut v1075: R<1>;
	let mut v1080: R<1>;
	let mut v1078: R<1>;
	let mut v1347: R<2>;
	let mut v1348: R<1>;
	let mut v1349: u32;
	let mut v1350: u32;
	let mut v1352: u32;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1250: R<1>;
	let mut v1252: R<1>;
	let mut v1262: R<1>;
	let mut v1263: u32;
	let mut v1264: R<1>;
	let mut v911: u32;
	let mut v912: R<2>;
	let mut v929: u32;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v933: u64;
	let mut v934: R<1>;
	let mut v938: R<2>;
	let mut v939: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v963: u32;
	let mut v964: R<2>;
	let mut v966: R<1>;
	let mut v967: R<2>;
	let mut v969: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v974: R<1>;
	let mut v980: R<2>;
	let mut v831: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v838: R<1>;
	let mut v840: R<1>;
	let mut v842: R<1>;
	let mut v843: u32;
	let mut v705: u32;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: bool;
	let mut v1265: R<1>;
	let mut v1267: R<1>;
	let mut v1268: R<1>;
	let mut v1270: R<1>;
	let mut v1272: R<1>;
	let mut v1274: R<1>;
	let mut v1275: u32;
	let mut v913: u32;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<2>;
	let mut v919: R<1>;
	let mut v920: R<2>;
	let mut v922: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v981: R<2>;
	let mut v982: R<1>;
	let mut v983: u32;
	let mut v984: u32;
	let mut v985: R<2>;
	let mut v986: R<1>;
	let mut v987: u32;
	let mut v988: u32;
	let mut v989: u32;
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
	let mut v1088: R<1>;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1093: R<1>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: bool;
	let mut v1279: R<2>;
	let mut v1280: R<1>;
	let mut v1282: R<1>;
	let mut v1283: R<1>;
	let mut v1287: R<2>;
	let mut v1288: R<1>;
	let mut v1255: R<1>;
	let mut v1256: R<1>;
	let mut v1319: u32;
	let mut v1294: R<2>;
	let mut v1298: R<1>;
	let mut v1299: R<1>;
	let mut v1303: R<2>;
	let mut v1307: u32;
	let mut v950: u32;
	let mut v825: R<2>;
	let mut v878: u32;
	let mut v879: u32;
	let mut v1258: R<2>;
	let mut v1259: R<2>;
	let mut v1310: u32;
	let mut v1311: u32;
	let mut v953: u32;
	let mut v882: u64;
	let mut v883: u32;
	let mut v885: u32;
	let mut v1108: R<1>;
	let mut v1314: u64;
	let mut v1315: u32;
	let mut v1317: u32;
	let mut v898: u32;
	let mut v1330: u32;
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
				i71b452bdef4e4cfe(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v181, v183);
				v223 = fla(cx.fp as u64 + 60928, 24);
				cpyb((cx.fp as u64 + 39936), (cx.fp as u64 + 60928), &v11, 24);
				cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 39936), &v11, 24);
				v226 = fla(cx.fp as u64 + 40704, 24);
				v227 = fla(cx.fp as u64 + 41472, 24);
				i71b452bdef4e4cfe(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v181, v199);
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
								v266 = i470dab17b91d8c8a(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v262, splat64(v181 as u64), v220, v255);
								v267 = cne_r(v266, splat(4294967295u32 as u32));
								v268 = v267;
								v269 = and_r(v262, v268);
								v270 = any(&v269);
								if v270 {
									v273 = fla(cx.fp as u64 + 44032, 4);
									v274 = i8126c1a0ae5ae5f0(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v269, splat64(v181 as u64), v120, false, v266, v273);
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
									v315 = ia662707acc627fd3(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v308, splat64(v181 as u64), v226, splat64(v199 as u64), v313, v293, v314);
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
											v339 = i4ad02367fcc198df(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v321, v181, v183, v335, v337, v338, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v252);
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
									v451 = i36243830e70f18a2(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v131, v177, v355);
									v454 = v451;
									break 'b85;
								} else {
									v454 = 4294967295u32;
									break 'b85;
								}
							}
							(((v439 as u64)) as *mut u32).write_unaligned(v454);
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
							(v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475) = (0u32, splat(v47 as u32), splat(v63 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32, splat64(v64 as u64), 0u32, splat64(v64 as u64));
							'l92: loop {
								'b103: {
									v476 = add_r(splat(v459 as u32), v101);
									v477 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
									v480 = clt_r(v476, splat(v237 as u32));
									v481 = bic_r(v11, v480);
									v482 = any(&v480);
									if v482 {
										v489 = i470dab17b91d8c8a(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v480, splat64(v181 as u64), v220, v476);
										v490 = bsl_r(v480, v489, v460);
										v493 = v490;
										break 'b103;
									} else {
										v493 = v460;
										break 'b103;
									}
								}
								'b109: {
									v494 = bsl_r(v481, splat(4294967295u32 as u32), v493);
									v496 = cne_r(v494, splat(4294967295u32 as u32));
									v497 = bic_r(v11, v496);
									v498 = any(&v496);
									if v498 {
										v500 = i8126c1a0ae5ae5f0(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v496, splat64(v181 as u64), v120, false, v494, v477);
										v501 = bsl_r(v496, v500, v461);
										v504 = v501;
										break 'b109;
									} else {
										v504 = v461;
										break 'b109;
									}
								}
								'b131: {
									v505 = bsl_r(v497, splat((0i64 as i32) as u32), v504);
									v506 = fla(cx.fp as u64 + 46336, 8);
									v507 = cne_r(v505, splat((0i64 as i32) as u32));
									v508 = v507;
									v509 = bic_r(v11, v508);
									v511 = bsl_r(v509, splat(0u32 as u32), bsl_r(v508, splat(1u32 as u32), v462));
									if v304 {
										'b123: {
											v513 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v515 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v517 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v518 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v518 < 16u32)) {
												(v523, v524) = (v511, v463);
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
												(v546, v547) = (v511, v463);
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
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
										(v564, v565, v566, v567) = (v547, v464, v465, v466);
										break 'b131;
									} else {
										v521 = fla(cx.fp as u64 + 50688, 4);
										(v581, v582, v583) = (v511, 1u32, v464);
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
														v625 = bsl_r(v619, splat(0u32 as u32), bsl_r(v618, v623, v465));
														(v635, v636, v637) = (v625, 1u32, v466);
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
														(v628, v629) = (v465, v466);
														break 'b189;
													}
												}
												v631 = fla(cx.fp as u64 + 50432, 8);
												v632 = fla(cx.fp as u64 + 51712, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
												(v564, v565, v566, v567) = (v463, v593, v628, v629);
												break 'b131;
											}
										}
									}
								}
								'b171: {
									v568 = fla(cx.fp as u64 + 51712, 8);
									v569 = fla(cx.fp as u64 + 46592, 8);
									cpyb((cx.fp as u64 + 46592), (cx.fp as u64 + 51712), &v11, 8);
									cpyb((cx.fp as u64 + 46336), (cx.fp as u64 + 46592), &v11, 8);
									v572 = fla(cx.fp as u64 + 46848, 8);
									v573 = v505;
									v576 = and_r(v507, ceq_r(v573, splat(v252 as u32)));
									v577 = bic_r(v11, v576);
									v579 = bsl_r(v577, splat(0u32 as u32), bsl_r(v576, splat(1u32 as u32), v467));
									if v304 {
										'b156: {
											v713 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v715 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v717 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v718 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v718 < 16u32)) {
												(v723, v724) = (v579, v468);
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
												(v746, v747) = (v579, v468);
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
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
										(v763, v764, v765, v766) = (v747, v469, v470, v471);
										break 'b171;
									} else {
										v721 = fla(cx.fp as u64 + 50688, 4);
										(v775, v776, v777) = (v579, 1u32, v469);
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
														v819 = bsl_r(v813, splat(0u32 as u32), bsl_r(v812, v817, v470));
														(v828, v829, v830) = (v819, 1u32, v471);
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
														(v822, v823) = (v470, v471);
														break 'b242;
													}
												}
												v825 = fla(cx.fp as u64 + 50432, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
												(v763, v764, v765, v766) = (v468, v787, v822, v823);
												break 'b171;
											}
										}
									}
								}
								'b199: {
									v767 = fla(cx.fp as u64 + 47104, 8);
									cpyb((cx.fp as u64 + 47104), (cx.fp as u64 + 51712), &v11, 8);
									cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 47104), &v11, 8);
									v772 = and_r(v507, splat(if ((v444 != 4294967295u32)) { u32::MAX } else { 0 }));
									v773 = any(&v772);
									if v773 {
										'b210: {
											if v773 {
												v943 = v120.wrapping_add(32u64);
												v944 = (((v943 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v944)) {
													(v911, v912) = (0u32, v473);
													'l222: loop {
														v913 = v444.wrapping_add(v472);
														v914 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v915 = add_r(splat(v913 as u32), v914);
														v916 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
														v917 = fla(cx.fp as u64 + 48640, 176);
														cpy(at((cx.fp as u64 + 48640), iota(0), 176), [(v181 as u64); 16], &v772, 176);
														v919 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v772, v917, v916, v494);
														v920 = fla(cx.fp as u64 + 55040, 80);
														ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v772, v917, v919);
														v922 = fla(cx.fp as u64 + 67072, 80);
														cpyb((cx.fp as u64 + 55040), (cx.fp as u64 + 67072), &v772, 80);
														v924 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v772, v920, v494, splat(v911 as u32));
														v925 = bsl_w(v772, v924, v912);
														ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v772, v177, v915, v911, v925);
														if v773 {
															v950 = v911.wrapping_add(1u32);
															if v773 {
																v953 = (((v943 as u64)) as *const u32).read_unaligned();
																if ((v950 < v953)) {
																	(v911, v912) = (v950, v925);
																	continue 'l222;
																} else {
																	v928 = v925;
																	break 'b210;
																}
															} else {
																v928 = v925;
																break 'b210;
															}
														} else {
															v928 = v925;
															break 'b210;
														}
													}
												} else {
													v928 = v473;
													break 'b210;
												}
											} else {
												v928 = v473;
												break 'b210;
											}
										}
										v929 = v444.wrapping_add(v472);
										v930 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v931 = add_r(splat(v929 as u32), v930);
										v933 = (((v177.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v934 = mul_r(splat(4u32 as u32), v931);
										v938 = add64(splat64(v177 as u64), add64(splat64(v933 as u64), cat_w(v934, R([vdupq_n_u32(0); 1]))));
										v939 = v573;
										{ let i = words1(v934); stj_u32(v772, v939, |j| ((0u64.wrapping_add((v933 as u64)).wrapping_add((v177 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ib042596540107bef(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v772, v177, v931, v939);
										v908 = v928;
										break 'b199;
									} else {
										v908 = v473;
										break 'b199;
									}
								}
								'b223: {
									v909 = any(&v576);
									if v909 {
										v959 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v960 = add_r(splat(v474 as u32), v959);
										v961 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v963 = (((v120.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v964 = fla(cx.fp as u64 + 48640, 176);
										cpy(at((cx.fp as u64 + 48640), iota(0), 176), [(v181 as u64); 16], &v576, 176);
										v966 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v576, v964, v961, v494);
										v967 = fla(cx.fp as u64 + 55040, 80);
										ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v576, v964, v966);
										v969 = fla(cx.fp as u64 + 67072, 80);
										cpyb((cx.fp as u64 + 55040), (cx.fp as u64 + 67072), &v576, 80);
										v971 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v576, v967, v494, splat(v963 as u32));
										v972 = bsl_w(v576, v971, v475);
										v974 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v960));
										{ let i = words1(v974); stj_u64(v576, v972, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v980 = v972;
										break 'b223;
									} else {
										v980 = v475;
										break 'b223;
									}
								}
								v981 = fla(cx.fp as u64 + 46340, 8);
								v982 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v983 = (((cx.fp as u64 + 46340).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v984 = v472.wrapping_add(v983);
								v985 = fla(cx.fp as u64 + 46852, 8);
								v986 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v987 = (((cx.fp as u64 + 46852).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v988 = v474.wrapping_add(v987);
								v989 = v459.wrapping_add(v102);
								if ((v989 < v237)) {
									(v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475) = (v989, v494, v505, v511, v564, v565, v566, v567, v579, v763, v764, v765, v766, v984, v908, v988, v980);
									continue 'l92;
								} else {
									v484 = v988;
									break 'b93;
								}
							}
						} else {
							v484 = 0u32;
							break 'b93;
						}
					}
					'b104: {
						if v132 {
							(((v144 as u64)) as *mut u32).write_unaligned(v484);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b111: {
						v998 = (((v144 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v998)) {
							v1002 = 1u32;
							'l110: loop {
								v1003 = v1002.wrapping_shl(1u32 as u32);
								if ((v1003 < v998)) {
									v1002 = v1003;
									continue 'l110;
								} else {
									v1006 = v1003;
									break 'b111;
								}
							}
						} else {
							v1006 = 1u32;
							break 'b111;
						}
					}
					(v1012, v1013, v1014) = (2u32, splat(v47 as u32), splat(v47 as u32));
					'l116: loop {
						v1016 = ((v1012 <= v1006));
						if v1016 {
							'b135: {
								v1018 = v1012.wrapping_shr(1u32 as u32);
								if ((v1018 > 0u32)) {
									(v1022, v1023, v1024) = (v1018, v1013, v1014);
									'l134: loop {
										v1025 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v101; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										(v1034, v1035, v1036) = (v11, v1023, v1024);
										'l141: loop {
											'b164: {
												v1037 = any(&v1034);
												if v1037 {
													v1045 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
													v1048 = clt_r(v1045, splat(v1006.checked_div(2u32).unwrap_or(0) as u32));
													v1049 = and_r(v1034, v1048);
													v1050 = any(&v1049);
													if v1050 {
														'b193: {
															v1053 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1054 = bsl_r(v1049, { let w0 = words1(v1053); let w1 = words1(splat(v1022 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1055 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1056 = bsl_r(v1049, { let w0 = words1(v1055); let w1 = words1(splat(v1022 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1057 = (v1022 == v1018);
															if v1057 {
																v1062 = bsl_r(v1049, add_r(mul_r(v1054, splat(v1012 as u32)), v1056), v1035);
																v1069 = v1062;
																break 'b193;
															} else {
																v1067 = bsl_r(v1049, add_r(mul_r(mul_r(v1054, splat(2u32 as u32)), splat(v1022 as u32)), v1056), v1035);
																v1069 = v1067;
																break 'b193;
															}
														}
														'b218: {
															if v1057 {
																v1075 = bsl_r(v1049, sub_r(sub_r(add_r(mul_r(v1054, splat(v1012 as u32)), splat(v1012 as u32)), splat(1u32 as u32)), v1056), v1036);
																v1080 = v1075;
																break 'b218;
															} else {
																v1078 = bsl_r(v1049, add_r(v1069, splat(v1022 as u32)), v1036);
																v1080 = v1078;
																break 'b218;
															}
														}
														'b250: {
															v1082 = cge_r(v1080, splat(v998 as u32));
															v1083 = and_r(v1049, v1082);
															v1084 = bic_r(v1049, v1083);
															v1085 = any(&v1084);
															if v1085 {
																v1088 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1069));
																v1090 = add64(splat64(v180 as u64), cat_w(v1088, R([vdupq_n_u32(0); 1])));
																v1091 = ld_u64((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v1084, v1088), 1);
																v1093 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1080));
																v1095 = add64(splat64(v180 as u64), cat_w(v1093, R([vdupq_n_u32(0); 1])));
																v1096 = ld_u64((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v1084, v1093), 1);
																v1098 = lt64s(v1096, v1091);
																v1099 = and_r(v1084, v1098);
																v1100 = any(&v1099);
																if v1100 {
																	{ let i = words1(v1088); stj_u64(v1099, v1096, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1093); stj_u64(v1099, v1091, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b250;
																} else {
																	break 'b250;
																}
															} else {
																break 'b250;
															}
														}
														if v1050 {
															v1108 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1049, add_r(v1108, splat(v102 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															(v1034, v1035, v1036) = (v1049, v1069, v1080);
															continue 'l141;
														} else {
															(v1039, v1040) = (v1069, v1080);
															break 'b164;
														}
													} else {
														(v1039, v1040) = (v1035, v1036);
														break 'b164;
													}
												} else {
													(v1039, v1040) = (v1035, v1036);
													break 'b164;
												}
											}
											v1042 = v1022.wrapping_shr(1u32 as u32);
											if ((v1042 > 0u32)) {
												(v1022, v1023, v1024) = (v1042, v1039, v1040);
												continue 'l134;
											} else {
												(v1028, v1029) = (v1039, v1040);
												break 'b135;
											}
										}
									}
								} else {
									(v1028, v1029) = (v1013, v1014);
									break 'b135;
								}
							}
							v1030 = v1012.wrapping_shl(1u32 as u32);
							(v1012, v1013, v1014) = (v1030, v1028, v1029);
							continue 'l116;
						} else {
							(v1115, v1116, v1117, v1118, v1119, v1120, v1121, v1122) = (0u32, splat64(v64 as u64), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32);
							'l128: loop {
								v1124 = ((v1115 < v998));
								if v1124 {
									'b183: {
										v1126 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1115 as u32), v101); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1129 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1131 = clt_r(v1129, splat(v998 as u32));
										v1132 = bic_r(v11, v1131);
										v1133 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1135 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1133));
										v1138 = ld_u64(base_on(&v1131, 0u64.wrapping_add((v180 as u64))), ix_on(v1131, v1135), 1);
										v1140 = bsl_w(v1132, splat64((0i64 as i64) as u64), bsl_w(v1131, v1138, v1116));
										v1141 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1142 = clt_r(v1141, splat(v998 as u32));
										v1143 = v1142;
										v1144 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1145 = ceq_r(v1144, splat(0u32 as u32));
										v1146 = v1145;
										v1147 = bic_r(v1143, v1146);
										v1148 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1151 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1148, splat(1u32 as u32))));
										v1154 = ld_u64(base_on(&v1147, 0u64.wrapping_add((v180 as u64))), ix_on(v1147, v1151), 1);
										v1157 = and_r(v1142, orr_r(v1145, ne64(v1154, v1140)));
										v1158 = fla(cx.fp as u64 + 51456, 8);
										v1159 = v1157;
										v1160 = bic_r(v11, v1159);
										v1162 = bsl_r(v1160, splat(0u32 as u32), bsl_r(v1159, splat(1u32 as u32), v1117));
										if v304 {
											v1165 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											(v1170, v1171, v1172) = (v1162, 1u32, v1118);
											'l153: loop {
												v1173 = { let v = words1(v1170); let l = words1(splat(v1171 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1174 = iota(cx.lid0 % 32);
												v1176 = cge_r(v1174, splat(v1171 as u32));
												v1177 = bic_r(v11, v1176);
												v1179 = bsl_r(v1177, v1170, bsl_r(v1176, v1173, v1172));
												v1181 = cge_r(v301, splat(v1171 as u32));
												v1183 = bsl_r(v1181, add_r(v1170, v1179), v1170);
												v1184 = v1171.wrapping_shl(1u32 as u32);
												if ((v1184 < 16u32)) {
													(v1170, v1171, v1172) = (v1183, v1184, v1179);
													continue 'l153;
												} else {
													v1188 = { let v = words1(v1183); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1188; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1190 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1183, v1162), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1193 = fla(cx.fp as u64 + 55044, 8);
													v1194 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1195 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1195 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1197 = fla(cx.fp as u64 + 56320, 8);
													cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 55040), &v11, 8);
													(v1200, v1201, v1202, v1203) = (v1179, v1119, v1120, v1121);
													break 'b183;
												}
											}
										} else {
											v1168 = fla(cx.fp as u64 + 55296, 4);
											(v1211, v1212, v1213) = (v1162, 1u32, v1119);
											'l154: loop {
												v1214 = { let v = words1(v1211); let l = words1(splat(v1212 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1215 = iota(cx.lid0 % 32);
												v1217 = cge_r(v1215, splat(v1212 as u32));
												v1218 = bic_r(v11, v1217);
												v1220 = bsl_r(v1218, v1211, bsl_r(v1217, v1214, v1213));
												v1222 = cge_r(v301, splat(v1212 as u32));
												v1224 = bsl_r(v1222, add_r(v1211, v1220), v1211);
												v1225 = v1212.wrapping_shl(1u32 as u32);
												if ((v1225 < 16u32)) {
													(v1211, v1212, v1213) = (v1224, v1225, v1220);
													continue 'l154;
												} else {
													'b196: {
														{ let v: R<1> = v1224; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
														v1231 = ceq_r(v301, splat(15u32 as u32));
														v1232 = any(&v1231);
														if v1232 {
															v1236 = add64(splat64(v45 as u64), mul64(cat_w(v302, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v1237 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(v302); stj_u32(v1231, v1237, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b196;
														} else {
															break 'b196;
														}
													}
													'b251: {
														if ((v303 <= 16u32)) {
															v1245 = clt_r(v301, splat(v303 as u32));
															v1246 = bic_r(v11, v1245);
															v1250 = ld_u32(base_on(&v1245, 0u64.wrapping_add((v45 as u64))), ix_on(v1245, v301), 4);
															v1252 = bsl_r(v1246, splat(0u32 as u32), bsl_r(v1245, v1250, v1120));
															(v1262, v1263, v1264) = (v1252, 1u32, v1121);
															'l219: loop {
																v1265 = { let v = words1(v1262); let l = words1(splat(v1263 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v1267 = cge_r(v1215, splat(v1263 as u32));
																v1268 = bic_r(v11, v1267);
																v1270 = bsl_r(v1268, v1262, bsl_r(v1267, v1265, v1264));
																v1272 = cge_r(v301, splat(v1263 as u32));
																v1274 = bsl_r(v1272, add_r(v1262, v1270), v1262);
																v1275 = v1263.wrapping_shl(1u32 as u32);
																if ((v1275 < 16u32)) {
																	(v1262, v1263, v1264) = (v1274, v1275, v1270);
																	continue 'l219;
																} else {
																	v1279 = fla(cx.fp as u64 + 55040, 8);
																	v1280 = sub_r(v1274, v1252);
																	v1282 = { let v = words1(v1280); let l = words1(and_r(v302, splat(15u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1283 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1282, v1283), v1162), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1287 = fla(cx.fp as u64 + 55044, 8);
																	v1288 = { let v = words1(v1274); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v1288, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1255, v1256) = (v1252, v1270);
																	break 'b251;
																}
															}
														} else {
															'b237: {
																if v132 {
																	'b254: {
																		if v132 {
																			if ((0u32 < v303)) {
																				(v1310, v1311) = (0u32, 0u32);
																				'l260: loop {
																					v1314 = v45.wrapping_add((((v1310 as u64)).wrapping_mul(4u64)));
																					v1315 = (((v1314 as u64)) as *const u32).read_unaligned();
																					(((v1314 as u64)) as *mut u32).write_unaligned(v1311);
																					v1317 = v1311.wrapping_add(v1315);
																					if v132 {
																						v1330 = v1310.wrapping_add(1u32);
																						if v132 {
																							if ((v1330 < v303)) {
																								(v1310, v1311) = (v1330, v1317);
																								continue 'l260;
																							} else {
																								v1319 = v1317;
																								break 'b254;
																							}
																						} else {
																							v1319 = v1317;
																							break 'b254;
																						}
																					} else {
																						v1319 = v1317;
																						break 'b254;
																					}
																				}
																			} else {
																				v1319 = 0u32;
																				break 'b254;
																			}
																		} else {
																			v1319 = 0u32;
																			break 'b254;
																		}
																	}
																	(((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1319);
																	break 'b237;
																} else {
																	break 'b237;
																}
															}
															v1294 = fla(cx.fp as u64 + 55040, 8);
															v1298 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v302, 4);
															v1299 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1298, v1299), v1162), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1303 = fla(cx.fp as u64 + 55044, 8);
															v1307 = (((v45.wrapping_add((((v303 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1307 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v1255, v1256) = (v1120, v1121);
															break 'b251;
														}
													}
													v1258 = fla(cx.fp as u64 + 55040, 8);
													v1259 = fla(cx.fp as u64 + 56320, 8);
													cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 55040), &v11, 8);
													(v1200, v1201, v1202, v1203) = (v1118, v1220, v1255, v1256);
													break 'b183;
												}
											}
										}
									}
									'b205: {
										v1204 = fla(cx.fp as u64 + 56320, 8);
										v1205 = fla(cx.fp as u64 + 51712, 8);
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 56320), &v11, 8);
										cpyb((cx.fp as u64 + 51456), (cx.fp as u64 + 51712), &v11, 8);
										v1209 = any(&v1159);
										if v1209 {
											v1338 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v1341 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1122 as u32), v1338)));
											{ let i = words1(v1341); stj_u64(v1159, v1140, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b205;
										} else {
											break 'b205;
										}
									}
									v1347 = fla(cx.fp as u64 + 51460, 8);
									v1348 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v1349 = (((cx.fp as u64 + 51460).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
									v1350 = v1122.wrapping_add(v1349);
									v1352 = v1115.wrapping_add(v102);
									(v1115, v1116, v1117, v1118, v1119, v1120, v1121, v1122) = (v1352, v1140, v1162, v1200, v1201, v1202, v1203, v1350);
									continue 'l128;
								} else {
									if v132 {
										v1354 = v180.wrapping_add(320u64);
										(((v1354 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1122)) as u64)));
										v1359 = v180.wrapping_add(328u64);
										(((v1359 as u64)) as *mut u64).write_unaligned(((v1122 as u64)));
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

/// `intern_hash_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i556282aba74a57d3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i91d7ada4b81e5101(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i557aa24783917781(cx: Cx) {
	let mut v7: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v51: i64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v88: u32;
	let mut v89: R<1>;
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
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v142: R<1>;
	let mut v139: u32;
	let mut v140: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v143: bool;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: u64;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<1>;
	let mut v183: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v185: R<1>;
	let mut v197: u32;
	let mut v199: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v189: bool;
	let mut v210: R<1>;
	let mut v213: u32;
	let mut v220: u32;
	let mut v215: u32;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v229: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v266: u32;
	let mut v234: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v272: u32;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v280: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v236: R<1>;
	let mut v237: u32;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v256: R<1>;
	let mut v289: u32;
	let mut v291: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v302: R<1>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v310: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v308: R<2>;
	let mut v352: R<1>;
	let mut v353: u32;
	let mut v354: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: u32;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v328: R<1>;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v337: R<2>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v479: u32;
	let mut v481: R<1>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: u32;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: u64;
	let mut v490: i64;
	let mut v492: R<1>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<1>;
	let mut v498: u32;
	let mut v499: u32;
	let mut v500: u32;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v403: R<1>;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v420: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v460: u32;
	let mut v435: R<2>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v444: R<2>;
	let mut v448: u32;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v451: u32;
	let mut v452: u32;
	let mut v455: u64;
	let mut v456: u32;
	let mut v458: u32;
	let mut v471: u32;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = (cx.tg as u64 + 272);
		v43 = 0u32;
		v51 = 0i64;
		v54 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v8, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v94 = (cx.fp as u64 + 216576);
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v13, v11, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v13, v11, v97);
			v105 = v9.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v10.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v12.wrapping_add(v114);
			v116 = v13.wrapping_add(v114);
			v117 = v88.wrapping_sub(v101);
			v119 = ceq_r(v89, splat(0u32 as u32));
			v120 = any(&v119);
			if v120 {
				'b17: {
					v122 = v41.wrapping_add(0u64);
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
						v153 = (words1(and_r(v151, splat(1)))[first(&v119)] as i32);
						v155 = bsl_r(v119, splat(if ((v153 != 0)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v142 = v155;
						break 'b17;
					}
				}
				'b26: {
					v143 = (words1(v142)[first(&v119)] != 0);
					if v143 {
						v159 = 1u32;
						break 'b26;
					} else {
						v159 = 0u32;
						break 'b26;
					}
				}
				(((v122 as u64)) as *mut u32).write_unaligned(v159);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v134 = (v133 != 0u32);
		if v134 {
			return;
		} else {
			v163 = (cx.fp as u64 + 29184);
			{ let f = [(v108 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v163 as u64) as *mut u8, 16); }
			v166 = (((v105.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v167 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v91, v166);
			v169 = (((v105.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v91, v169);
			v171 = (((v163 as u64)) as *const u64).read_unaligned();
			v172 = (v171 as u32);
			v173 = fla(cx.fp as u64 + 30208, 5200);
			v174 = i92863b0bcef98d50(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, splat64(v91 as u64), v172, v173);
			v176 = (((v167.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v177 = (v176 as u32);
			(v179, v180, v181, v182) = (v7, v89, splat64(v51 as u64), splat(0u32 as u32));
			'l25: loop {
				'b31: {
					v183 = any(&v179);
					if v183 {
						v192 = clt_r(v180, splat(v177 as u32));
						v193 = and_r(v179, v192);
						v194 = any(&v193);
						if v194 {
							v197 = (words1(v174)[first(&v193)] as u32);
							v199 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v180));
							v202 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v193, v199), 1);
							v203 = bsl_w(v193, v202, v181);
							v204 = i9c7041f7c436887a(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v193, v173, v197, v203, 0u64, splat(0u32 as u32), (0i64 as i32));
							v206 = bsl_r(v193, add_r(v182, v204), v182);
							if v194 {
								v210 = bsl_r(v193, add_r(v180, splat(v90 as u32)), v180);
								(v179, v180, v181, v182) = (v193, v210, v203, v206);
								continue 'l25;
							} else {
								v185 = v206;
								break 'b31;
							}
						} else {
							v185 = v182;
							break 'b31;
						}
					} else {
						v185 = v182;
						break 'b31;
					}
				}
				'b36: {
					v186 = and_r(v89, splat(15));
					v187 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-4))));
					v188 = v90.checked_div(16u32).unwrap_or(0);
					v189 = (v188 <= 1u32);
					if v189 {
						v213 = { let v = words1(v185); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v220 = v213;
						break 'b36;
					} else {
						'b41: {
							v215 = { let v = words1(v185); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v217 = ceq_r(v186, splat(0u32 as u32));
							v218 = any(&v217);
							if v218 {
								{ let i = words1(v187); stj_u32(v217, splat(v215 as u32), |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						v229 = fla(cx.fp as u64 + 201728, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
						(v232, v233) = (v7, v186);
						'l43: loop {
							'b52: {
								v234 = any(&v232);
								if v234 {
									v241 = clt_r(v233, splat(v188 as u32));
									v242 = and_r(v232, v241);
									v243 = any(&v242);
									if v243 {
										v249 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v242, v233), 4);
										v250 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stj_u32(v242, add_r(v250, v249), |j| (((cx.fp as u64 + 201728)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										if v243 {
											v256 = bsl_r(v242, add_r(v233, splat(16u32 as u32)), v233);
											(v232, v233) = (v242, v256);
											continue 'l43;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								} else {
									break 'b52;
								}
							}
							v236 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
							v237 = { let v = words1(v236); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v220 = v237;
							break 'b36;
						}
					}
				}
				'b42: {
					if v120 {
						v259 = v42.wrapping_add(0u64);
						v260 = i36243830e70f18a2(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v119, v170, v220);
						(((v259 as u64)) as *mut u32).write_unaligned(v260);
						break 'b42;
					} else {
						break 'b42;
					}
				}
				v266 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v266 == 4294967295u32)) {
					return;
				} else {
					if ((0u32 < v177)) {
						(v272, v273, v274, v275, v276, v277, v278, v279, v280) = (0u32, splat64(v51 as u64), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat64(v51 as u64), 0u32);
						'l53: loop {
							'b58: {
								v281 = add_r(splat(v272 as u32), v89);
								v283 = clt_r(v281, splat(v177 as u32));
								v284 = bic_r(v7, v283);
								v285 = any(&v283);
								if v285 {
									v289 = (words1(v174)[first(&v283)] as u32);
									v291 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v281));
									v294 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v283, v291), 1);
									v295 = bsl_w(v283, v294, v273);
									v296 = i9c7041f7c436887a(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v283, v173, v289, v295, 0u64, splat(0u32 as u32), (0i64 as i32));
									v297 = bsl_r(v283, v296, v274);
									(v300, v301) = (v297, v295);
									break 'b58;
								} else {
									(v300, v301) = (v274, v273);
									break 'b58;
								}
							}
							'b67: {
								v302 = bsl_r(v284, splat(0u32 as u32), v300);
								v303 = fla(cx.fp as u64 + 198656, 8);
								if v189 {
									v305 = fla(cx.fp as u64 + 201728, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
									(v310, v311, v312) = (v302, 1u32, v275);
									'l61: loop {
										v313 = { let v = words1(v310); let l = words1(splat(v311 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v314 = iota(cx.lid0 % 32);
										v316 = cge_r(v314, splat(v311 as u32));
										v317 = bic_r(v7, v316);
										v319 = bsl_r(v317, v310, bsl_r(v316, v313, v312));
										v321 = cge_r(v186, splat(v311 as u32));
										v323 = bsl_r(v321, add_r(v310, v319), v310);
										v324 = v311.wrapping_shl(1u32 as u32);
										if ((v324 < 16u32)) {
											(v310, v311, v312) = (v323, v324, v319);
											continue 'l61;
										} else {
											v328 = { let v = words1(v323); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v328; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
											v330 = fla(cx.fp as u64 + 201472, 8);
											{ let i = words1(iota(0)); stjf_u32(sub_r(v323, v302), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v333 = fla(cx.fp as u64 + 201476, 8);
											v334 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
											v335 = (((cx.fp as u64 + 201728).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stjf_u32(splat(v335 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v337 = fla(cx.fp as u64 + 202752, 8);
											cpyb((cx.fp as u64 + 202752), (cx.fp as u64 + 201472), &v7, 8);
											(v340, v341, v342, v343) = (v319, v276, v277, v278);
											break 'b67;
										}
									}
								} else {
									v308 = fla(cx.fp as u64 + 201728, 4);
									(v352, v353, v354) = (v302, 1u32, v276);
									'l62: loop {
										v355 = { let v = words1(v352); let l = words1(splat(v353 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v356 = iota(cx.lid0 % 32);
										v358 = cge_r(v356, splat(v353 as u32));
										v359 = bic_r(v7, v358);
										v361 = bsl_r(v359, v352, bsl_r(v358, v355, v354));
										v363 = cge_r(v186, splat(v353 as u32));
										v365 = bsl_r(v363, add_r(v352, v361), v352);
										v366 = v353.wrapping_shl(1u32 as u32);
										if ((v366 < 16u32)) {
											(v352, v353, v354) = (v365, v366, v361);
											continue 'l62;
										} else {
											'b72: {
												{ let v: R<1> = v365; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
												v372 = ceq_r(v186, splat(15u32 as u32));
												v373 = any(&v372);
												if v373 {
													v377 = add64(splat64(v41 as u64), mul64(cat_w(v187, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v378 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
													{ let i = words1(v187); stj_u32(v372, v378, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b72;
												} else {
													break 'b72;
												}
											}
											'b86: {
												if ((v188 <= 16u32)) {
													v386 = clt_r(v186, splat(v188 as u32));
													v387 = bic_r(v7, v386);
													v391 = ld_u32(base_on(&v386, 0u64.wrapping_add((v41 as u64))), ix_on(v386, v186), 4);
													v393 = bsl_r(v387, splat(0u32 as u32), bsl_r(v386, v391, v277));
													(v403, v404, v405) = (v393, 1u32, v278);
													'l78: loop {
														v406 = { let v = words1(v403); let l = words1(splat(v404 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v408 = cge_r(v356, splat(v404 as u32));
														v409 = bic_r(v7, v408);
														v411 = bsl_r(v409, v403, bsl_r(v408, v406, v405));
														v413 = cge_r(v186, splat(v404 as u32));
														v415 = bsl_r(v413, add_r(v403, v411), v403);
														v416 = v404.wrapping_shl(1u32 as u32);
														if ((v416 < 16u32)) {
															(v403, v404, v405) = (v415, v416, v411);
															continue 'l78;
														} else {
															v420 = fla(cx.fp as u64 + 201472, 8);
															v421 = sub_r(v415, v393);
															v423 = { let v = words1(v421); let l = words1(and_r(v187, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v424 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v423, v424), v302), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v428 = fla(cx.fp as u64 + 201476, 8);
															v429 = { let v = words1(v415); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stjf_u32(v429, |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v396, v397) = (v393, v411);
															break 'b86;
														}
													}
												} else {
													'b85: {
														if v120 {
															'b89: {
																if v120 {
																	if ((0u32 < v188)) {
																		(v451, v452) = (0u32, 0u32);
																		'l90: loop {
																			v455 = v41.wrapping_add((((v451 as u64)).wrapping_mul(4u64)));
																			v456 = (((v455 as u64)) as *const u32).read_unaligned();
																			(((v455 as u64)) as *mut u32).write_unaligned(v452);
																			v458 = v452.wrapping_add(v456);
																			if v120 {
																				v471 = v451.wrapping_add(1u32);
																				if v120 {
																					if ((v471 < v188)) {
																						(v451, v452) = (v471, v458);
																						continue 'l90;
																					} else {
																						v460 = v458;
																						break 'b89;
																					}
																				} else {
																					v460 = v458;
																					break 'b89;
																				}
																			} else {
																				v460 = v458;
																				break 'b89;
																			}
																		}
																	} else {
																		v460 = 0u32;
																		break 'b89;
																	}
																} else {
																	v460 = 0u32;
																	break 'b89;
																}
															}
															(((v41.wrapping_add((((v188 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v460);
															break 'b85;
														} else {
															break 'b85;
														}
													}
													v435 = fla(cx.fp as u64 + 201472, 8);
													v439 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v187, 4);
													v440 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v439, v440), v302), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v444 = fla(cx.fp as u64 + 201476, 8);
													v448 = (((v41.wrapping_add((((v188 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v448 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v396, v397) = (v277, v278);
													break 'b86;
												}
											}
											v399 = fla(cx.fp as u64 + 201472, 8);
											v400 = fla(cx.fp as u64 + 202752, 8);
											cpyb((cx.fp as u64 + 202752), (cx.fp as u64 + 201472), &v7, 8);
											(v340, v341, v342, v343) = (v275, v361, v396, v397);
											break 'b67;
										}
									}
								}
							}
							'b73: {
								v344 = fla(cx.fp as u64 + 202752, 8);
								v345 = fla(cx.fp as u64 + 198912, 8);
								cpyb((cx.fp as u64 + 198912), (cx.fp as u64 + 202752), &v7, 8);
								cpyb((cx.fp as u64 + 198656), (cx.fp as u64 + 198912), &v7, 8);
								v349 = cne_r(v302, splat(0u32 as u32));
								v350 = any(&v349);
								if v350 {
									v479 = (words1(v174)[first(&v349)] as u32);
									v481 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v281));
									v484 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v349, v481), 1);
									v485 = bsl_w(v349, v484, v279);
									v486 = v266.wrapping_add(v280);
									v487 = ld_u32(((cx.fp as u64 + 198656)) as *const u8, iota(0), 8);
									v488 = add_r(splat(v486 as u32), v487);
									v489 = (cx.fp as u64 + 29192);
									v490 = (((v489 as u64)) as *const i64).read_unaligned();
									v492 = i9c7041f7c436887a(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v349, v173, v479, v485, v170, v488, ((v490 as i32)));
									v495 = v485;
									break 'b73;
								} else {
									v495 = v279;
									break 'b73;
								}
							}
							v496 = fla(cx.fp as u64 + 198660, 8);
							v497 = ld_u32(((cx.fp as u64 + 198660)) as *const u8, iota(0), 8);
							v498 = (((cx.fp as u64 + 198660).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
							v499 = v280.wrapping_add(v498);
							v500 = v272.wrapping_add(v90);
							if ((v500 < v177)) {
								(v272, v273, v274, v275, v276, v277, v278, v279, v280) = (v500, v301, v302, v340, v341, v342, v343, v495, v499);
								continue 'l53;
							} else {
								return;
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i557ed13c48582ede(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = iab723989ebc2d32e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i2789d23dda9da5e4(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

