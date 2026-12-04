//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40c988a370f75a24(cx: Cx) {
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
	ic15f794d24b6b3d3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40d95a6a225da926(cx: Cx) {
	let mut v10: R<1>;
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
	let mut v44: u32;
	let mut v53: i64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: u64;
	let mut v129: u32;
	let mut v130: bool;
	let mut v144: R<1>;
	let mut v141: u32;
	let mut v142: bool;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: bool;
	let mut v145: bool;
	let mut v153: R<1>;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v165: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: R<1>;
	let mut v176: u32;
	let mut v161: u32;
	let mut v155: i32;
	let mut v157: R<1>;
	let mut v179: u32;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v685: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v689: u32;
	let mut v693: u32;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: u32;
	let mut v236: bool;
	let mut v690: u32;
	let mut v699: u32;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v243: u32;
	let mut v246: R<2>;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v305: R<1>;
	let mut v703: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v306: R<2>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: u32;
	let mut v705: u32;
	let mut v802: u32;
	let mut v803: R<2>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: u32;
	let mut v250: R<1>;
	let mut v251: u32;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v280: u32;
	let mut v282: R<2>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v709: u32;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v811: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v712: R<2>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v717: u32;
	let mut v813: R<2>;
	let mut v816: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v822: R<1>;
	let mut v825: R<2>;
	let mut v827: R<2>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v838: R<1>;
	let mut v841: R<2>;
	let mut v844: R<1>;
	let mut v845: R<2>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: u32;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v439: R<1>;
	let mut v440: u32;
	let mut v443: R<2>;
	let mut v493: R<1>;
	let mut v494: u32;
	let mut v495: R<1>;
	let mut v724: bool;
	let mut v856: R<2>;
	let mut v861: R<1>;
	let mut v862: u32;
	let mut v863: R<1>;
	let mut v859: R<2>;
	let mut v902: R<1>;
	let mut v903: u32;
	let mut v904: R<1>;
	let mut v1045: u64;
	let mut v1050: u64;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v496: R<2>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: u32;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v357: R<1>;
	let mut v358: u32;
	let mut v359: R<1>;
	let mut v732: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: bool;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v870: R<1>;
	let mut v872: R<1>;
	let mut v874: R<1>;
	let mut v875: u32;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v911: R<1>;
	let mut v913: R<1>;
	let mut v915: R<1>;
	let mut v916: u32;
	let mut v447: R<1>;
	let mut v448: u32;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v470: R<1>;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v477: u32;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: u32;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v729: u32;
	let mut v879: R<1>;
	let mut v881: R<2>;
	let mut v884: R<2>;
	let mut v885: R<1>;
	let mut v886: u32;
	let mut v888: R<2>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v489: R<2>;
	let mut v624: u32;
	let mut v625: R<1>;
	let mut v521: R<2>;
	let mut v522: R<1>;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v384: R<2>;
	let mut v385: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v416: u32;
	let mut v391: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v400: R<2>;
	let mut v404: u32;
	let mut v749: R<1>;
	let mut v756: R<1>;
	let mut v754: R<1>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v900: bool;
	let mut v927: R<2>;
	let mut v928: R<1>;
	let mut v1060: u32;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v407: u32;
	let mut v408: u32;
	let mut v1029: R<1>;
	let mut v1032: R<1>;
	let mut v1064: u32;
	let mut v1068: u32;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v638: u64;
	let mut v640: R<1>;
	let mut v641: R<2>;
	let mut v643: R<1>;
	let mut v649: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v546: R<1>;
	let mut v547: u32;
	let mut v548: R<1>;
	let mut v411: u64;
	let mut v412: u32;
	let mut v414: u32;
	let mut v762: R<1>;
	let mut v767: R<1>;
	let mut v765: R<1>;
	let mut v1038: R<2>;
	let mut v1039: R<1>;
	let mut v1040: u32;
	let mut v1041: u32;
	let mut v1043: u32;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v941: R<1>;
	let mut v943: R<1>;
	let mut v953: R<1>;
	let mut v954: u32;
	let mut v955: R<1>;
	let mut v1065: u32;
	let mut v1074: u32;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v650: u32;
	let mut v549: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v561: u32;
	let mut v427: u32;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v956: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v961: R<1>;
	let mut v963: R<1>;
	let mut v965: R<1>;
	let mut v966: u32;
	let mut v1078: bool;
	let mut v654: bool;
	let mut v565: R<2>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v605: u32;
	let mut v580: R<2>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v589: R<2>;
	let mut v593: u32;
	let mut v775: R<1>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v780: R<1>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v970: R<2>;
	let mut v971: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v978: R<2>;
	let mut v979: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v1010: u32;
	let mut v985: R<2>;
	let mut v989: R<1>;
	let mut v990: R<1>;
	let mut v994: R<2>;
	let mut v998: u32;
	let mut v1080: u32;
	let mut v1177: u32;
	let mut v1178: R<2>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1183: R<1>;
	let mut v1184: u32;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: u64;
	let mut v659: u32;
	let mut v660: R<2>;
	let mut v662: R<1>;
	let mut v543: R<2>;
	let mut v596: u32;
	let mut v597: u32;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v1001: u32;
	let mut v1002: u32;
	let mut v1084: u32;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1186: bool;
	let mut v668: R<2>;
	let mut v669: R<1>;
	let mut v670: u32;
	let mut v671: u32;
	let mut v672: R<2>;
	let mut v673: R<1>;
	let mut v674: u32;
	let mut v675: u32;
	let mut v676: u32;
	let mut v600: u64;
	let mut v601: u32;
	let mut v603: u32;
	let mut v795: R<1>;
	let mut v1005: u64;
	let mut v1006: u32;
	let mut v1008: u32;
	let mut v1087: R<2>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1092: u32;
	let mut v1188: R<2>;
	let mut v1191: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1197: R<1>;
	let mut v1200: R<2>;
	let mut v1202: R<2>;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1208: R<1>;
	let mut v1209: R<1>;
	let mut v1210: R<1>;
	let mut v1213: R<1>;
	let mut v1216: R<2>;
	let mut v1219: R<1>;
	let mut v1220: R<2>;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1227: u32;
	let mut v616: u32;
	let mut v1021: u32;
	let mut v1099: bool;
	let mut v1231: R<2>;
	let mut v1236: R<1>;
	let mut v1237: u32;
	let mut v1238: R<1>;
	let mut v1234: R<2>;
	let mut v1277: R<1>;
	let mut v1278: u32;
	let mut v1279: R<1>;
	let mut v1420: u64;
	let mut v1425: u64;
	let mut v1107: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1112: bool;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1239: R<1>;
	let mut v1240: R<1>;
	let mut v1242: R<1>;
	let mut v1243: R<1>;
	let mut v1245: R<1>;
	let mut v1247: R<1>;
	let mut v1249: R<1>;
	let mut v1250: u32;
	let mut v1280: R<1>;
	let mut v1281: R<1>;
	let mut v1283: R<1>;
	let mut v1284: R<1>;
	let mut v1286: R<1>;
	let mut v1288: R<1>;
	let mut v1290: R<1>;
	let mut v1291: u32;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1119: bool;
	let mut v1104: u32;
	let mut v1254: R<1>;
	let mut v1256: R<2>;
	let mut v1259: R<2>;
	let mut v1260: R<1>;
	let mut v1261: u32;
	let mut v1263: R<2>;
	let mut v1266: R<1>;
	let mut v1267: R<1>;
	let mut v1268: R<1>;
	let mut v1269: R<1>;
	let mut v1297: R<1>;
	let mut v1298: bool;
	let mut v1124: R<1>;
	let mut v1131: R<1>;
	let mut v1129: R<1>;
	let mut v1270: R<2>;
	let mut v1271: R<2>;
	let mut v1275: bool;
	let mut v1302: R<2>;
	let mut v1303: R<1>;
	let mut v1404: R<1>;
	let mut v1407: R<1>;
	let mut v1137: R<1>;
	let mut v1142: R<1>;
	let mut v1140: R<1>;
	let mut v1413: R<2>;
	let mut v1414: R<1>;
	let mut v1415: u32;
	let mut v1416: u32;
	let mut v1418: u32;
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v1316: R<1>;
	let mut v1318: R<1>;
	let mut v1328: R<1>;
	let mut v1329: u32;
	let mut v1330: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: bool;
	let mut v1331: R<1>;
	let mut v1333: R<1>;
	let mut v1334: R<1>;
	let mut v1336: R<1>;
	let mut v1338: R<1>;
	let mut v1340: R<1>;
	let mut v1341: u32;
	let mut v1150: R<1>;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1155: R<1>;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: bool;
	let mut v1345: R<2>;
	let mut v1346: R<1>;
	let mut v1348: R<1>;
	let mut v1349: R<1>;
	let mut v1353: R<2>;
	let mut v1354: R<1>;
	let mut v1321: R<1>;
	let mut v1322: R<1>;
	let mut v1385: u32;
	let mut v1360: R<2>;
	let mut v1364: R<1>;
	let mut v1365: R<1>;
	let mut v1369: R<2>;
	let mut v1373: u32;
	let mut v1324: R<2>;
	let mut v1325: R<2>;
	let mut v1376: u32;
	let mut v1377: u32;
	let mut v1170: R<1>;
	let mut v1380: u64;
	let mut v1381: u32;
	let mut v1383: u32;
	let mut v1396: u32;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v44 = 0u32;
		v53 = 0i64;
		v56 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v62 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v66 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v62 >= v66)) {
				return;
			} else {
				v71 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v76 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v71 >= v76)) {
					return;
				} else {
					v80 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v85 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v80 >= v85)) {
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
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v93 = (cx.fp as u64 + 16896);
	v94 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v96 = (cx.fp as u64 + 53248);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v16, v14, v90);
	if ((v99 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v103 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v16, v14, v99);
			v107 = v12.wrapping_add((((v99.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v110 = v13.wrapping_add(((v99.wrapping_mul(v58) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = v15.wrapping_add(v116);
			v118 = v16.wrapping_add(v116);
			v119 = v90.wrapping_sub(v103);
			v121 = ceq_r(v91, splat(0u32 as u32));
			v122 = any(&v121);
			if v122 {
				'b17: {
					v124 = v43.wrapping_add(0u64);
					v129 = (((v117.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v130 = (v119 >= v129);
					if v130 {
						v144 = splat(if v130 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v141 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v142 = (v141 != 0u32);
							if v142 {
								v153 = splat(if v142 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v149 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v151 = bsl_r(v121, splat(if ((v149 != 0u32)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
								v153 = v151;
								break 'b24;
							}
						}
						v155 = (words1(and_r(v153, splat(1)))[first(&v121)] as i32);
						v157 = bsl_r(v121, splat(if ((v155 != 0)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
						v144 = v157;
						break 'b17;
					}
				}
				'b27: {
					v145 = (words1(v144)[first(&v121)] != 0);
					if v145 {
						v161 = 1u32;
						break 'b27;
					} else {
						v161 = 0u32;
						break 'b27;
					}
				}
				(((v124 as u64)) as *mut u32).write_unaligned(v161);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v134 = v43.wrapping_add(0u64);
		v135 = (((v134 as u64)) as *const u32).read_unaligned();
		v136 = (v135 != 0u32);
		if v136 {
			return;
		} else {
			'b29: {
				v165 = (cx.fp as u64 + 29184);
				{ let f = [(v110 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v165 as u64) as *mut u8, 40); }
				v168 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v93, v168);
				v171 = (((v107.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v172 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v93, v171);
				v173 = (((v165 as u64)) as *const u64).read_unaligned();
				v174 = (v173 as u32);
				v175 = i1e2404172a9550a6(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v93, v174);
				v176 = (words1(v175)[first(&v10)] as u32);
				if ((0u32 < v176)) {
					(v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189, v190) = (0u32, splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), 0u32, 0u32);
					'l28: loop {
						'b34: {
							v191 = add_r(splat(v179 as u32), v91);
							v192 = fla(cx.fp as u64 + 32512, 12);
							zro(at((cx.fp as u64 + 32512), iota(0), 12), &v10, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32512)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v195 = fla(cx.fp as u64 + 32516, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32516)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v197 = fla(cx.fp as u64 + 32520, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32520)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v199 = clt_r(v191, v175);
							v200 = v199;
							v201 = any(&v200);
							if v201 {
								v209 = ifa4d937064114542(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v200, v93, v174, v191);
								v210 = bsl_r(v200, v209, v199);
								v213 = v210;
								break 'b34;
							} else {
								v213 = v199;
								break 'b34;
							}
						}
						'b40: {
							v214 = v213;
							v215 = any(&v214);
							if v215 {
								v217 = i573496443e725e83(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v214, splat64(v93 as u64), splat64(v165 as u64), v191, v192);
								v218 = bsl_r(v214, v217, splat(0u32 as u32));
								v221 = v218;
								break 'b40;
							} else {
								v221 = splat(0u32 as u32);
								break 'b40;
							}
						}
						'b62: {
							v222 = and_r(v221, splat(1u32 as u32));
							v225 = add_r(v222, and_r(R(core::array::from_fn(|r| vshlq_u32(v221.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v228 = add_r(v225, and_r(R(core::array::from_fn(|r| vshlq_u32(v221.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v231 = and_r(v213, cne_r(and_r(v221, splat(3u32 as u32)), splat(3u32 as u32)));
							v232 = fla(cx.fp as u64 + 34048, 8);
							v233 = and_r(v91, splat(7));
							v234 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-3))));
							v235 = v92.checked_div(8u32).unwrap_or(0);
							v236 = (v235 <= 1u32);
							if v236 {
								'b54: {
									v238 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
									v240 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
									v242 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
									v243 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
									if ((v243 < 8u32)) {
										(v248, v249) = (v228, v180);
										'l53: loop {
											v250 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v251 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											v252 = { let v = words1(v248); let l = words1(splat(v251 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v253 = iota(cx.lid0 % 32);
											v255 = cge_r(v253, splat(v251 as u32));
											v256 = bic_r(v10, v255);
											v258 = bsl_r(v256, v248, bsl_r(v255, v252, v249));
											v259 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v261 = cge_r(v233, v259);
											v263 = bsl_r(v261, add_r(v248, v258), v248);
											v264 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v264.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
											v267 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v268 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v268 < 8u32)) {
												(v248, v249) = (v263, v258);
												continue 'l53;
											} else {
												(v271, v272) = (v263, v258);
												break 'b54;
											}
										}
									} else {
										(v271, v272) = (v228, v180);
										break 'b54;
									}
								}
								v273 = { let v = words1(v271); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v273; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
								v275 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v271, v228), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v278 = fla(cx.fp as u64 + 38148, 8);
								v279 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v280 = (((cx.fp as u64 + 38400).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v280 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v282 = fla(cx.fp as u64 + 39424, 8);
								cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v10, 8);
								(v289, v290, v291, v292) = (v272, v181, v182, v183);
								break 'b62;
							} else {
								v246 = fla(cx.fp as u64 + 38400, 4);
								(v303, v304, v305) = (v228, 1u32, v181);
								'l50: loop {
									v306 = fla(cx.fp as u64 + 43008, 4);
									v307 = { let v = words1(v303); let l = words1(splat(v304 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									{ let v: R<1> = v307; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
									v309 = iota(cx.lid0 % 32);
									v311 = cge_r(v309, splat(v304 as u32));
									v312 = bic_r(v10, v311);
									v313 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
									v315 = bsl_r(v312, v303, bsl_r(v311, v313, v305));
									v317 = cge_r(v233, splat(v304 as u32));
									v319 = bsl_r(v317, add_r(v303, v315), v303);
									v320 = v304.wrapping_shl(1u32 as u32);
									if ((v320 < 8u32)) {
										(v303, v304, v305) = (v319, v320, v315);
										continue 'l50;
									} else {
										'b71: {
											{ let v: R<1> = v319; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
											v326 = ceq_r(v233, splat(7u32 as u32));
											v327 = any(&v326);
											if v327 {
												v331 = add64(splat64(v43 as u64), mul64(cat_w(v234, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v332 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												{ let i = words1(v234); stj_u32(v326, v332, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b71;
											} else {
												break 'b71;
											}
										}
										'b123: {
											if ((v235 <= 8u32)) {
												v340 = clt_r(v233, splat(v235 as u32));
												v341 = bic_r(v10, v340);
												v345 = ld_u32(base_on(&v340, 0u64.wrapping_add((v43 as u64))), ix_on(v340, v233), 4);
												v347 = bsl_r(v341, splat(0u32 as u32), bsl_r(v340, v345, v182));
												(v357, v358, v359) = (v347, 1u32, v183);
												'l91: loop {
													v360 = { let v = words1(v357); let l = words1(splat(v358 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v360; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
													v363 = cge_r(v309, splat(v358 as u32));
													v364 = bic_r(v10, v363);
													v365 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
													v367 = bsl_r(v364, v357, bsl_r(v363, v365, v359));
													v369 = cge_r(v233, splat(v358 as u32));
													v371 = bsl_r(v369, add_r(v357, v367), v357);
													v372 = v358.wrapping_shl(1u32 as u32);
													if ((v372 < 8u32)) {
														(v357, v358, v359) = (v371, v372, v367);
														continue 'l91;
													} else {
														v376 = fla(cx.fp as u64 + 38144, 8);
														v377 = sub_r(v371, v347);
														v379 = { let v = words1(v377); let l = words1(and_r(v234, splat(7u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v380 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v379, v380), v228), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v384 = fla(cx.fp as u64 + 38148, 8);
														v385 = { let v = words1(v371); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v385, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v350, v351) = (v347, v367);
														break 'b123;
													}
												}
											} else {
												'b112: {
													if v122 {
														'b126: {
															if v122 {
																if ((0u32 < v235)) {
																	(v407, v408) = (0u32, 0u32);
																	'l137: loop {
																		v411 = v43.wrapping_add((((v407 as u64)).wrapping_mul(4u64)));
																		v412 = (((v411 as u64)) as *const u32).read_unaligned();
																		(((v411 as u64)) as *mut u32).write_unaligned(v408);
																		v414 = v408.wrapping_add(v412);
																		if v122 {
																			v427 = v407.wrapping_add(1u32);
																			if v122 {
																				if ((v427 < v235)) {
																					(v407, v408) = (v427, v414);
																					continue 'l137;
																				} else {
																					v416 = v414;
																					break 'b126;
																				}
																			} else {
																				v416 = v414;
																				break 'b126;
																			}
																		} else {
																			v416 = v414;
																			break 'b126;
																		}
																	}
																} else {
																	v416 = 0u32;
																	break 'b126;
																}
															} else {
																v416 = 0u32;
																break 'b126;
															}
														}
														(((v43.wrapping_add((((v235 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v416);
														break 'b112;
													} else {
														break 'b112;
													}
												}
												v391 = fla(cx.fp as u64 + 38144, 8);
												v395 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v234, 4);
												v396 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v395, v396), v228), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v400 = fla(cx.fp as u64 + 38148, 8);
												v404 = (((v43.wrapping_add((((v235 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v404 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v350, v351) = (v182, v183);
												break 'b123;
											}
										}
										v353 = fla(cx.fp as u64 + 38144, 8);
										v354 = fla(cx.fp as u64 + 39424, 8);
										cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v10, 8);
										(v289, v290, v291, v292) = (v180, v315, v350, v351);
										break 'b62;
									}
								}
							}
						}
						'b105: {
							v293 = fla(cx.fp as u64 + 39424, 8);
							v294 = fla(cx.fp as u64 + 34304, 8);
							cpy(at((cx.fp as u64 + 34304), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v10, 8);
							cpy(at((cx.fp as u64 + 34048), iota(0), 8), at((cx.fp as u64 + 34304), iota(0), 8), &v10, 8);
							v297 = fla(cx.fp as u64 + 34560, 8);
							v298 = v231;
							v299 = bic_r(v10, v298);
							v301 = bsl_r(v299, splat(0u32 as u32), bsl_r(v298, splat(1u32 as u32), v184));
							if v236 {
								'b88: {
									v435 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
									v437 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
									v439 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
									v440 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
									if ((v440 < 8u32)) {
										(v445, v446) = (v301, v185);
										'l87: loop {
											v447 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v448 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											v449 = { let v = words1(v445); let l = words1(splat(v448 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v450 = iota(cx.lid0 % 32);
											v452 = cge_r(v450, splat(v448 as u32));
											v453 = bic_r(v10, v452);
											v455 = bsl_r(v453, v445, bsl_r(v452, v449, v446));
											v456 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v458 = cge_r(v233, v456);
											v460 = bsl_r(v458, add_r(v445, v455), v445);
											v461 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v461.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
											v464 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v465 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v465 < 8u32)) {
												(v445, v446) = (v460, v455);
												continue 'l87;
											} else {
												(v468, v469) = (v460, v455);
												break 'b88;
											}
										}
									} else {
										(v468, v469) = (v301, v185);
										break 'b88;
									}
								}
								v470 = { let v = words1(v468); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v470; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
								v472 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v468, v301), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v475 = fla(cx.fp as u64 + 38148, 8);
								v476 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v477 = (((cx.fp as u64 + 38400).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v477 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v10, 8);
								(v485, v486, v487, v488) = (v469, v186, v187, v188);
								break 'b105;
							} else {
								v443 = fla(cx.fp as u64 + 38400, 4);
								(v493, v494, v495) = (v301, 1u32, v186);
								'l79: loop {
									v496 = fla(cx.fp as u64 + 43008, 4);
									v497 = { let v = words1(v493); let l = words1(splat(v494 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									{ let v: R<1> = v497; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
									v499 = iota(cx.lid0 % 32);
									v501 = cge_r(v499, splat(v494 as u32));
									v502 = bic_r(v10, v501);
									v503 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
									v505 = bsl_r(v502, v493, bsl_r(v501, v503, v495));
									v507 = cge_r(v233, splat(v494 as u32));
									v509 = bsl_r(v507, add_r(v493, v505), v493);
									v510 = v494.wrapping_shl(1u32 as u32);
									if ((v510 < 8u32)) {
										(v493, v494, v495) = (v509, v510, v505);
										continue 'l79;
									} else {
										'b122: {
											{ let v: R<1> = v509; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
											v516 = ceq_r(v233, splat(7u32 as u32));
											v517 = any(&v516);
											if v517 {
												v521 = add64(splat64(v43 as u64), mul64(cat_w(v234, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v522 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												{ let i = words1(v234); stj_u32(v516, v522, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b122;
											} else {
												break 'b122;
											}
										}
										'b178: {
											if ((v235 <= 8u32)) {
												v530 = clt_r(v233, splat(v235 as u32));
												v531 = bic_r(v10, v530);
												v535 = ld_u32(base_on(&v530, 0u64.wrapping_add((v43 as u64))), ix_on(v530, v233), 4);
												v537 = bsl_r(v531, splat(0u32 as u32), bsl_r(v530, v535, v187));
												(v546, v547, v548) = (v537, 1u32, v188);
												'l146: loop {
													v549 = { let v = words1(v546); let l = words1(splat(v547 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v549; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
													v552 = cge_r(v499, splat(v547 as u32));
													v553 = bic_r(v10, v552);
													v554 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
													v556 = bsl_r(v553, v546, bsl_r(v552, v554, v548));
													v558 = cge_r(v233, splat(v547 as u32));
													v560 = bsl_r(v558, add_r(v546, v556), v546);
													v561 = v547.wrapping_shl(1u32 as u32);
													if ((v561 < 8u32)) {
														(v546, v547, v548) = (v560, v561, v556);
														continue 'l146;
													} else {
														v565 = fla(cx.fp as u64 + 38144, 8);
														v566 = sub_r(v560, v537);
														v568 = { let v = words1(v566); let l = words1(and_r(v234, splat(7u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v569 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v568, v569), v301), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v573 = fla(cx.fp as u64 + 38148, 8);
														v574 = { let v = words1(v560); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v574, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v540, v541) = (v537, v556);
														break 'b178;
													}
												}
											} else {
												'b164: {
													if v122 {
														'b181: {
															if v122 {
																if ((0u32 < v235)) {
																	(v596, v597) = (0u32, 0u32);
																	'l195: loop {
																		v600 = v43.wrapping_add((((v596 as u64)).wrapping_mul(4u64)));
																		v601 = (((v600 as u64)) as *const u32).read_unaligned();
																		(((v600 as u64)) as *mut u32).write_unaligned(v597);
																		v603 = v597.wrapping_add(v601);
																		if v122 {
																			v616 = v596.wrapping_add(1u32);
																			if v122 {
																				if ((v616 < v235)) {
																					(v596, v597) = (v616, v603);
																					continue 'l195;
																				} else {
																					v605 = v603;
																					break 'b181;
																				}
																			} else {
																				v605 = v603;
																				break 'b181;
																			}
																		} else {
																			v605 = v603;
																			break 'b181;
																		}
																	}
																} else {
																	v605 = 0u32;
																	break 'b181;
																}
															} else {
																v605 = 0u32;
																break 'b181;
															}
														}
														(((v43.wrapping_add((((v235 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v605);
														break 'b164;
													} else {
														break 'b164;
													}
												}
												v580 = fla(cx.fp as u64 + 38144, 8);
												v584 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v234, 4);
												v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v584, v585), v301), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v589 = fla(cx.fp as u64 + 38148, 8);
												v593 = (((v43.wrapping_add((((v235 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v593 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v540, v541) = (v187, v188);
												break 'b178;
											}
										}
										v543 = fla(cx.fp as u64 + 38144, 8);
										cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v10, 8);
										(v485, v486, v487, v488) = (v185, v505, v540, v541);
										break 'b105;
									}
								}
							}
						}
						v489 = fla(cx.fp as u64 + 34816, 8);
						cpy(at((cx.fp as u64 + 34816), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v10, 8);
						cpy(at((cx.fp as u64 + 34560), iota(0), 8), at((cx.fp as u64 + 34816), iota(0), 8), &v10, 8);
						(v624, v625) = (0u32, splat(0u32 as u32));
						'l121: loop {
							'b145: {
								v629 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v221.0[r], vdupq_n_s32(-(((v624 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v630 = any(&v629);
								if v630 {
									v632 = ld_u32(((cx.fp as u64 + 34048)) as *const u8, iota(0), 8);
									v633 = add_r(splat(v189 as u32), v632);
									v635 = bsl_r(v629, add_r(v625, splat(1u32 as u32)), v625);
									v636 = add_r(v633, v625);
									v638 = ((v624 as u64)).wrapping_mul(4u64);
									v640 = ld_u32(((cx.fp as u64 + 32512).wrapping_add((v638 as u64))) as *const u8, iota(0), 12);
									v641 = cat_w(v640, R([vdupq_n_u32(0); 1]));
									v643 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v636));
									{ let i = words1(v643); stj_u64(v629, v641, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v649 = v635;
									break 'b145;
								} else {
									v649 = v625;
									break 'b145;
								}
							}
							v650 = v624.wrapping_add(1u32);
							if ((v650 < 3u32)) {
								(v624, v625) = (v650, v649);
								continue 'l121;
							} else {
								'b194: {
									v654 = any(&v298);
									if v654 {
										v656 = ld_u32(((cx.fp as u64 + 34560)) as *const u8, iota(0), 8);
										v657 = add_r(splat(v190 as u32), v656);
										v658 = (cx.fp as u64 + 29204);
										v659 = (((v658 as u64)) as *const u32).read_unaligned();
										v660 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v298, v93, v174, v191, v659);
										v662 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v657));
										{ let i = words1(v662); stj_u64(v298, v660, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b194;
									} else {
										break 'b194;
									}
								}
								v668 = fla(cx.fp as u64 + 34052, 8);
								v669 = ld_u32(((cx.fp as u64 + 34052)) as *const u8, iota(0), 8);
								v670 = (((cx.fp as u64 + 34052).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v671 = v189.wrapping_add(v670);
								v672 = fla(cx.fp as u64 + 34564, 8);
								v673 = ld_u32(((cx.fp as u64 + 34564)) as *const u8, iota(0), 8);
								v674 = (((cx.fp as u64 + 34564).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v675 = v190.wrapping_add(v674);
								v676 = v179.wrapping_add(v92);
								if ((v676 < v176)) {
									(v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189, v190) = (v676, v289, v290, v291, v292, v301, v485, v486, v487, v488, v671, v675);
									continue 'l28;
								} else {
									(v203, v204) = (v671, v675);
									break 'b29;
								}
							}
						}
					}
				} else {
					(v203, v204) = (0u32, 0u32);
					break 'b29;
				}
			}
			'b35: {
				if v122 {
					(((v134 as u64)) as *mut u32).write_unaligned(v203);
					break 'b35;
				} else {
					break 'b35;
				}
			}
			'b42: {
				v685 = (((v134 as u64)) as *const u32).read_unaligned();
				if ((1u32 < v685)) {
					v689 = 1u32;
					'l41: loop {
						v690 = v689.wrapping_shl(1u32 as u32);
						if ((v690 < v685)) {
							v689 = v690;
							continue 'l41;
						} else {
							v693 = v690;
							break 'b42;
						}
					}
				} else {
					v693 = 1u32;
					break 'b42;
				}
			}
			(v699, v700, v701) = (2u32, splat(v44 as u32), splat(v44 as u32));
			'l47: loop {
				v703 = ((v699 <= v693));
				if v703 {
					'b66: {
						v705 = v699.wrapping_shr(1u32 as u32);
						if ((v705 > 0u32)) {
							(v709, v710, v711) = (v705, v700, v701);
							'l65: loop {
								v712 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<1> = v91; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
								(v721, v722, v723) = (v10, v710, v711);
								'l72: loop {
									'b96: {
										v724 = any(&v721);
										if v724 {
											v732 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
											v735 = clt_r(v732, splat(v693.checked_div(2u32).unwrap_or(0) as u32));
											v736 = and_r(v721, v735);
											v737 = any(&v736);
											if v737 {
												'b127: {
													v740 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
													v741 = bsl_r(v736, { let w0 = words1(v740); let w1 = words1(splat(v709 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
													v742 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
													v743 = bsl_r(v736, { let w0 = words1(v742); let w1 = words1(splat(v709 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
													v744 = (v709 == v705);
													if v744 {
														v749 = bsl_r(v736, add_r(mul_r(v741, splat(v699 as u32)), v743), v722);
														v756 = v749;
														break 'b127;
													} else {
														v754 = bsl_r(v736, add_r(mul_r(mul_r(v741, splat(2u32 as u32)), splat(v709 as u32)), v743), v722);
														v756 = v754;
														break 'b127;
													}
												}
												'b151: {
													if v744 {
														v762 = bsl_r(v736, sub_r(sub_r(add_r(mul_r(v741, splat(v699 as u32)), splat(v699 as u32)), splat(1u32 as u32)), v743), v723);
														v767 = v762;
														break 'b151;
													} else {
														v765 = bsl_r(v736, add_r(v756, splat(v709 as u32)), v723);
														v767 = v765;
														break 'b151;
													}
												}
												'b186: {
													v769 = cge_r(v767, splat(v685 as u32));
													v770 = and_r(v736, v769);
													v771 = bic_r(v736, v770);
													v772 = any(&v771);
													if v772 {
														v775 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v756));
														v777 = add64(splat64(v169 as u64), cat_w(v775, R([vdupq_n_u32(0); 1])));
														v778 = ld_u64((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v771, v775), 1);
														v780 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v767));
														v782 = add64(splat64(v169 as u64), cat_w(v780, R([vdupq_n_u32(0); 1])));
														v783 = ld_u64((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v771, v780), 1);
														v785 = lt64s(v783, v778);
														v786 = and_r(v771, v785);
														v787 = any(&v786);
														if v787 {
															{ let i = words1(v775); stj_u64(v786, v783, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															{ let i = words1(v780); stj_u64(v786, v778, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b186;
														} else {
															break 'b186;
														}
													} else {
														break 'b186;
													}
												}
												if v737 {
													v795 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
													{ let i = words1(iota(0)); stj_u32(v736, add_r(v795, splat(v92 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v721, v722, v723) = (v736, v756, v767);
													continue 'l72;
												} else {
													(v726, v727) = (v756, v767);
													break 'b96;
												}
											} else {
												(v726, v727) = (v722, v723);
												break 'b96;
											}
										} else {
											(v726, v727) = (v722, v723);
											break 'b96;
										}
									}
									v729 = v709.wrapping_shr(1u32 as u32);
									if ((v729 > 0u32)) {
										(v709, v710, v711) = (v729, v726, v727);
										continue 'l65;
									} else {
										(v715, v716) = (v726, v727);
										break 'b66;
									}
								}
							}
						} else {
							(v715, v716) = (v700, v701);
							break 'b66;
						}
					}
					v717 = v699.wrapping_shl(1u32 as u32);
					(v699, v700, v701) = (v717, v715, v716);
					continue 'l47;
				} else {
					(v802, v803, v804, v805, v806, v807, v808, v809) = (0u32, splat64(v53 as u64), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), 0u32);
					'l59: loop {
						v811 = ((v802 < v685));
						if v811 {
							'b117: {
								v813 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<1> = add_r(splat(v802 as u32), v91); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
								v816 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v818 = clt_r(v816, splat(v685 as u32));
								v819 = bic_r(v10, v818);
								v820 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v822 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v820));
								v825 = ld_u64(base_on(&v818, 0u64.wrapping_add((v169 as u64))), ix_on(v818, v822), 1);
								v827 = bsl_w(v819, splat64((0i64 as i64) as u64), bsl_w(v818, v825, v803));
								v828 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v829 = clt_r(v828, splat(v685 as u32));
								v830 = v829;
								v831 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v832 = ceq_r(v831, splat(0u32 as u32));
								v833 = v832;
								v834 = bic_r(v830, v833);
								v835 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v838 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v835, splat(1u32 as u32))));
								v841 = ld_u64(base_on(&v834, 0u64.wrapping_add((v169 as u64))), ix_on(v834, v838), 1);
								v844 = and_r(v829, orr_r(v832, ne64(v841, v827)));
								v845 = fla(cx.fp as u64 + 39168, 8);
								v846 = v844;
								v847 = bic_r(v10, v846);
								v849 = bsl_r(v847, splat(0u32 as u32), bsl_r(v846, splat(1u32 as u32), v804));
								v850 = and_r(v91, splat(7));
								v851 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-3))));
								v852 = v92.checked_div(8u32).unwrap_or(0);
								if ((v852 <= 1u32)) {
									v856 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
									(v861, v862, v863) = (v849, 1u32, v805);
									'l84: loop {
										v864 = { let v = words1(v861); let l = words1(splat(v862 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v865 = iota(cx.lid0 % 32);
										v867 = cge_r(v865, splat(v862 as u32));
										v868 = bic_r(v10, v867);
										v870 = bsl_r(v868, v861, bsl_r(v867, v864, v863));
										v872 = cge_r(v850, splat(v862 as u32));
										v874 = bsl_r(v872, add_r(v861, v870), v861);
										v875 = v862.wrapping_shl(1u32 as u32);
										if ((v875 < 8u32)) {
											(v861, v862, v863) = (v874, v875, v870);
											continue 'l84;
										} else {
											v879 = { let v = words1(v874); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v879; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
											v881 = fla(cx.fp as u64 + 42752, 8);
											{ let i = words1(iota(0)); stjf_u32(sub_r(v874, v849), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v884 = fla(cx.fp as u64 + 42756, 8);
											v885 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v886 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stjf_u32(splat(v886 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v888 = fla(cx.fp as u64 + 44032, 8);
											cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v10, 8);
											(v891, v892, v893, v894) = (v870, v806, v807, v808);
											break 'b117;
										}
									}
								} else {
									v859 = fla(cx.fp as u64 + 43008, 4);
									(v902, v903, v904) = (v849, 1u32, v806);
									'l85: loop {
										v905 = { let v = words1(v902); let l = words1(splat(v903 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v906 = iota(cx.lid0 % 32);
										v908 = cge_r(v906, splat(v903 as u32));
										v909 = bic_r(v10, v908);
										v911 = bsl_r(v909, v902, bsl_r(v908, v905, v904));
										v913 = cge_r(v850, splat(v903 as u32));
										v915 = bsl_r(v913, add_r(v902, v911), v902);
										v916 = v903.wrapping_shl(1u32 as u32);
										if ((v916 < 8u32)) {
											(v902, v903, v904) = (v915, v916, v911);
											continue 'l85;
										} else {
											'b130: {
												{ let v: R<1> = v915; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
												v922 = ceq_r(v850, splat(7u32 as u32));
												v923 = any(&v922);
												if v923 {
													v927 = add64(splat64(v43 as u64), mul64(cat_w(v851, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v928 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
													{ let i = words1(v851); stj_u32(v922, v928, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b130;
												} else {
													break 'b130;
												}
											}
											'b187: {
												if ((v852 <= 8u32)) {
													v936 = clt_r(v850, splat(v852 as u32));
													v937 = bic_r(v10, v936);
													v941 = ld_u32(base_on(&v936, 0u64.wrapping_add((v43 as u64))), ix_on(v936, v850), 4);
													v943 = bsl_r(v937, splat(0u32 as u32), bsl_r(v936, v941, v807));
													(v953, v954, v955) = (v943, 1u32, v808);
													'l152: loop {
														v956 = { let v = words1(v953); let l = words1(splat(v954 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v958 = cge_r(v906, splat(v954 as u32));
														v959 = bic_r(v10, v958);
														v961 = bsl_r(v959, v953, bsl_r(v958, v956, v955));
														v963 = cge_r(v850, splat(v954 as u32));
														v965 = bsl_r(v963, add_r(v953, v961), v953);
														v966 = v954.wrapping_shl(1u32 as u32);
														if ((v966 < 8u32)) {
															(v953, v954, v955) = (v965, v966, v961);
															continue 'l152;
														} else {
															v970 = fla(cx.fp as u64 + 42752, 8);
															v971 = sub_r(v965, v943);
															v973 = { let v = words1(v971); let l = words1(and_r(v851, splat(7u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v974 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v973, v974), v849), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v978 = fla(cx.fp as u64 + 42756, 8);
															v979 = { let v = words1(v965); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stjf_u32(v979, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v946, v947) = (v943, v961);
															break 'b187;
														}
													}
												} else {
													'b173: {
														if v122 {
															'b190: {
																if v122 {
																	if ((0u32 < v852)) {
																		(v1001, v1002) = (0u32, 0u32);
																		'l198: loop {
																			v1005 = v43.wrapping_add((((v1001 as u64)).wrapping_mul(4u64)));
																			v1006 = (((v1005 as u64)) as *const u32).read_unaligned();
																			(((v1005 as u64)) as *mut u32).write_unaligned(v1002);
																			v1008 = v1002.wrapping_add(v1006);
																			if v122 {
																				v1021 = v1001.wrapping_add(1u32);
																				if v122 {
																					if ((v1021 < v852)) {
																						(v1001, v1002) = (v1021, v1008);
																						continue 'l198;
																					} else {
																						v1010 = v1008;
																						break 'b190;
																					}
																				} else {
																					v1010 = v1008;
																					break 'b190;
																				}
																			} else {
																				v1010 = v1008;
																				break 'b190;
																			}
																		}
																	} else {
																		v1010 = 0u32;
																		break 'b190;
																	}
																} else {
																	v1010 = 0u32;
																	break 'b190;
																}
															}
															(((v43.wrapping_add((((v852 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1010);
															break 'b173;
														} else {
															break 'b173;
														}
													}
													v985 = fla(cx.fp as u64 + 42752, 8);
													v989 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v851, 4);
													v990 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
													{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v989, v990), v849), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v994 = fla(cx.fp as u64 + 42756, 8);
													v998 = (((v43.wrapping_add((((v852 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v998 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v946, v947) = (v807, v808);
													break 'b187;
												}
											}
											v949 = fla(cx.fp as u64 + 42752, 8);
											v950 = fla(cx.fp as u64 + 44032, 8);
											cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v10, 8);
											(v891, v892, v893, v894) = (v805, v911, v946, v947);
											break 'b117;
										}
									}
								}
							}
							'b140: {
								v895 = fla(cx.fp as u64 + 44032, 8);
								v896 = fla(cx.fp as u64 + 39424, 8);
								cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 44032), iota(0), 8), &v10, 8);
								cpy(at((cx.fp as u64 + 39168), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v10, 8);
								v900 = any(&v846);
								if v900 {
									v1029 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
									v1032 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v809 as u32), v1029)));
									{ let i = words1(v1032); stj_u64(v846, v827, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b140;
								} else {
									break 'b140;
								}
							}
							v1038 = fla(cx.fp as u64 + 39172, 8);
							v1039 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
							v1040 = (((cx.fp as u64 + 39172).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
							v1041 = v809.wrapping_add(v1040);
							v1043 = v802.wrapping_add(v92);
							(v802, v803, v804, v805, v806, v807, v808, v809) = (v1043, v827, v849, v891, v892, v893, v894, v1041);
							continue 'l59;
						} else {
							'b86: {
								if v122 {
									v1045 = v169.wrapping_add(320u64);
									(((v1045 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v809)) as u64)));
									v1050 = v169.wrapping_add(328u64);
									(((v1050 as u64)) as *mut u64).write_unaligned(((v809 as u64)));
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b120: {
								if v122 {
									(((v134 as u64)) as *mut u32).write_unaligned(v204);
									break 'b120;
								} else {
									break 'b120;
								}
							}
							'b144: {
								v1060 = (((v134 as u64)) as *const u32).read_unaligned();
								if ((1u32 < v1060)) {
									v1064 = 1u32;
									'l143: loop {
										v1065 = v1064.wrapping_shl(1u32 as u32);
										if ((v1065 < v1060)) {
											v1064 = v1065;
											continue 'l143;
										} else {
											v1068 = v1065;
											break 'b144;
										}
									}
								} else {
									v1068 = 1u32;
									break 'b144;
								}
							}
							(v1074, v1075, v1076) = (2u32, splat(v44 as u32), splat(v44 as u32));
							'l157: loop {
								v1078 = ((v1074 <= v1068));
								if v1078 {
									'b200: {
										v1080 = v1074.wrapping_shr(1u32 as u32);
										if ((v1080 > 0u32)) {
											(v1084, v1085, v1086) = (v1080, v1075, v1076);
											'l199: loop {
												v1087 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<1> = v91; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
												(v1096, v1097, v1098) = (v10, v1085, v1086);
												'l209: loop {
													'b228: {
														v1099 = any(&v1096);
														if v1099 {
															v1107 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
															v1110 = clt_r(v1107, splat(v1068.checked_div(2u32).unwrap_or(0) as u32));
															v1111 = and_r(v1096, v1110);
															v1112 = any(&v1111);
															if v1112 {
																'b240: {
																	v1115 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
																	v1116 = bsl_r(v1111, { let w0 = words1(v1115); let w1 = words1(splat(v1084 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
																	v1117 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
																	v1118 = bsl_r(v1111, { let w0 = words1(v1117); let w1 = words1(splat(v1084 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
																	v1119 = (v1084 == v1080);
																	if v1119 {
																		v1124 = bsl_r(v1111, add_r(mul_r(v1116, splat(v1074 as u32)), v1118), v1097);
																		v1131 = v1124;
																		break 'b240;
																	} else {
																		v1129 = bsl_r(v1111, add_r(mul_r(mul_r(v1116, splat(2u32 as u32)), splat(v1084 as u32)), v1118), v1097);
																		v1131 = v1129;
																		break 'b240;
																	}
																}
																'b249: {
																	if v1119 {
																		v1137 = bsl_r(v1111, sub_r(sub_r(add_r(mul_r(v1116, splat(v1074 as u32)), splat(v1074 as u32)), splat(1u32 as u32)), v1118), v1098);
																		v1142 = v1137;
																		break 'b249;
																	} else {
																		v1140 = bsl_r(v1111, add_r(v1131, splat(v1084 as u32)), v1098);
																		v1142 = v1140;
																		break 'b249;
																	}
																}
																'b262: {
																	v1144 = cge_r(v1142, splat(v1060 as u32));
																	v1145 = and_r(v1111, v1144);
																	v1146 = bic_r(v1111, v1145);
																	v1147 = any(&v1146);
																	if v1147 {
																		v1150 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1131));
																		v1152 = add64(splat64(v172 as u64), cat_w(v1150, R([vdupq_n_u32(0); 1])));
																		v1153 = ld_u64((0u64.wrapping_add((v172 as u64))) as *const u8, ix_on(v1146, v1150), 1);
																		v1155 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1142));
																		v1157 = add64(splat64(v172 as u64), cat_w(v1155, R([vdupq_n_u32(0); 1])));
																		v1158 = ld_u64((0u64.wrapping_add((v172 as u64))) as *const u8, ix_on(v1146, v1155), 1);
																		v1160 = lt64s(v1158, v1153);
																		v1161 = and_r(v1146, v1160);
																		v1162 = any(&v1161);
																		if v1162 {
																			{ let i = words1(v1150); stj_u64(v1161, v1158, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			{ let i = words1(v1155); stj_u64(v1161, v1153, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			break 'b262;
																		} else {
																			break 'b262;
																		}
																	} else {
																		break 'b262;
																	}
																}
																if v1112 {
																	v1170 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v1111, add_r(v1170, splat(v92 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1096, v1097, v1098) = (v1111, v1131, v1142);
																	continue 'l209;
																} else {
																	(v1101, v1102) = (v1131, v1142);
																	break 'b228;
																}
															} else {
																(v1101, v1102) = (v1097, v1098);
																break 'b228;
															}
														} else {
															(v1101, v1102) = (v1097, v1098);
															break 'b228;
														}
													}
													v1104 = v1084.wrapping_shr(1u32 as u32);
													if ((v1104 > 0u32)) {
														(v1084, v1085, v1086) = (v1104, v1101, v1102);
														continue 'l199;
													} else {
														(v1090, v1091) = (v1101, v1102);
														break 'b200;
													}
												}
											}
										} else {
											(v1090, v1091) = (v1075, v1076);
											break 'b200;
										}
									}
									v1092 = v1074.wrapping_shl(1u32 as u32);
									(v1074, v1075, v1076) = (v1092, v1090, v1091);
									continue 'l157;
								} else {
									(v1177, v1178, v1179, v1180, v1181, v1182, v1183, v1184) = (0u32, splat64(v53 as u64), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), 0u32);
									'l193: loop {
										v1186 = ((v1177 < v1060));
										if v1186 {
											'b237: {
												v1188 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<1> = add_r(splat(v1177 as u32), v91); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
												v1191 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												v1193 = clt_r(v1191, splat(v1060 as u32));
												v1194 = bic_r(v10, v1193);
												v1195 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												v1197 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1195));
												v1200 = ld_u64(base_on(&v1193, 0u64.wrapping_add((v172 as u64))), ix_on(v1193, v1197), 1);
												v1202 = bsl_w(v1194, splat64((0i64 as i64) as u64), bsl_w(v1193, v1200, v1178));
												v1203 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												v1204 = clt_r(v1203, splat(v1060 as u32));
												v1205 = v1204;
												v1206 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												v1207 = ceq_r(v1206, splat(0u32 as u32));
												v1208 = v1207;
												v1209 = bic_r(v1205, v1208);
												v1210 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												v1213 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1210, splat(1u32 as u32))));
												v1216 = ld_u64(base_on(&v1209, 0u64.wrapping_add((v172 as u64))), ix_on(v1209, v1213), 1);
												v1219 = and_r(v1204, orr_r(v1207, ne64(v1216, v1202)));
												v1220 = fla(cx.fp as u64 + 39168, 8);
												v1221 = v1219;
												v1222 = bic_r(v10, v1221);
												v1224 = bsl_r(v1222, splat(0u32 as u32), bsl_r(v1221, splat(1u32 as u32), v1179));
												v1225 = and_r(v91, splat(7));
												v1226 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-3))));
												v1227 = v92.checked_div(8u32).unwrap_or(0);
												if ((v1227 <= 1u32)) {
													v1231 = fla(cx.fp as u64 + 43008, 4);
													{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
													(v1236, v1237, v1238) = (v1224, 1u32, v1180);
													'l220: loop {
														v1239 = { let v = words1(v1236); let l = words1(splat(v1237 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1240 = iota(cx.lid0 % 32);
														v1242 = cge_r(v1240, splat(v1237 as u32));
														v1243 = bic_r(v10, v1242);
														v1245 = bsl_r(v1243, v1236, bsl_r(v1242, v1239, v1238));
														v1247 = cge_r(v1225, splat(v1237 as u32));
														v1249 = bsl_r(v1247, add_r(v1236, v1245), v1236);
														v1250 = v1237.wrapping_shl(1u32 as u32);
														if ((v1250 < 8u32)) {
															(v1236, v1237, v1238) = (v1249, v1250, v1245);
															continue 'l220;
														} else {
															v1254 = { let v = words1(v1249); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1254; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
															v1256 = fla(cx.fp as u64 + 42752, 8);
															{ let i = words1(iota(0)); stjf_u32(sub_r(v1249, v1224), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1259 = fla(cx.fp as u64 + 42756, 8);
															v1260 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
															v1261 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1261 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1263 = fla(cx.fp as u64 + 44032, 8);
															cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v10, 8);
															(v1266, v1267, v1268, v1269) = (v1245, v1181, v1182, v1183);
															break 'b237;
														}
													}
												} else {
													v1234 = fla(cx.fp as u64 + 43008, 4);
													(v1277, v1278, v1279) = (v1224, 1u32, v1181);
													'l221: loop {
														v1280 = { let v = words1(v1277); let l = words1(splat(v1278 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1281 = iota(cx.lid0 % 32);
														v1283 = cge_r(v1281, splat(v1278 as u32));
														v1284 = bic_r(v10, v1283);
														v1286 = bsl_r(v1284, v1277, bsl_r(v1283, v1280, v1279));
														v1288 = cge_r(v1225, splat(v1278 as u32));
														v1290 = bsl_r(v1288, add_r(v1277, v1286), v1277);
														v1291 = v1278.wrapping_shl(1u32 as u32);
														if ((v1291 < 8u32)) {
															(v1277, v1278, v1279) = (v1290, v1291, v1286);
															continue 'l221;
														} else {
															'b243: {
																{ let v: R<1> = v1290; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
																v1297 = ceq_r(v1225, splat(7u32 as u32));
																v1298 = any(&v1297);
																if v1298 {
																	v1302 = add64(splat64(v43 as u64), mul64(cat_w(v1226, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1303 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
																	{ let i = words1(v1226); stj_u32(v1297, v1303, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b243;
																} else {
																	break 'b243;
																}
															}
															'b263: {
																if ((v1227 <= 8u32)) {
																	v1311 = clt_r(v1225, splat(v1227 as u32));
																	v1312 = bic_r(v10, v1311);
																	v1316 = ld_u32(base_on(&v1311, 0u64.wrapping_add((v43 as u64))), ix_on(v1311, v1225), 4);
																	v1318 = bsl_r(v1312, splat(0u32 as u32), bsl_r(v1311, v1316, v1182));
																	(v1328, v1329, v1330) = (v1318, 1u32, v1183);
																	'l250: loop {
																		v1331 = { let v = words1(v1328); let l = words1(splat(v1329 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1333 = cge_r(v1281, splat(v1329 as u32));
																		v1334 = bic_r(v10, v1333);
																		v1336 = bsl_r(v1334, v1328, bsl_r(v1333, v1331, v1330));
																		v1338 = cge_r(v1225, splat(v1329 as u32));
																		v1340 = bsl_r(v1338, add_r(v1328, v1336), v1328);
																		v1341 = v1329.wrapping_shl(1u32 as u32);
																		if ((v1341 < 8u32)) {
																			(v1328, v1329, v1330) = (v1340, v1341, v1336);
																			continue 'l250;
																		} else {
																			v1345 = fla(cx.fp as u64 + 42752, 8);
																			v1346 = sub_r(v1340, v1318);
																			v1348 = { let v = words1(v1346); let l = words1(and_r(v1226, splat(7u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			v1349 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
																			{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1348, v1349), v1224), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			v1353 = fla(cx.fp as u64 + 42756, 8);
																			v1354 = { let v = words1(v1340); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			{ let i = words1(iota(0)); stjf_u32(v1354, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			(v1321, v1322) = (v1318, v1336);
																			break 'b263;
																		}
																	}
																} else {
																	'b259: {
																		if v122 {
																			'b266: {
																				if v122 {
																					if ((0u32 < v1227)) {
																						(v1376, v1377) = (0u32, 0u32);
																						'l269: loop {
																							v1380 = v43.wrapping_add((((v1376 as u64)).wrapping_mul(4u64)));
																							v1381 = (((v1380 as u64)) as *const u32).read_unaligned();
																							(((v1380 as u64)) as *mut u32).write_unaligned(v1377);
																							v1383 = v1377.wrapping_add(v1381);
																							if v122 {
																								v1396 = v1376.wrapping_add(1u32);
																								if v122 {
																									if ((v1396 < v1227)) {
																										(v1376, v1377) = (v1396, v1383);
																										continue 'l269;
																									} else {
																										v1385 = v1383;
																										break 'b266;
																									}
																								} else {
																									v1385 = v1383;
																									break 'b266;
																								}
																							} else {
																								v1385 = v1383;
																								break 'b266;
																							}
																						}
																					} else {
																						v1385 = 0u32;
																						break 'b266;
																					}
																				} else {
																					v1385 = 0u32;
																					break 'b266;
																				}
																			}
																			(((v43.wrapping_add((((v1227 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1385);
																			break 'b259;
																		} else {
																			break 'b259;
																		}
																	}
																	v1360 = fla(cx.fp as u64 + 42752, 8);
																	v1364 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v1226, 4);
																	v1365 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1364, v1365), v1224), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1369 = fla(cx.fp as u64 + 42756, 8);
																	v1373 = (((v43.wrapping_add((((v1227 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stjf_u32(splat(v1373 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1321, v1322) = (v1182, v1183);
																	break 'b263;
																}
															}
															v1324 = fla(cx.fp as u64 + 42752, 8);
															v1325 = fla(cx.fp as u64 + 44032, 8);
															cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v10, 8);
															(v1266, v1267, v1268, v1269) = (v1180, v1286, v1321, v1322);
															break 'b237;
														}
													}
												}
											}
											'b246: {
												v1270 = fla(cx.fp as u64 + 44032, 8);
												v1271 = fla(cx.fp as u64 + 39424, 8);
												cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 44032), iota(0), 8), &v10, 8);
												cpy(at((cx.fp as u64 + 39168), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v10, 8);
												v1275 = any(&v1221);
												if v1275 {
													v1404 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
													v1407 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1184 as u32), v1404)));
													{ let i = words1(v1407); stj_u64(v1221, v1202, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b246;
												} else {
													break 'b246;
												}
											}
											v1413 = fla(cx.fp as u64 + 39172, 8);
											v1414 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
											v1415 = (((cx.fp as u64 + 39172).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
											v1416 = v1184.wrapping_add(v1415);
											v1418 = v1177.wrapping_add(v92);
											(v1177, v1178, v1179, v1180, v1181, v1182, v1183, v1184) = (v1418, v1202, v1224, v1266, v1267, v1268, v1269, v1416);
											continue 'l193;
										} else {
											if v122 {
												v1420 = v172.wrapping_add(320u64);
												(((v1420 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1184)) as u64)));
												v1425 = v172.wrapping_add(328u64);
												(((v1425 as u64)) as *mut u64).write_unaligned(((v1184 as u64)));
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

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40dddafd015cfc3d(cx: Cx) {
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
	i8890422aa9dc5f10(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40def9c6e6698b67(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_shr(32u64 as u32);
		v8 = (a0 & 4294967295u64);
		v9 = shr64(a1, (32u64 as u32) % 64);
		v10 = and_r(a1, splat64(4294967295u64 as u64));
		v11 = (v7 != 0u64);
		if v11 {
			v13 = ne64(v9, splat64(0u64 as u64));
			v16 = v13;
			break 'b3;
		} else {
			v16 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v17 = v16;
	v18 = and_r(v2, v17);
	v19 = bic_r(v2, v18);
	v20 = mul64(splat64(v7 as u64), v10);
	v22 = add64(v20, mul64(splat64(v8 as u64), v9));
	v24 = lt64(splat64(4294967295u64 as u64), v22);
	v25 = and_r(v19, v24);
	v26 = orr_r(v18, v25);
	v27 = bic_r(v19, v26);
	v28 = mul64(splat64(v8 as u64), v10);
	v30 = add64(v28, shl64(v22, (32u64 as u32) % 64));
	v32 = lt64(v30, v28);
	v33 = bic_r(v27, v32);
	return bsl_w(v27, bsl_w(v33, v30, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `own_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40eb8044be78e49c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v34: R<1>;
	let mut v31: u32;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v39: i64;
	let mut v41: i32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v51: u32;
	let mut v58: bool;
	let mut v85: u16;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v94: bool;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v167: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v156: u64;
	let mut v160: u16;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v81: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v118: bool;
	let mut v173: u32;
	let mut v185: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v214: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	'b3: {
		v8 = k;
		v15 = 0u32;
		v16 = R([vdupq_n_u32(0); 1]);
		v23 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1 as u64)) as *const u64).read_unaligned();
		if ((v23 == v25)) {
			v34 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v31 = (((v26.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			if ((v31 == 0u32)) {
				(v54, v55, v56, v57) = (v8, splat(v25 as u32), splat(v15 as u32), v16);
				'l6: loop {
					'b16: {
						v58 = any(&v54);
						if v58 {
							v66 = clt_r(v55, splat(v23 as u32));
							v67 = and_r(v54, v66);
							v68 = any(&v67);
							if v68 {
								v71 = i3d498210d8ff1b2a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v67, a0, a1, v55, a2);
								v72 = v71;
								v73 = and_r(v67, v72);
								v74 = bsl_r(v73, v55, v56);
								v75 = orr_r(v57, v73);
								v76 = bic_r(v67, v75);
								v77 = any(&v76);
								if v77 {
									v81 = bsl_r(v76, add_r(v55, splat(1u32 as u32)), v55);
									(v54, v55, v56, v57) = (v76, v81, v74, v75);
									continue 'l6;
								} else {
									(v60, v61) = (v75, v74);
									break 'b16;
								}
							} else {
								(v60, v61) = (v57, v56);
								break 'b16;
							}
						} else {
							(v60, v61) = (v57, v56);
							break 'b16;
						}
					}
					v62 = bic_r(v8, v60);
					v63 = bsl_r(v62, splat(4294967295u32 as u32), v61);
					v34 = v63;
					break 'b3;
				}
			} else {
				v39 = (((112u32 & ((!7u32)))) as i64);
				v41 = (((v26.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
				v47 = v26.wrapping_add(((((v39.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
				v49 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v51 = (((v47.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v51 != 0u32)) {
					v85 = (((v47.wrapping_add(8u64) as u64)) as *const u16).read_unaligned();
					v86 = (v85 as u32);
					v87 = i47c1568c7e274b9c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v8, a0, a2, v86);
					(v91, v92, v93) = (v8, splat(v25 as u32), splat(v23 as u32));
					'l11: loop {
						'b25: {
							v94 = any(&v91);
							if v94 {
								v97 = clt_r(v92, v93);
								v98 = and_r(v91, v97);
								v99 = any(&v98);
								if v99 {
									v103 = R(core::array::from_fn(|r| vshlq_u32(add_r(v92, v93).0[r], vdupq_n_s32(-1))));
									v104 = i86c156b577987fd8(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v98, a1, v103, v86);
									v106 = lt64s(v104, v87);
									v107 = and_r(v98, v106);
									v108 = bic_r(v98, v106);
									v110 = bsl_r(v107, add_r(v103, splat(1u32 as u32)), v92);
									v111 = bsl_r(v108, v103, v93);
									(v91, v92, v93) = (v98, v110, v111);
									continue 'l11;
								} else {
									(v114, v115, v116, v117) = (v8, v92, splat(v15 as u32), v16);
									break 'b25;
								}
							} else {
								(v114, v115, v116, v117) = (v8, v92, splat(v15 as u32), v16);
								break 'b25;
							}
						}
						'l25: loop {
							'b37: {
								v118 = any(&v114);
								if v118 {
									'b43: {
										v125 = clt_r(v115, splat(v23 as u32));
										v126 = v125;
										v127 = and_r(v114, v126);
										v128 = any(&v127);
										if v128 {
											v131 = i86c156b577987fd8(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v127, a1, v115, v86);
											v133 = bsl_r(v127, eq64(v131, v87), v125);
											v136 = v133;
											break 'b43;
										} else {
											v136 = v125;
											break 'b43;
										}
									}
									v137 = v136;
									v138 = and_r(v114, v137);
									v139 = any(&v138);
									if v139 {
										v141 = i3d498210d8ff1b2a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v138, a0, a1, v115, a2);
										v142 = v141;
										v143 = and_r(v138, v142);
										v144 = bsl_r(v143, v115, v116);
										v145 = orr_r(v117, v143);
										v146 = bic_r(v138, v145);
										v147 = any(&v146);
										if v147 {
											v151 = bsl_r(v146, add_r(v115, splat(1u32 as u32)), v115);
											(v114, v115, v116, v117) = (v146, v151, v144, v145);
											continue 'l25;
										} else {
											(v120, v121) = (v145, v144);
											break 'b37;
										}
									} else {
										(v120, v121) = (v117, v116);
										break 'b37;
									}
								} else {
									(v120, v121) = (v117, v116);
									break 'b37;
								}
							}
							v122 = bic_r(v8, v120);
							v123 = bsl_r(v122, splat(4294967295u32 as u32), v121);
							v34 = v123;
							break 'b3;
						}
					}
				} else {
					'b20: {
						if ((0u32 < v49)) {
							(v154, v155) = (splat64(2611923443488327891u64 as u64), 0u32);
							'l19: loop {
								v156 = v47.wrapping_add(8u64);
								v160 = (((v156.wrapping_add(((2u32.wrapping_mul(v155) as u64))) as u64)) as *const u16).read_unaligned();
								v162 = i47c1568c7e274b9c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v8, a0, a2, ((v160 as u32)));
								v164 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v8, v26, 0u32, v154, v162);
								v165 = any(&v8);
								if v165 {
									v173 = v155.wrapping_add(1u32);
									if v165 {
										if ((v173 < v49)) {
											(v154, v155) = (v164, v173);
											continue 'l19;
										} else {
											v167 = v164;
											break 'b20;
										}
									} else {
										v167 = v164;
										break 'b20;
									}
								} else {
									v167 = v164;
									break 'b20;
								}
							}
						} else {
							v167 = splat64(2611923443488327891u64 as u64);
							break 'b20;
						}
					}
					v168 = i2c82f6b30e64313d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v8, v26, 0u32, 0u32, v167);
					v169 = v168;
					(v181, v182, v183, v184) = (v8, splat(0u32 as u32), splat(v15 as u32), v16);
					'l28: loop {
						'b42: {
							v185 = any(&v181);
							if v185 {
								v192 = v169;
								v195 = clt_r(v182, (lo::<1, 2>(v192)));
								v196 = and_r(v181, v195);
								v197 = any(&v196);
								if v197 {
									v203 = i010226af67a2b257(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v196, v26, 0u32, 0u32, add_r((lo::<1, 2>(shr64(v192, (32u64 as u32) % 64))), v182));
									v204 = i3d498210d8ff1b2a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v196, a0, a1, v203, a2);
									v205 = v204;
									v206 = and_r(v196, v205);
									v207 = bsl_r(v206, v203, v183);
									v208 = orr_r(v184, v206);
									v209 = bic_r(v196, v208);
									v210 = any(&v209);
									if v210 {
										v214 = bsl_r(v209, add_r(v182, splat(1u32 as u32)), v182);
										(v181, v182, v183, v184) = (v209, v214, v207, v208);
										continue 'l28;
									} else {
										(v187, v188) = (v208, v207);
										break 'b42;
									}
								} else {
									(v187, v188) = (v184, v183);
									break 'b42;
								}
							} else {
								(v187, v188) = (v184, v183);
								break 'b42;
							}
						}
						v189 = bic_r(v8, v187);
						v190 = bsl_r(v189, splat(4294967295u32 as u32), v188);
						v34 = v190;
						break 'b3;
					}
				}
			}
		}
	}
	return v34;
}

/// `wave_filter_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40f5df52021cb1a3(cx: Cx) {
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
	idc459be869f43206(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_proposed`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i412043ac6d967b48(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v54: u32;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v125: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v126: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v31 = add_r(a2, splat(4u32 as u32));
		v34 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v31), 1);
		v35 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v2, v24, v34);
		v36 = add_r(a2, splat(12u32 as u32));
		v39 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v36), 1);
		v41 = and_r(R(core::array::from_fn(|r| vshlq_u32(v39.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v42 = fla(cx.fp as u64 + 10752, 280);
		v43 = a0.wrapping_add(208u64);
		v44 = add_r(a1, splat(24u32 as u32));
		v46 = add64(splat64(v26 as u64), cat_w(v44, R([vdupq_n_u32(0); 1])));
		v47 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v44), 1);
		v48 = fla(cx.fp as u64 + 19712, 280);
		i3df53420fe399f4f(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v2, a0, v26, v24, v28, v30, v43, v47, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
		v50 = fla(cx.fp as u64 + 81920, 280);
		cpy(at((cx.fp as u64 + 19712), iota(0), 280), at((cx.fp as u64 + 81920), iota(0), 280), &v2, 280);
		cpy(at((cx.fp as u64 + 10752), iota(0), 280), at((cx.fp as u64 + 19712), iota(0), 280), &v2, 280);
		v54 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v28.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v54.wrapping_mul(v30).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v63 = iae994616da39d0ff(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v2, v42, v35, v41, splat(((v61 as i32)) as u32));
		v65 = ceq_r(v63, splat(4294967295u32 as u32));
		v66 = and_r(v2, v65);
		v67 = bic_r(v2, v66);
		v68 = any(&v67);
		if v68 {
			v70 = ceq_r(v41, splat(4u32 as u32));
			v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v35), splat(2u32 as u32))));
			v77 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v67, v74), 1);
			v80 = and_r(v70, ceq_r(v77, splat(4294967295u32 as u32)));
			v81 = and_r(v67, v80);
			v82 = orr_r(v66, v81);
			v83 = bic_r(v67, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v89 = v70;
					v90 = and_r(v83, v89);
					v91 = bic_r(v83, v89);
					v92 = any(&v90);
					if v92 {
						v95 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v90, a0, v77);
						v98 = v95;
						break 'b8;
					} else {
						v98 = splat(v11 as u32);
						break 'b8;
					}
				}
				'b11: {
					v99 = bsl_r(v91, splat(0u32 as u32), v98);
					v100 = fla(cx.fp as u64 + 29696, 368);
					v101 = fla(cx.fp as u64 + 41472, 368);
					v102 = (l64(v42)[first(&v83)] as u64);
					v104 = eq64(v42, splat64(v102 as u64));
					v105 = bic_r(v83, v104);
					v106 = any(&v105);
					if v106 {
						if37cc647a2fd5472(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v83, v42, a2, v35, v63);
						v109 = fla(cx.fp as u64 + 97792, 368);
						cpy(at((cx.fp as u64 + 41472), iota(0), 368), at((cx.fp as u64 + 97792), iota(0), 368), &v83, 368);
						break 'b11;
					} else {
						iedc581251d5ceedd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v83, v102, a2, v35, v63);
						v113 = fla(cx.fp as u64 + 97792, 368);
						cpy(at((cx.fp as u64 + 41472), iota(0), 368), at((cx.fp as u64 + 97792), iota(0), 368), &v83, 368);
						break 'b11;
					}
				}
				cpy(at((cx.fp as u64 + 29696), iota(0), 368), at((cx.fp as u64 + 41472), iota(0), 368), &v83, 368);
				v117 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v83, v100);
				(v119, v120, v121, v122) = (v83, v117, splat(v11 as u32), splat(0u32 as u32));
				'l12: loop {
					'b17: {
						v123 = any(&v119);
						if v123 {
							v129 = cne_r(v120, splat(4294967295u32 as u32));
							v130 = and_r(v119, v129);
							v131 = any(&v130);
							if v131 {
								'b22: {
									v134 = and_r(v130, v89);
									v135 = any(&v134);
									if v135 {
										'b23: {
											v138 = cge_r(v120, v99);
											v139 = v138;
											v140 = bic_r(v134, v139);
											v141 = any(&v140);
											if v141 {
												v151 = i15cb7be98eb430f6(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v140, a0, v77, v120);
												v153 = bsl_r(v140, ceq_r(v151, R([vdupq_n_u32(0); 1])), v138);
												v156 = v153;
												break 'b23;
											} else {
												v156 = v138;
												break 'b23;
											}
										}
										v157 = bsl_r(v134, v156, v70);
										v144 = v157;
										break 'b22;
									} else {
										v144 = v70;
										break 'b22;
									}
								}
								'b28: {
									v145 = v144;
									v146 = and_r(v130, v145);
									v147 = bic_r(v130, v146);
									v148 = bic_r(v147, v82);
									v149 = any(&v148);
									if v149 {
										v159 = i179ddf765776dc62(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v148, v42, a2, v35, v63, v120);
										v161 = ceq_r(v159, R([vdupq_n_u32(0); 1]));
										v162 = and_r(v148, v161);
										v163 = orr_r(v146, v162);
										v164 = bic_r(v148, v163);
										v165 = bic_r(v164, v82);
										v166 = any(&v165);
										if v166 {
											v174 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v165, v44), 1);
											v175 = bsl_r(v165, v174, v121);
											v176 = fla(cx.fp as u64 + 53504, 280);
											i0d6d5337086bc9b9(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v165, a0, v26, v24, v28, v30, v43, 4294967295u32, a2, v35, v63, v120, v175);
											cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 81920), iota(0), 280), &v165, 280);
											v180 = i29e68df75fe4dce2(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v165, v176, a1, false, splat64(a3 as u64), add_r(a4, v122));
											v182 = bsl_r(v165, add_r(v122, v180), v122);
											(v169, v170) = (v175, v182);
											break 'b28;
										} else {
											(v169, v170) = (v121, v122);
											break 'b28;
										}
									} else {
										(v169, v170) = (v121, v122);
										break 'b28;
									}
								}
								v171 = bic_r(v130, v82);
								v172 = any(&v171);
								if v172 {
									v185 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v171, v100);
									v186 = bsl_r(v171, v185, v120);
									(v119, v120, v121, v122) = (v171, v186, v169, v170);
									continue 'l12;
								} else {
									v125 = v170;
									break 'b17;
								}
							} else {
								v125 = v122;
								break 'b17;
							}
						} else {
							v125 = v122;
							break 'b17;
						}
					}
					v126 = bsl_r(v83, v125, splat(0u32 as u32));
					v87 = v126;
					break 'b5;
				}
			} else {
				v87 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v87 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v87;
}

