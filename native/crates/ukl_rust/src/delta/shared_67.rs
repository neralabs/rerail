//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `change_rows_change`'s chunk of every lane.
pub(super) unsafe fn ib90e20784822cfd7(cx: Cx) {
	let mut v12: R<2>;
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
	let mut v40: u64;
	let mut v41: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v54: u32;
	let mut v62: i32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v100: u32;
	let mut v101: R<2>;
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
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v134: u64;
	let mut v139: u32;
	let mut v140: bool;
	let mut v154: R<2>;
	let mut v151: u32;
	let mut v152: bool;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: bool;
	let mut v155: bool;
	let mut v163: R<2>;
	let mut v159: u32;
	let mut v161: R<2>;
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
	let mut v167: R<2>;
	let mut v219: bool;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v237: u32;
	let mut v241: bool;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v246: bool;
	let mut v249: bool;
	let mut v251: i32;
	let mut v252: u32;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v293: bool;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v309: u32;
	let mut v310: R<4>;
	let mut v311: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: u32;
	let mut v300: bool;
	let mut v286: R<2>;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v342: u32;
	let mut v349: u32;
	let mut v344: u32;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v329: u32;
	let mut v331: u32;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v339: R<2>;
	let mut v388: u32;
	let mut v390: u32;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v358: R<4>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v433: u64;
	let mut v403: R<4>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v438: u32;
	let mut v439: R<4>;
	let mut v441: u32;
	let mut v408: bool;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v365: R<2>;
	let mut v366: u32;
	let mut v453: u32;
	let mut v454: u32;
	let mut v455: u32;
	let mut v464: u32;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v385: R<2>;
	let mut v456: R<2>;
	let mut v457: R<4>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v410: R<2>;
	let mut v411: u32;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v430: R<2>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v926: u32;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v930: u32;
	let mut v934: u32;
	let mut v483: R<2>;
	let mut v484: R<4>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v931: u32;
	let mut v940: u32;
	let mut v490: R<4>;
	let mut v492: R<4>;
	let mut v494: R<2>;
	let mut v495: u32;
	let mut v498: R<4>;
	let mut v550: R<2>;
	let mut v551: u32;
	let mut v942: bool;
	let mut v500: R<2>;
	let mut v521: R<2>;
	let mut v552: R<4>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: u32;
	let mut v944: u32;
	let mut v1029: u32;
	let mut v1030: u32;
	let mut v501: R<2>;
	let mut v502: u32;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v518: u32;
	let mut v522: R<2>;
	let mut v524: R<4>;
	let mut v527: R<4>;
	let mut v528: R<2>;
	let mut v529: u32;
	let mut v531: R<4>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v948: u32;
	let mut v1032: bool;
	let mut v538: R<4>;
	let mut v539: R<4>;
	let mut v542: R<4>;
	let mut v543: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v576: R<4>;
	let mut v577: R<2>;
	let mut v949: R<4>;
	let mut v954: R<2>;
	let mut v1027: u32;
	let mut v1034: R<4>;
	let mut v1037: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1043: R<2>;
	let mut v1046: R<4>;
	let mut v1047: R<4>;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1053: R<2>;
	let mut v1054: R<2>;
	let mut v1055: R<2>;
	let mut v1058: R<2>;
	let mut v1061: R<4>;
	let mut v1064: R<2>;
	let mut v1065: R<4>;
	let mut v1066: R<2>;
	let mut v1067: R<2>;
	let mut v1068: R<2>;
	let mut v675: R<4>;
	let mut v677: R<4>;
	let mut v679: R<2>;
	let mut v680: u32;
	let mut v683: R<4>;
	let mut v730: R<2>;
	let mut v731: u32;
	let mut v955: bool;
	let mut v1071: R<4>;
	let mut v1076: R<2>;
	let mut v1077: u32;
	let mut v1074: R<4>;
	let mut v1111: R<2>;
	let mut v1112: u32;
	let mut v1247: u64;
	let mut v1252: u64;
	let mut v685: R<2>;
	let mut v706: R<2>;
	let mut v732: R<4>;
	let mut v733: R<2>;
	let mut v735: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v742: R<2>;
	let mut v744: R<2>;
	let mut v745: u32;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v599: R<2>;
	let mut v600: u32;
	let mut v957: R<2>;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v962: bool;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1085: R<2>;
	let mut v1087: R<2>;
	let mut v1088: u32;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1118: R<2>;
	let mut v1120: R<2>;
	let mut v1122: R<2>;
	let mut v1123: u32;
	let mut v686: R<2>;
	let mut v687: u32;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v696: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v702: R<2>;
	let mut v703: u32;
	let mut v707: R<2>;
	let mut v709: R<4>;
	let mut v712: R<4>;
	let mut v713: R<2>;
	let mut v714: u32;
	let mut v751: R<2>;
	let mut v752: bool;
	let mut v601: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v612: u32;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v969: bool;
	let mut v1022: u32;
	let mut v1092: R<2>;
	let mut v1094: R<4>;
	let mut v1097: R<4>;
	let mut v1098: R<2>;
	let mut v1099: u32;
	let mut v1101: R<4>;
	let mut v1129: R<2>;
	let mut v1130: bool;
	let mut v722: R<4>;
	let mut v727: R<2>;
	let mut v728: bool;
	let mut v756: R<4>;
	let mut v757: R<2>;
	let mut v616: R<4>;
	let mut v617: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v624: R<4>;
	let mut v625: R<2>;
	let mut v656: u32;
	let mut v631: R<4>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v640: R<4>;
	let mut v644: u32;
	let mut v973: R<2>;
	let mut v979: R<2>;
	let mut v977: R<2>;
	let mut v1104: R<4>;
	let mut v1105: R<4>;
	let mut v1109: bool;
	let mut v1134: R<4>;
	let mut v1135: R<2>;
	let mut v595: R<4>;
	let mut v596: R<4>;
	let mut v647: u32;
	let mut v648: u32;
	let mut v1231: R<2>;
	let mut v1234: R<2>;
	let mut v880: u64;
	let mut v881: u32;
	let mut v856: bool;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v778: R<2>;
	let mut v779: u32;
	let mut v651: u64;
	let mut v652: u32;
	let mut v654: u32;
	let mut v984: R<2>;
	let mut v988: R<2>;
	let mut v986: R<2>;
	let mut v1240: R<4>;
	let mut v1241: R<2>;
	let mut v1242: u32;
	let mut v1243: u32;
	let mut v1245: u32;
	let mut v1143: R<2>;
	let mut v1144: R<2>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1157: R<2>;
	let mut v1158: u32;
	let mut v858: u32;
	let mut v866: u32;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v870: u64;
	let mut v871: R<2>;
	let mut v875: R<4>;
	let mut v876: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v900: u32;
	let mut v901: R<4>;
	let mut v903: R<2>;
	let mut v780: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v788: R<2>;
	let mut v790: R<2>;
	let mut v791: u32;
	let mut v667: u32;
	let mut v990: R<2>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v993: bool;
	let mut v1159: R<2>;
	let mut v1161: R<2>;
	let mut v1162: R<2>;
	let mut v1163: R<2>;
	let mut v1165: R<2>;
	let mut v1167: R<2>;
	let mut v1168: u32;
	let mut v859: u32;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<4>;
	let mut v909: R<4>;
	let mut v910: R<2>;
	let mut v911: u32;
	let mut v912: u32;
	let mut v913: R<4>;
	let mut v914: R<2>;
	let mut v915: u32;
	let mut v916: u32;
	let mut v917: u32;
	let mut v795: R<4>;
	let mut v796: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v803: R<4>;
	let mut v804: R<2>;
	let mut v835: u32;
	let mut v810: R<4>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v819: R<4>;
	let mut v823: u32;
	let mut v996: R<2>;
	let mut v998: R<4>;
	let mut v999: R<4>;
	let mut v1001: R<2>;
	let mut v1003: R<4>;
	let mut v1004: R<4>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: bool;
	let mut v1172: R<4>;
	let mut v1173: R<2>;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1180: R<4>;
	let mut v1181: R<2>;
	let mut v1212: u32;
	let mut v1187: R<4>;
	let mut v1191: R<2>;
	let mut v1192: R<2>;
	let mut v1196: R<4>;
	let mut v1200: u32;
	let mut v887: u32;
	let mut v775: R<4>;
	let mut v826: u32;
	let mut v827: u32;
	let mut v1153: R<4>;
	let mut v1154: R<4>;
	let mut v1203: u32;
	let mut v1204: u32;
	let mut v890: u32;
	let mut v830: u64;
	let mut v831: u32;
	let mut v833: u32;
	let mut v1016: R<2>;
	let mut v1207: u64;
	let mut v1208: u32;
	let mut v1210: u32;
	let mut v846: u32;
	let mut v1223: u32;
	'b5: {
		v12 = R([vdupq_n_u32(u32::MAX); 2]);
		v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(3) as u64);
		v17 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v46 = (cx.tg as u64 + 0);
		v47 = (cx.tg as u64 + 528);
		v54 = 0u32;
		v62 = 0i32;
		v66 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v40 != 0)) {
			v72 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v76 = (((v40.wrapping_add((((v41 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v72 >= v76)) {
				return;
			} else {
				v81 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v86 = (((v40.wrapping_add((((v41.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v81 >= v86)) {
					return;
				} else {
					v90 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v95 = (((v40.wrapping_add((((v41.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v13, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39);
	v106 = (cx.fp as u64 + 46592);
	{ let f = [(v106 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v104 as u64) as *mut u8, 176); }
	{ let f = [(v104 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v103 as u64) as *mut u8, 176); }
	v109 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v18, v16, v100);
	if ((v109 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v113 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v18, v16, v109);
			v117 = v14.wrapping_add((((v109.wrapping_mul(v66) as u64)).wrapping_mul(4u64)));
			v120 = v15.wrapping_add(((v109.wrapping_mul(v68) as u64)));
			v126 = ((v109.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v127 = v17.wrapping_add(v126);
			v128 = v18.wrapping_add(v126);
			v129 = v100.wrapping_sub(v113);
			v131 = ceq_r(v101, splat(0u32 as u32));
			v132 = any(&v131);
			if v132 {
				'b17: {
					v134 = v46.wrapping_add(0u64);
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
						v165 = (words2(and_r(v163, splat(1)))[first(&v131)] as i32);
						v167 = bsl_r(v131, splat(if ((v165 != 0)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
						v154 = v167;
						break 'b17;
					}
				}
				'b27: {
					v155 = (words2(v154)[first(&v131)] != 0);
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
		v144 = v46.wrapping_add(0u64);
		v145 = (((v144 as u64)) as *const u32).read_unaligned();
		v146 = (v145 != 0u32);
		if v146 {
			return;
		} else {
			'b28: {
				v176 = (((v117.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v177 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v103, v176);
				v179 = (((v117.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v103, v179);
				v181 = (cx.fp as u64 + 29696);
				{ let f = [(v103 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v181 as u64) as *mut u8, 176); }
				v183 = (cx.fp as u64 + 37632);
				v184 = (cx.fp as u64 + 48896);
				core::ptr::write_bytes((v184 as u64) as *mut u8, 0, 8);
				v186 = (((v120 as u64)) as *const u64).read_unaligned();
				(((v184 as u64)) as *mut u32).write_unaligned(((v186 as u32)));
				v189 = (cx.fp as u64 + 48900);
				v191 = (((v120.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				(((v189 as u64)) as *mut u32).write_unaligned(((v191 as u32)));
				v194 = (cx.fp as u64 + 49152);
				{ let f = [(v184 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v194 as u64) as *mut u8, 8); }
				v196 = (cx.fp as u64 + 37888);
				{ let f = [(v194 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v196 as u64) as *mut u8, 8); }
				{ let f = [(v196 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v183 as u64) as *mut u8, 8); }
				v199 = (cx.fp as u64 + 38144);
				core::ptr::write_bytes((v184 as u64) as *mut u8, 0, 8);
				v202 = (((v120.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				(((v184 as u64)) as *mut u32).write_unaligned(((v202 as u32)));
				v206 = (((v120.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				(((v189 as u64)) as *mut u32).write_unaligned(((v206 as u32)));
				{ let f = [(v184 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v194 as u64) as *mut u8, 8); }
				v210 = (cx.fp as u64 + 38400);
				{ let f = [(v194 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v210 as u64) as *mut u8, 8); }
				{ let f = [(v210 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v199 as u64) as *mut u8, 8); }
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
				i5eaac4da9ce9a6c4(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v12, v181, v183);
				v223 = fla(cx.fp as u64 + 60928, 24);
				cpy(at((cx.fp as u64 + 39936), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v12, 24);
				cpy(at((cx.fp as u64 + 39168), iota(0), 24), at((cx.fp as u64 + 39936), iota(0), 24), &v12, 24);
				v226 = fla(cx.fp as u64 + 40704, 24);
				v227 = fla(cx.fp as u64 + 41472, 24);
				i5eaac4da9ce9a6c4(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v12, v181, v199);
				cpy(at((cx.fp as u64 + 41472), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v12, 24);
				cpy(at((cx.fp as u64 + 40704), iota(0), 24), at((cx.fp as u64 + 41472), iota(0), 24), &v12, 24);
				if v219 {
					v232 = fla(cx.fp as u64 + 39184, 24);
					v233 = ld_u32(((cx.fp as u64 + 39184)) as *const u8, iota(0), 24);
					v234 = (((cx.fp as u64 + 39184).wrapping_add(first(&v12) as u64 * 24)) as *const u32).read_unaligned();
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
					v244 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
					v245 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v12) as u64 * 24)) as *const u8).read_unaligned() != 0);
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
			(v254, v255, v256) = (v12, v101, splat(0u32 as u32));
			'l38: loop {
				'b43: {
					v257 = any(&v254);
					if v257 {
						v260 = clt_r(v255, splat(v237 as u32));
						v261 = and_r(v254, v260);
						v262 = any(&v261);
						if v262 {
							'b48: {
								v265 = icb3d1122dbde1db0(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v261, splat64(v181 as u64), v220, v255);
								v266 = cne_r(v265, splat(4294967295u32 as u32));
								v267 = v266;
								v268 = and_r(v261, v267);
								v269 = any(&v268);
								if v269 {
									v272 = fla(cx.fp as u64 + 44032, 4);
									v273 = i1d932715dea479ed(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v268, splat64(v181 as u64), v120, false, v265, v272);
									v275 = bsl_r(v268, cne_r(v273, splat((0i64 as i32) as u32)), v266);
									v278 = v275;
									break 'b48;
								} else {
									v278 = v266;
									break 'b48;
								}
							}
							v279 = v278;
							v280 = bic_r(v261, v279);
							v283 = bsl_r(v261, add_r(v256, bsl_r(v280, splat(0u32 as u32), splat(1u32 as u32))), v256);
							if v262 {
								v286 = bsl_r(v261, add_r(v255, splat(v102 as u32)), v255);
								(v254, v255, v256) = (v261, v286, v283);
								continue 'l38;
							} else {
								(v289, v290, v291, v292) = (v12, v101, splat(0u32 as u32), v283);
								break 'b43;
							}
						} else {
							(v289, v290, v291, v292) = (v12, v101, splat(0u32 as u32), v256);
							break 'b43;
						}
					} else {
						(v289, v290, v291, v292) = (v12, v101, splat(0u32 as u32), v256);
						break 'b43;
					}
				}
				'l43: loop {
					'b51: {
						v293 = any(&v289);
						if v293 {
							v303 = clt_r(v290, splat(0u32 as u32));
							v304 = and_r(v289, v303);
							v305 = any(&v304);
							if v305 {
								'b60: {
									v309 = (((v120.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v310 = fla(cx.fp as u64 + 44032, 8);
									v311 = ie740e0f4602f5502(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v304, splat64(v181 as u64), v226, splat64(v199 as u64), v309, v290, v310);
									v315 = ceq_r(v311, splat((0i64 as i32) as u32));
									v316 = and_r(v304, v315);
									v317 = bic_r(v304, v316);
									v318 = any(&v317);
									if v318 {
										v322 = bsl_r(v317, add_r(v291, splat(0u32 as u32)), v291);
										if v249 {
											v329 = (((v120.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v331 = (((v120.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v332 = ld64n((cx.fp as u64 + 44032) as u64);
											v333 = i6585182e17c3bbb2(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v317, v181, v183, v329, v331, v332, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v252);
											v335 = bsl_r(v317, add_r(v292, v333), v292);
											(v325, v326) = (v322, v335);
											break 'b60;
										} else {
											(v325, v326) = (v322, v292);
											break 'b60;
										}
									} else {
										(v325, v326) = (v291, v292);
										break 'b60;
									}
								}
								if v305 {
									v339 = bsl_r(v304, add_r(v290, splat(v102 as u32)), v290);
									(v289, v290, v291, v292) = (v304, v339, v325, v326);
									continue 'l43;
								} else {
									(v295, v296) = (v326, v325);
									break 'b51;
								}
							} else {
								(v295, v296) = (v292, v291);
								break 'b51;
							}
						} else {
							(v295, v296) = (v292, v291);
							break 'b51;
						}
					}
					'b61: {
						v297 = and_r(v101, splat(7));
						v298 = R(core::array::from_fn(|r| vshlq_u32(v101.0[r], vdupq_n_s32(-3))));
						v299 = v102.checked_div(8u32).unwrap_or(0);
						v300 = (v299 <= 1u32);
						if v300 {
							v342 = { let v = words2(v295); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v349 = v342;
							break 'b61;
						} else {
							'b68: {
								v344 = { let v = words2(v295); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v346 = ceq_r(v297, splat(0u32 as u32));
								v347 = any(&v346);
								if v347 {
									{ let i = words2(v298); stj_u32(v346, splat(v344 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b68;
								} else {
									break 'b68;
								}
							}
							v358 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
							(v361, v362) = (v12, v297);
							'l72: loop {
								'b84: {
									v363 = any(&v361);
									if v363 {
										v370 = clt_r(v362, splat(v299 as u32));
										v371 = and_r(v361, v370);
										v372 = any(&v371);
										if v372 {
											v378 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v371, v362), 4);
											v379 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
											{ let i = words2(iota(0)); stj_u32(v371, add_r(v379, v378), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v372 {
												v385 = bsl_r(v371, add_r(v362, splat(8u32 as u32)), v362);
												(v361, v362) = (v371, v385);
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
								v365 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
								v366 = { let v = words2(v365); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v349 = v366;
								break 'b61;
							}
						}
					}
					'b69: {
						if v300 {
							v388 = { let v = words2(v296); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							break 'b69;
						} else {
							'b75: {
								v390 = { let v = words2(v296); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v392 = ceq_r(v297, splat(0u32 as u32));
								v393 = any(&v392);
								if v393 {
									{ let i = words2(v298); stj_u32(v392, splat(v390 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b75;
								} else {
									break 'b75;
								}
							}
							v403 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
							(v406, v407) = (v12, v297);
							'l81: loop {
								'b96: {
									v408 = any(&v406);
									if v408 {
										v415 = clt_r(v407, splat(v299 as u32));
										v416 = and_r(v406, v415);
										v417 = any(&v416);
										if v417 {
											v423 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v416, v407), 4);
											v424 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
											{ let i = words2(iota(0)); stj_u32(v416, add_r(v424, v423), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v417 {
												v430 = bsl_r(v416, add_r(v407, splat(8u32 as u32)), v407);
												(v406, v407) = (v416, v430);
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
								v410 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
								v411 = { let v = words2(v410); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								break 'b69;
							}
						}
					}
					'b80: {
						if v132 {
							'b85: {
								v433 = v47.wrapping_add(0u64);
								if v219 {
									v445 = i792c6eec1cd60777(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v131, v177, v349);
									v448 = v445;
									break 'b85;
								} else {
									v448 = splat(4294967295u32 as u32);
									break 'b85;
								}
							}
							(((v433 as u64)) as *mut u32).write_unaligned((words2(v448)[last(&v131)] as u32));
							(((v47.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
							break 'b80;
						} else {
							break 'b80;
						}
					}
					'b93: {
						v438 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v439 = fla(cx.fp as u64 + 44032, 4);
						v441 = (((v47.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						{ let v: R<2> = splat(v441 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 44032)) as *mut u32).add(4 * r), v.0[r]); } }
						if ((0u32 < v237)) {
							(v453, v454, v455) = (0u32, 0u32, 0u32);
							'l92: loop {
								'b103: {
									v456 = add_r(splat(v453 as u32), v101);
									v457 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(4 * r), v.0[r]); } }
									v460 = clt_r(v456, splat(v237 as u32));
									v461 = bic_r(v12, v460);
									v462 = any(&v460);
									if v462 {
										v469 = icb3d1122dbde1db0(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v460, splat64(v181 as u64), v220, v456);
										v472 = v469;
										break 'b103;
									} else {
										v472 = splat(v54 as u32);
										break 'b103;
									}
								}
								'b109: {
									v473 = bsl_r(v461, splat(4294967295u32 as u32), v472);
									v475 = cne_r(v473, splat(4294967295u32 as u32));
									v476 = bic_r(v12, v475);
									v477 = any(&v475);
									if v477 {
										v479 = i1d932715dea479ed(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v475, splat64(v181 as u64), v120, false, v473, v457);
										v482 = v479;
										break 'b109;
									} else {
										v482 = splat(v62 as u32);
										break 'b109;
									}
								}
								'b131: {
									v483 = bsl_r(v476, splat((0i64 as i32) as u32), v482);
									v484 = fla(cx.fp as u64 + 46336, 8);
									v485 = cne_r(v483, splat((0i64 as i32) as u32));
									v486 = v485;
									v487 = bic_r(v12, v486);
									v488 = bsl_r(v487, splat(0u32 as u32), splat(1u32 as u32));
									if v300 {
										'b123: {
											v490 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
											v492 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<2> = splat(1u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
											v494 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
											v495 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
											if ((v495 < 8u32)) {
												v500 = v488;
												'l122: loop {
													v501 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													v502 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													v503 = { let v = words2(v500); let l = words2(splat(v502 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v504 = iota(cx.lid0 % 32);
													v506 = cge_r(v504, splat(v502 as u32));
													v507 = bic_r(v12, v506);
													v508 = bsl_r(v507, v500, v503);
													v509 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													v511 = cge_r(v297, v509);
													v513 = bsl_r(v511, add_r(v500, v508), v500);
													v514 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													{ let v: R<2> = R(core::array::from_fn(|r| vshlq_u32(v514.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
													v517 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													v518 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													if ((v518 < 8u32)) {
														v500 = v513;
														continue 'l122;
													} else {
														v521 = v513;
														break 'b123;
													}
												}
											} else {
												v521 = v488;
												break 'b123;
											}
										}
										v522 = { let v = words2(v521); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v522; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
										v524 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v521, v488), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v527 = fla(cx.fp as u64 + 50436, 8);
										v528 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v529 = (((cx.fp as u64 + 50688).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v529 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v531 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v12, 8);
										break 'b131;
									} else {
										v498 = fla(cx.fp as u64 + 50688, 4);
										(v550, v551) = (v488, 1u32);
										'l119: loop {
											v552 = fla(cx.fp as u64 + 55296, 4);
											v553 = { let v = words2(v550); let l = words2(splat(v551 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											{ let v: R<2> = v553; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
											v555 = iota(cx.lid0 % 32);
											v557 = cge_r(v555, splat(v551 as u32));
											v558 = bic_r(v12, v557);
											v559 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
											v560 = bsl_r(v558, v550, v559);
											v562 = cge_r(v297, splat(v551 as u32));
											v564 = bsl_r(v562, add_r(v550, v560), v550);
											v565 = v551.wrapping_shl(1u32 as u32);
											if ((v565 < 8u32)) {
												(v550, v551) = (v564, v565);
												continue 'l119;
											} else {
												'b140: {
													{ let v: R<2> = v564; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
													v571 = ceq_r(v297, splat(7u32 as u32));
													v572 = any(&v571);
													if v572 {
														v576 = add64(splat64(v46 as u64), mul64(cat_w(v298, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v577 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
														{ let i = words2(v298); stj_u32(v571, v577, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b140;
													} else {
														break 'b140;
													}
												}
												'b189: {
													if ((v299 <= 8u32)) {
														v585 = clt_r(v297, splat(v299 as u32));
														v586 = bic_r(v12, v585);
														v590 = ld_u32(base_on(&v585, 0u64.wrapping_add((v46 as u64))), ix_on(v585, v297), 4);
														v591 = bsl_r(v586, splat(0u32 as u32), v590);
														(v599, v600) = (v591, 1u32);
														'l159: loop {
															v601 = { let v = words2(v599); let l = words2(splat(v600 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
															{ let v: R<2> = v601; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
															v604 = cge_r(v555, splat(v600 as u32));
															v605 = bic_r(v12, v604);
															v606 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
															v607 = bsl_r(v605, v599, v606);
															v609 = cge_r(v297, splat(v600 as u32));
															v611 = bsl_r(v609, add_r(v599, v607), v599);
															v612 = v600.wrapping_shl(1u32 as u32);
															if ((v612 < 8u32)) {
																(v599, v600) = (v611, v612);
																continue 'l159;
															} else {
																v616 = fla(cx.fp as u64 + 50432, 8);
																v617 = sub_r(v611, v591);
																v619 = { let v = words2(v617); let l = words2(and_r(v298, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																v620 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
																{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v619, v620), v488), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v624 = fla(cx.fp as u64 + 50436, 8);
																v625 = { let v = words2(v611); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																{ let i = words2(iota(0)); stjf_u32(v625, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b189;
															}
														}
													} else {
														'b178: {
															if v132 {
																'b192: {
																	if v132 {
																		if ((0u32 < v299)) {
																			(v647, v648) = (0u32, 0u32);
																			'l202: loop {
																				v651 = v46.wrapping_add((((v647 as u64)).wrapping_mul(4u64)));
																				v652 = (((v651 as u64)) as *const u32).read_unaligned();
																				(((v651 as u64)) as *mut u32).write_unaligned(v648);
																				v654 = v648.wrapping_add(v652);
																				if v132 {
																					v667 = v647.wrapping_add(1u32);
																					if v132 {
																						if ((v667 < v299)) {
																							(v647, v648) = (v667, v654);
																							continue 'l202;
																						} else {
																							v656 = v654;
																							break 'b192;
																						}
																					} else {
																						v656 = v654;
																						break 'b192;
																					}
																				} else {
																					v656 = v654;
																					break 'b192;
																				}
																			}
																		} else {
																			v656 = 0u32;
																			break 'b192;
																		}
																	} else {
																		v656 = 0u32;
																		break 'b192;
																	}
																}
																(((v46.wrapping_add((((v299 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v656);
																break 'b178;
															} else {
																break 'b178;
															}
														}
														v631 = fla(cx.fp as u64 + 50432, 8);
														v635 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v298, 4);
														v636 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v635, v636), v488), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v640 = fla(cx.fp as u64 + 50436, 8);
														v644 = (((v46.wrapping_add((((v299 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words2(iota(0)); stjf_u32(splat(v644 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b189;
													}
												}
												v595 = fla(cx.fp as u64 + 50432, 8);
												v596 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v12, 8);
												break 'b131;
											}
										}
									}
								}
								'b171: {
									v538 = fla(cx.fp as u64 + 51712, 8);
									v539 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v12, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v12, 8);
									v542 = fla(cx.fp as u64 + 46848, 8);
									v543 = v483;
									v546 = and_r(v485, ceq_r(v543, splat(v252 as u32)));
									v547 = bic_r(v12, v546);
									v548 = bsl_r(v547, splat(0u32 as u32), splat(1u32 as u32));
									if v300 {
										'b156: {
											v675 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
											v677 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<2> = splat(1u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
											v679 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
											v680 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
											if ((v680 < 8u32)) {
												v685 = v548;
												'l155: loop {
													v686 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													v687 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													v688 = { let v = words2(v685); let l = words2(splat(v687 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v689 = iota(cx.lid0 % 32);
													v691 = cge_r(v689, splat(v687 as u32));
													v692 = bic_r(v12, v691);
													v693 = bsl_r(v692, v685, v688);
													v694 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													v696 = cge_r(v297, v694);
													v698 = bsl_r(v696, add_r(v685, v693), v685);
													v699 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													{ let v: R<2> = R(core::array::from_fn(|r| vshlq_u32(v699.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
													v702 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													v703 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													if ((v703 < 8u32)) {
														v685 = v698;
														continue 'l155;
													} else {
														v706 = v698;
														break 'b156;
													}
												}
											} else {
												v706 = v548;
												break 'b156;
											}
										}
										v707 = { let v = words2(v706); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v707; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
										v709 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v706, v548), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v712 = fla(cx.fp as u64 + 50436, 8);
										v713 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v714 = (((cx.fp as u64 + 50688).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v714 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v12, 8);
										break 'b171;
									} else {
										v683 = fla(cx.fp as u64 + 50688, 4);
										(v730, v731) = (v548, 1u32);
										'l148: loop {
											v732 = fla(cx.fp as u64 + 55296, 4);
											v733 = { let v = words2(v730); let l = words2(splat(v731 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											{ let v: R<2> = v733; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
											v735 = iota(cx.lid0 % 32);
											v737 = cge_r(v735, splat(v731 as u32));
											v738 = bic_r(v12, v737);
											v739 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
											v740 = bsl_r(v738, v730, v739);
											v742 = cge_r(v297, splat(v731 as u32));
											v744 = bsl_r(v742, add_r(v730, v740), v730);
											v745 = v731.wrapping_shl(1u32 as u32);
											if ((v745 < 8u32)) {
												(v730, v731) = (v744, v745);
												continue 'l148;
											} else {
												'b188: {
													{ let v: R<2> = v744; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
													v751 = ceq_r(v297, splat(7u32 as u32));
													v752 = any(&v751);
													if v752 {
														v756 = add64(splat64(v46 as u64), mul64(cat_w(v298, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v757 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
														{ let i = words2(v298); stj_u32(v751, v757, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b188;
													} else {
														break 'b188;
													}
												}
												'b242: {
													if ((v299 <= 8u32)) {
														v765 = clt_r(v297, splat(v299 as u32));
														v766 = bic_r(v12, v765);
														v770 = ld_u32(base_on(&v765, 0u64.wrapping_add((v46 as u64))), ix_on(v765, v297), 4);
														v771 = bsl_r(v766, splat(0u32 as u32), v770);
														(v778, v779) = (v771, 1u32);
														'l213: loop {
															v780 = { let v = words2(v778); let l = words2(splat(v779 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
															{ let v: R<2> = v780; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
															v783 = cge_r(v735, splat(v779 as u32));
															v784 = bic_r(v12, v783);
															v785 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
															v786 = bsl_r(v784, v778, v785);
															v788 = cge_r(v297, splat(v779 as u32));
															v790 = bsl_r(v788, add_r(v778, v786), v778);
															v791 = v779.wrapping_shl(1u32 as u32);
															if ((v791 < 8u32)) {
																(v778, v779) = (v790, v791);
																continue 'l213;
															} else {
																v795 = fla(cx.fp as u64 + 50432, 8);
																v796 = sub_r(v790, v771);
																v798 = { let v = words2(v796); let l = words2(and_r(v298, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																v799 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
																{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v798, v799), v548), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v803 = fla(cx.fp as u64 + 50436, 8);
																v804 = { let v = words2(v790); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																{ let i = words2(iota(0)); stjf_u32(v804, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b242;
															}
														}
													} else {
														'b228: {
															if v132 {
																'b245: {
																	if v132 {
																		if ((0u32 < v299)) {
																			(v826, v827) = (0u32, 0u32);
																			'l257: loop {
																				v830 = v46.wrapping_add((((v826 as u64)).wrapping_mul(4u64)));
																				v831 = (((v830 as u64)) as *const u32).read_unaligned();
																				(((v830 as u64)) as *mut u32).write_unaligned(v827);
																				v833 = v827.wrapping_add(v831);
																				if v132 {
																					v846 = v826.wrapping_add(1u32);
																					if v132 {
																						if ((v846 < v299)) {
																							(v826, v827) = (v846, v833);
																							continue 'l257;
																						} else {
																							v835 = v833;
																							break 'b245;
																						}
																					} else {
																						v835 = v833;
																						break 'b245;
																					}
																				} else {
																					v835 = v833;
																					break 'b245;
																				}
																			}
																		} else {
																			v835 = 0u32;
																			break 'b245;
																		}
																	} else {
																		v835 = 0u32;
																		break 'b245;
																	}
																}
																(((v46.wrapping_add((((v299 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v835);
																break 'b228;
															} else {
																break 'b228;
															}
														}
														v810 = fla(cx.fp as u64 + 50432, 8);
														v814 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v298, 4);
														v815 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v814, v815), v548), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v819 = fla(cx.fp as u64 + 50436, 8);
														v823 = (((v46.wrapping_add((((v299 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words2(iota(0)); stjf_u32(splat(v823 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b242;
													}
												}
												v775 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v12, 8);
												break 'b171;
											}
										}
									}
								}
								'b199: {
									v722 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v12, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v12, 8);
									v727 = and_r(v485, splat(if ((v438 != 4294967295u32)) { u32::MAX } else { 0 }));
									v728 = any(&v727);
									if v728 {
										'b210: {
											if v728 {
												v880 = v120.wrapping_add(32u64);
												v881 = (((v880 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v881)) {
													v858 = 0u32;
													'l222: loop {
														v859 = v438.wrapping_add(v454);
														v860 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v861 = add_r(splat(v859 as u32), v860);
														v862 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(4 * r))));
														v863 = ida4e112f6bbe8273(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v727, v181, v862, v473, v858);
														i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v727, v177, v861, v858, v863);
														if v728 {
															v887 = v858.wrapping_add(1u32);
															if v728 {
																v890 = (((v880 as u64)) as *const u32).read_unaligned();
																if ((v887 < v890)) {
																	v858 = v887;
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
										v866 = v438.wrapping_add(v454);
										v867 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v868 = add_r(splat(v866 as u32), v867);
										v870 = (((v177.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v871 = mul_r(splat(4u32 as u32), v868);
										v875 = add64(splat64(v177 as u64), add64(splat64(v870 as u64), cat_w(v871, R([vdupq_n_u32(0); 2]))));
										v876 = v543;
										{ let i = words2(v871); stj_u32(v727, v876, |j| ((0u64.wrapping_add((v870 as u64)).wrapping_add((v177 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										icd1517f8d05bcaf7(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v727, v177, v868, v876);
										break 'b199;
									} else {
										break 'b199;
									}
								}
								'b223: {
									v856 = any(&v546);
									if v856 {
										v896 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v897 = add_r(splat(v455 as u32), v896);
										v898 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(4 * r))));
										v900 = (((v120.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v901 = ida4e112f6bbe8273(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v546, v181, v898, v473, v900);
										v903 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v897));
										{ let i = words2(v903); stj_u64(v546, v901, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b223;
									} else {
										break 'b223;
									}
								}
								v909 = fla(cx.fp as u64 + 46340, 8);
								v910 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v911 = (((cx.fp as u64 + 46340).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
								v912 = v454.wrapping_add(v911);
								v913 = fla(cx.fp as u64 + 46852, 8);
								v914 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v915 = (((cx.fp as u64 + 46852).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
								v916 = v455.wrapping_add(v915);
								v917 = v453.wrapping_add(v102);
								if ((v917 < v237)) {
									(v453, v454, v455) = (v917, v912, v916);
									continue 'l92;
								} else {
									v464 = v916;
									break 'b93;
								}
							}
						} else {
							v464 = 0u32;
							break 'b93;
						}
					}
					'b104: {
						if v132 {
							(((v144 as u64)) as *mut u32).write_unaligned(v464);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b111: {
						v926 = (((v144 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v926)) {
							v930 = 1u32;
							'l110: loop {
								v931 = v930.wrapping_shl(1u32 as u32);
								if ((v931 < v926)) {
									v930 = v931;
									continue 'l110;
								} else {
									v934 = v931;
									break 'b111;
								}
							}
						} else {
							v934 = 1u32;
							break 'b111;
						}
					}
					v940 = 2u32;
					'l116: loop {
						v942 = ((v940 <= v934));
						if v942 {
							'b135: {
								v944 = v940.wrapping_shr(1u32 as u32);
								if ((v944 > 0u32)) {
									v948 = v944;
									'l134: loop {
										v949 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<2> = v101; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
										v954 = v12;
										'l141: loop {
											'b164: {
												v955 = any(&v954);
												if v955 {
													v957 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
													v960 = clt_r(v957, splat(v934.checked_div(2u32).unwrap_or(0) as u32));
													v961 = and_r(v954, v960);
													v962 = any(&v961);
													if v962 {
														'b193: {
															v965 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
															v966 = bsl_r(v961, { let w0 = words2(v965); let w1 = words2(splat(v948 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
															v967 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
															v968 = bsl_r(v961, { let w0 = words2(v967); let w1 = words2(splat(v948 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
															v969 = (v948 == v944);
															if v969 {
																v973 = add_r(mul_r(v966, splat(v940 as u32)), v968);
																v979 = v973;
																break 'b193;
															} else {
																v977 = add_r(mul_r(mul_r(v966, splat(2u32 as u32)), splat(v948 as u32)), v968);
																v979 = v977;
																break 'b193;
															}
														}
														'b218: {
															if v969 {
																v984 = sub_r(sub_r(add_r(mul_r(v966, splat(v940 as u32)), splat(v940 as u32)), splat(1u32 as u32)), v968);
																v988 = v984;
																break 'b218;
															} else {
																v986 = add_r(v979, splat(v948 as u32));
																v988 = v986;
																break 'b218;
															}
														}
														'b250: {
															v990 = cge_r(v988, splat(v926 as u32));
															v991 = and_r(v961, v990);
															v992 = bic_r(v961, v991);
															v993 = any(&v992);
															if v993 {
																v996 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v979));
																v998 = add64(splat64(v180 as u64), cat_w(v996, R([vdupq_n_u32(0); 2])));
																v999 = ld_u64((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v992, v996), 1);
																v1001 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v988));
																v1003 = add64(splat64(v180 as u64), cat_w(v1001, R([vdupq_n_u32(0); 2])));
																v1004 = ld_u64((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v992, v1001), 1);
																v1006 = lt64s(v1004, v999);
																v1007 = and_r(v992, v1006);
																v1008 = any(&v1007);
																if v1008 {
																	{ let i = words2(v996); stj_u64(v1007, v1004, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words2(v1001); stj_u64(v1007, v999, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b250;
																} else {
																	break 'b250;
																}
															} else {
																break 'b250;
															}
														}
														if v962 {
															v1016 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
															{ let i = words2(iota(0)); stj_u32(v961, add_r(v1016, splat(v102 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v954 = v961;
															continue 'l141;
														} else {
															break 'b164;
														}
													} else {
														break 'b164;
													}
												} else {
													break 'b164;
												}
											}
											v1022 = v948.wrapping_shr(1u32 as u32);
											if ((v1022 > 0u32)) {
												v948 = v1022;
												continue 'l134;
											} else {
												break 'b135;
											}
										}
									}
								} else {
									break 'b135;
								}
							}
							v1027 = v940.wrapping_shl(1u32 as u32);
							v940 = v1027;
							continue 'l116;
						} else {
							(v1029, v1030) = (0u32, 0u32);
							'l128: loop {
								v1032 = ((v1029 < v926));
								if v1032 {
									'b183: {
										v1034 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<2> = add_r(splat(v1029 as u32), v101); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
										v1037 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v1039 = clt_r(v1037, splat(v926 as u32));
										v1040 = bic_r(v12, v1039);
										v1041 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v1043 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1041));
										v1046 = ld_u64(base_on(&v1039, 0u64.wrapping_add((v180 as u64))), ix_on(v1039, v1043), 1);
										v1047 = bsl_w(v1040, splat64((0i64 as i64) as u64), v1046);
										v1048 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v1049 = clt_r(v1048, splat(v926 as u32));
										v1050 = v1049;
										v1051 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v1052 = ceq_r(v1051, splat(0u32 as u32));
										v1053 = v1052;
										v1054 = bic_r(v1050, v1053);
										v1055 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v1058 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1055, splat(1u32 as u32))));
										v1061 = ld_u64(base_on(&v1054, 0u64.wrapping_add((v180 as u64))), ix_on(v1054, v1058), 1);
										v1064 = and_r(v1049, orr_r(v1052, ne64(v1061, v1047)));
										v1065 = fla(cx.fp as u64 + 51456, 8);
										v1066 = v1064;
										v1067 = bic_r(v12, v1066);
										v1068 = bsl_r(v1067, splat(0u32 as u32), splat(1u32 as u32));
										if v300 {
											v1071 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
											(v1076, v1077) = (v1068, 1u32);
											'l153: loop {
												v1078 = { let v = words2(v1076); let l = words2(splat(v1077 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
												v1079 = iota(cx.lid0 % 32);
												v1081 = cge_r(v1079, splat(v1077 as u32));
												v1082 = bic_r(v12, v1081);
												v1083 = bsl_r(v1082, v1076, v1078);
												v1085 = cge_r(v297, splat(v1077 as u32));
												v1087 = bsl_r(v1085, add_r(v1076, v1083), v1076);
												v1088 = v1077.wrapping_shl(1u32 as u32);
												if ((v1088 < 8u32)) {
													(v1076, v1077) = (v1087, v1088);
													continue 'l153;
												} else {
													v1092 = { let v = words2(v1087); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
													{ let v: R<2> = v1092; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
													v1094 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words2(iota(0)); stjf_u32(sub_r(v1087, v1068), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1097 = fla(cx.fp as u64 + 55044, 8);
													v1098 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													v1099 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words2(iota(0)); stjf_u32(splat(v1099 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1101 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v12, 8);
													break 'b183;
												}
											}
										} else {
											v1074 = fla(cx.fp as u64 + 55296, 4);
											(v1111, v1112) = (v1068, 1u32);
											'l154: loop {
												v1113 = { let v = words2(v1111); let l = words2(splat(v1112 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
												v1114 = iota(cx.lid0 % 32);
												v1116 = cge_r(v1114, splat(v1112 as u32));
												v1117 = bic_r(v12, v1116);
												v1118 = bsl_r(v1117, v1111, v1113);
												v1120 = cge_r(v297, splat(v1112 as u32));
												v1122 = bsl_r(v1120, add_r(v1111, v1118), v1111);
												v1123 = v1112.wrapping_shl(1u32 as u32);
												if ((v1123 < 8u32)) {
													(v1111, v1112) = (v1122, v1123);
													continue 'l154;
												} else {
													'b196: {
														{ let v: R<2> = v1122; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
														v1129 = ceq_r(v297, splat(7u32 as u32));
														v1130 = any(&v1129);
														if v1130 {
															v1134 = add64(splat64(v46 as u64), mul64(cat_w(v298, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v1135 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
															{ let i = words2(v298); stj_u32(v1129, v1135, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b196;
														} else {
															break 'b196;
														}
													}
													'b251: {
														if ((v299 <= 8u32)) {
															v1143 = clt_r(v297, splat(v299 as u32));
															v1144 = bic_r(v12, v1143);
															v1148 = ld_u32(base_on(&v1143, 0u64.wrapping_add((v46 as u64))), ix_on(v1143, v297), 4);
															v1149 = bsl_r(v1144, splat(0u32 as u32), v1148);
															(v1157, v1158) = (v1149, 1u32);
															'l219: loop {
																v1159 = { let v = words2(v1157); let l = words2(splat(v1158 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
																v1161 = cge_r(v1114, splat(v1158 as u32));
																v1162 = bic_r(v12, v1161);
																v1163 = bsl_r(v1162, v1157, v1159);
																v1165 = cge_r(v297, splat(v1158 as u32));
																v1167 = bsl_r(v1165, add_r(v1157, v1163), v1157);
																v1168 = v1158.wrapping_shl(1u32 as u32);
																if ((v1168 < 8u32)) {
																	(v1157, v1158) = (v1167, v1168);
																	continue 'l219;
																} else {
																	v1172 = fla(cx.fp as u64 + 55040, 8);
																	v1173 = sub_r(v1167, v1149);
																	v1175 = { let v = words2(v1173); let l = words2(and_r(v298, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																	v1176 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
																	{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v1175, v1176), v1068), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1180 = fla(cx.fp as u64 + 55044, 8);
																	v1181 = { let v = words2(v1167); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																	{ let i = words2(iota(0)); stjf_u32(v1181, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b251;
																}
															}
														} else {
															'b237: {
																if v132 {
																	'b254: {
																		if v132 {
																			if ((0u32 < v299)) {
																				(v1203, v1204) = (0u32, 0u32);
																				'l260: loop {
																					v1207 = v46.wrapping_add((((v1203 as u64)).wrapping_mul(4u64)));
																					v1208 = (((v1207 as u64)) as *const u32).read_unaligned();
																					(((v1207 as u64)) as *mut u32).write_unaligned(v1204);
																					v1210 = v1204.wrapping_add(v1208);
																					if v132 {
																						v1223 = v1203.wrapping_add(1u32);
																						if v132 {
																							if ((v1223 < v299)) {
																								(v1203, v1204) = (v1223, v1210);
																								continue 'l260;
																							} else {
																								v1212 = v1210;
																								break 'b254;
																							}
																						} else {
																							v1212 = v1210;
																							break 'b254;
																						}
																					} else {
																						v1212 = v1210;
																						break 'b254;
																					}
																				}
																			} else {
																				v1212 = 0u32;
																				break 'b254;
																			}
																		} else {
																			v1212 = 0u32;
																			break 'b254;
																		}
																	}
																	(((v46.wrapping_add((((v299 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1212);
																	break 'b237;
																} else {
																	break 'b237;
																}
															}
															v1187 = fla(cx.fp as u64 + 55040, 8);
															v1191 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v298, 4);
															v1192 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
															{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v1191, v1192), v1068), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1196 = fla(cx.fp as u64 + 55044, 8);
															v1200 = (((v46.wrapping_add((((v299 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words2(iota(0)); stjf_u32(splat(v1200 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b251;
														}
													}
													v1153 = fla(cx.fp as u64 + 55040, 8);
													v1154 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v12, 8);
													break 'b183;
												}
											}
										}
									}
									'b205: {
										v1104 = fla(cx.fp as u64 + 56320, 8);
										v1105 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 56320), iota(0), 8), &v12, 8);
										cpy(at((cx.fp as u64 + 51456), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v12, 8);
										v1109 = any(&v1066);
										if v1109 {
											v1231 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v1234 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1030 as u32), v1231)));
											{ let i = words2(v1234); stj_u64(v1066, v1047, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b205;
										} else {
											break 'b205;
										}
									}
									v1240 = fla(cx.fp as u64 + 51460, 8);
									v1241 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v1242 = (((cx.fp as u64 + 51460).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
									v1243 = v1030.wrapping_add(v1242);
									v1245 = v1029.wrapping_add(v102);
									(v1029, v1030) = (v1245, v1243);
									continue 'l128;
								} else {
									if v132 {
										v1247 = v180.wrapping_add(320u64);
										(((v1247 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1030)) as u64)));
										v1252 = v180.wrapping_add(328u64);
										(((v1252 as u64)) as *mut u64).write_unaligned(((v1030 as u64)));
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

/// `clif_f17_side`, called.
#[inline(never)]
pub(super) unsafe fn ib914a6da2e449389(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v85: R<4>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v35 = lda_u32(add64(a1, splat64((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v37 = add_r(v35, splat(8u32.wrapping_mul(a3) as u32));
			v38 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v37, splat(0u32 as u32), 4u32);
			v39 = lo::<2, 4>(v38);
			v40 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v37, splat(4u32 as u32), 4u32);
			v41 = lo::<2, 4>(v40);
			v43 = mul_r(splat(4u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-10)))));
			v44 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v39, v43, 4u32);
			v45 = lo::<2, 4>(v44);
			v47 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v39, add_r(v43, splat(4u32 as u32)), 4u32);
			v48 = lo::<2, 4>(v47);
			(v54, v55, v56) = (v1, v45, v48);
			'l3: loop {
				'b9: {
					v57 = any(&v54);
					if v57 {
						v65 = clt_r(v55, v56);
						v66 = and_r(v54, v65);
						v67 = any(&v66);
						if v67 {
							v71 = R(core::array::from_fn(|r| vshlq_u32(add_r(v55, v56).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
							v73 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v66, a0, v41, mul_r(splat(8u32 as u32), v71), 4u32);
							v76 = clt_r((lo::<2, 4>(v73)), a4);
							v77 = and_r(v66, v76);
							v78 = bic_r(v66, v76);
							v80 = bsl_r(v77, add_r(v71, splat(1u32 as u32)), v55);
							v81 = bsl_r(v78, v71, v56);
							(v54, v55, v56) = (v66, v80, v81);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v59 = clt_r(v55, v48);
					v60 = v59;
					v61 = and_r(v1, v60);
					v62 = any(&v61);
					if v62 {
						v85 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v61, a0, v41, mul_r(splat(8u32 as u32), v55), 4u32);
						v88 = bsl_r(v61, ceq_r((lo::<2, 4>(v85)), a4), v59);
						v91 = v88;
						break 'b12;
					} else {
						v91 = v59;
						break 'b12;
					}
				}
				'b15: {
					v92 = v91;
					v93 = and_r(v1, v92);
					v94 = any(&v93);
					if v94 {
						v98 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v93, a0, v41, add_r(mul_r(splat(8u32 as u32), v55), splat(4u32 as u32)), 4u32);
						v99 = lo::<2, 4>(v98);
						(v102, v103) = (v93, v99);
						break 'b15;
					} else {
						(v102, v103) = (v7, splat(v14 as u32));
						break 'b15;
					}
				}
				v104 = bic_r(v1, v102);
				v105 = bsl_r(v104, splat(0u32 as u32), v103);
				v52 = v105;
				break 'b4;
			}
		} else {
			v50 = ica427ff53e3d8554(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4);
			v52 = v50;
			break 'b4;
		}
	}
	return v52;
}

/// `clif_f16_end`, called.
pub(super) unsafe fn ib93351169ccad0ab(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v8 = if2a839fc88912c91(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i8043bf141f538503(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `po_added`, called.
pub(super) unsafe fn ib9460a7fe8cb13d3(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = lda_u64(a0, v2);
				v17 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v16, 65536u64);
				v19 = lda_u64(add64(a0, splat64(16u64 as u64)), v2);
				v20 = add64(v17, v19);
				v22 = lt64(v20, v17);
				v23 = bic_r(v2, v22);
				v24 = bsl_w(v23, v20, splat64(18446744073709551615u64 as u64));
				v25 = ge64(splat64(4294967295u64 as u64), a2);
				v28 = and_r(v25, ge64(splat64(4294967295u64 as u64), v24));
				v29 = and_r(v2, v28);
				v31 = shr64(mul64(a2, v24), (16u64 as u32) % 64);
				v32 = bic_r(v2, v29);
				v33 = any(&v32);
				if v33 {
					v40 = ge64(a2, v24);
					v41 = bic_r(v32, v40);
					v42 = bsl_w(v41, v24, a2);
					v43 = bsl_w(v41, a2, v24);
					v45 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v32, shr64(v42, (16u64 as u32) % 64), v43);
					v46 = bsl_w(v32, v45, v31);
					v49 = v46;
					break 'b6;
				} else {
					v49 = v31;
					break 'b6;
				}
			}
			v50 = add64(a1, v49);
			v52 = lt64(v50, a1);
			v53 = bic_r(v2, v52);
			v54 = bsl_w(v53, v50, splat64(18446744073709551615u64 as u64));
			v56 = lda_u64(add64(a0, splat64(32u64 as u64)), v2);
			v57 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v56, 65536u64);
			v58 = add64(v54, v57);
			v60 = lt64(v58, v54);
			v61 = bic_r(v2, v60);
			v62 = bsl_w(v61, v58, splat64(18446744073709551615u64 as u64));
			v37 = v62;
			break 'b5;
		} else {
			v35 = if9acb157a3c7ef0b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1, a2);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `consolidate_open_items`'s chunk of every lane.
pub(super) unsafe fn ib95658c229b34104(cx: Cx) {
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
	i41e47babb54cdfab(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_map_holds`, called.
pub(super) unsafe fn ib9801a21783ce491(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v21: bool;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v79: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v91: bool;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v105: R<4>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v138: bool;
	let mut v120: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v151: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v166: R<2>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v21 = false;
		v24 = (l64(a0)[first(&v2)] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2)] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2)] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a5)[first(&v2)] as u64);
		v40 = eq64(a5, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = any(&v42);
		if v43 {
			'b7: {
				v46 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
				v49 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v50 = and_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					v57 = add64(a2, splat64(8u64 as u64));
					v58 = lda_u64(v57, v50);
					v59 = mul_r(splat(8u32 as u32), v46);
					v65 = lda_u32(add64(v58, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					v72 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v65), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					v73 = lda_u64(v57, v50);
					v79 = lda_u32(add64(v73, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					(v87, v88, v89, v90) = (v50, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), v10);
					'l6: loop {
						'b14: {
							v91 = any(&v87);
							if v91 {
								v100 = clt_r(v88, a6);
								v101 = and_r(v87, v100);
								v102 = any(&v101);
								if v102 {
									v105 = i27b38611dbea3e94(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v101, a0, a1, v65, v72, v79, v88);
									v109 = lda_u64(add64(a5, mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v101);
									v111 = ne64(v105, v109);
									v112 = and_r(v101, v111);
									v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v89);
									v114 = orr_r(v90, v112);
									v115 = bic_r(v101, v114);
									v116 = any(&v115);
									if v116 {
										v120 = bsl_r(v115, add_r(v88, splat(1u32 as u32)), v88);
										(v87, v88, v89, v90) = (v115, v120, v113, v114);
										continue 'l6;
									} else {
										(v93, v94) = (v114, v113);
										break 'b14;
									}
								} else {
									(v93, v94) = (v90, v89);
									break 'b14;
								}
							} else {
								(v93, v94) = (v90, v89);
								break 'b14;
							}
						}
						v95 = bic_r(v50, v93);
						v96 = bsl_r(v95, splat(if true { u32::MAX } else { 0 }), v94);
						v97 = orr_r(v93, v95);
						(v82, v83) = (v97, v96);
						break 'b7;
					}
				} else {
					(v82, v83) = (v10, splat(if v21 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v84 = bic_r(v2, v82);
			v85 = any(&v84);
			if v85 {
				v123 = lda_u64(a2, v84);
				v125 = lda_u32(add64(a2, splat64(24u64 as u64)), v84);
				v130 = lda_u32(add64(v123, mul64(cat_w(add_r(v125, a3), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v84);
				v131 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v84, a0, v130);
				(v134, v135, v136, v137) = (v84, splat(0u32 as u32), v83, v82);
				'l15: loop {
					'b22: {
						v138 = any(&v134);
						if v138 {
							v146 = clt_r(v135, a6);
							v147 = and_r(v134, v146);
							v148 = any(&v147);
							if v148 {
								v151 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v147, v131, v46, v135);
								v155 = lda_u64(add64(a5, mul64(cat_w(v135, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v147);
								v157 = ne64(v151, v155);
								v158 = and_r(v147, v157);
								v159 = bsl_r(v158, splat(if false { u32::MAX } else { 0 }), v136);
								v160 = orr_r(v137, v158);
								v161 = bic_r(v147, v160);
								v162 = any(&v161);
								if v162 {
									v166 = bsl_r(v161, add_r(v135, splat(1u32 as u32)), v135);
									(v134, v135, v136, v137) = (v161, v166, v159, v160);
									continue 'l15;
								} else {
									(v140, v141) = (v160, v159);
									break 'b22;
								}
							} else {
								(v140, v141) = (v137, v136);
								break 'b22;
							}
						} else {
							(v140, v141) = (v137, v136);
							break 'b22;
						}
					}
					v142 = bic_r(v84, v140);
					v143 = bsl_r(v142, splat(if true { u32::MAX } else { 0 }), v141);
					v55 = v143;
					break 'b5;
				}
			} else {
				v55 = v83;
				break 'b5;
			}
		} else {
			v53 = i091f8dd3b2efd89a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v24, v28, v33, a3, a4, v38, a6);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `own_row`, called.
pub(super) unsafe fn ib98618b94c64e978(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v66: bool;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v98: i64;
	let mut v100: R<2>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v91: R<2>;
	let mut v133: bool;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v135: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v203: bool;
	let mut v160: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v205: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v221: R<2>;
	let mut v223: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v232: R<2>;
	let mut v239: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v246: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v254: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v195: R<2>;
	let mut v269: R<2>;
	'b5: {
		v8 = k;
		v20 = (l64(a0)[first(&v8)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v8, v22);
		v24 = (l64(a1)[first(&v8)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = add64(a1, splat64(48u64 as u64));
			v32 = lda_u32(v31, v8);
			v33 = add64(a1, splat64(44u64 as u64));
			v34 = lda_u32(v33, v8);
			v36 = ceq_r(v32, v34);
			v37 = and_r(v8, v36);
			v38 = bic_r(v8, v37);
			v39 = any(&v38);
			if v39 {
				'b9: {
					v45 = lda_u64(a1, v38);
					v47 = lda_u32(add64(v45, splat64(36u64 as u64)), v38);
					v49 = ceq_r(v47, splat(0u32 as u32));
					v50 = and_r(v38, v49);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(v33, v50);
						(v62, v63, v64, v65) = (v50, v54, splat(4294967295u32 as u32), v37);
						'l8: loop {
							'b16: {
								v66 = any(&v62);
								if v66 {
									v74 = lda_u32(v31, v62);
									v76 = clt_r(v63, v74);
									v77 = and_r(v62, v76);
									v78 = any(&v77);
									if v78 {
										v81 = idc219a90de603938(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v77, a0, a1, v63, a2);
										v82 = v81;
										v83 = and_r(v77, v82);
										v84 = bsl_r(v83, v63, v64);
										v85 = orr_r(v65, v83);
										v86 = bic_r(v77, v85);
										v87 = any(&v86);
										if v87 {
											v91 = bsl_r(v86, add_r(v63, splat(1u32 as u32)), v63);
											(v62, v63, v64, v65) = (v86, v91, v84, v85);
											continue 'l8;
										} else {
											(v68, v69) = (v85, v84);
											break 'b16;
										}
									} else {
										(v68, v69) = (v65, v64);
										break 'b16;
									}
								} else {
									(v68, v69) = (v65, v64);
									break 'b16;
								}
							}
							v70 = bic_r(v50, v68);
							v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
							v72 = orr_r(v68, v70);
							(v57, v58) = (v72, v71);
							break 'b9;
						}
					} else {
						(v57, v58) = (v37, splat(4294967295u32 as u32));
						break 'b9;
					}
				}
				v59 = bic_r(v38, v57);
				v60 = any(&v59);
				if v60 {
					'b22: {
						v94 = lda_u64(a1, v59);
						v95 = lda_u64(a1, v59);
						v98 = (((112u32 & ((!7u32)))) as i64);
						v100 = lda_u32(add64(v95, splat64(112u64 as u64)), v59);
						v106 = add64(v94, cat_w((lo::<2, 4>(add64(splat64(v98 as u64), mul64(sx64(v100), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
						v108 = lda_u32(add64(v106, splat64(0u64 as u64)), v59);
						v110 = lda_u32(add64(v106, splat64(4u64 as u64)), v59);
						v112 = cne_r(v110, splat(0u32 as u32));
						v113 = and_r(v59, v112);
						v114 = any(&v113);
						if v114 {
							v118 = lda_u16(add64(v106, splat64(8u64 as u64)), v113);
							v119 = v118;
							v120 = i7146beddfb8011fb(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v113, a0, a2, v119);
							v121 = lda_u32(v33, v113);
							v122 = lda_u32(v31, v113);
							(v130, v131, v132) = (v113, v121, v122);
							'l21: loop {
								'b29: {
									v133 = any(&v130);
									if v133 {
										v138 = clt_r(v131, v132);
										v139 = and_r(v130, v138);
										v140 = any(&v139);
										if v140 {
											v144 = R(core::array::from_fn(|r| vshlq_u32(add_r(v131, v132).0[r], vdupq_n_s32(-1))));
											v145 = idaec5f4dc577cf04(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v139, a1, v144, v119);
											v147 = lt64s(v145, v120);
											v148 = and_r(v139, v147);
											v149 = bic_r(v139, v147);
											v151 = bsl_r(v148, add_r(v144, splat(1u32 as u32)), v131);
											v152 = bsl_r(v149, v144, v132);
											v153 = bic_r(v139, v57);
											(v130, v131, v132) = (v153, v151, v152);
											continue 'l21;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v135 = bic_r(v113, v57);
								(v156, v157, v158, v159) = (v135, v131, v58, v57);
								'l31: loop {
									'b41: {
										v160 = any(&v156);
										if v160 {
											'b45: {
												v168 = lda_u32(v31, v156);
												v169 = clt_r(v157, v168);
												v170 = v169;
												v171 = and_r(v156, v170);
												v172 = any(&v171);
												if v172 {
													v175 = idaec5f4dc577cf04(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v171, a1, v157, v119);
													v177 = bsl_r(v171, eq64(v175, v120), v169);
													v180 = v177;
													break 'b45;
												} else {
													v180 = v169;
													break 'b45;
												}
											}
											v181 = v180;
											v182 = and_r(v156, v181);
											v183 = any(&v182);
											if v183 {
												v185 = idc219a90de603938(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v182, a0, a1, v157, a2);
												v186 = v185;
												v187 = and_r(v182, v186);
												v188 = bsl_r(v187, v157, v158);
												v189 = orr_r(v159, v187);
												v190 = bic_r(v182, v189);
												v191 = any(&v190);
												if v191 {
													v195 = bsl_r(v190, add_r(v157, splat(1u32 as u32)), v157);
													(v156, v157, v158, v159) = (v190, v195, v188, v189);
													continue 'l31;
												} else {
													(v162, v163) = (v189, v188);
													break 'b41;
												}
											} else {
												(v162, v163) = (v159, v158);
												break 'b41;
											}
										} else {
											(v162, v163) = (v159, v158);
											break 'b41;
										}
									}
									v164 = bic_r(v135, v162);
									v165 = bsl_r(v164, splat(4294967295u32 as u32), v163);
									v166 = orr_r(v162, v164);
									(v125, v126) = (v166, v165);
									break 'b22;
								}
							}
						} else {
							(v125, v126) = (v57, v58);
							break 'b22;
						}
					}
					v127 = bic_r(v59, v125);
					v128 = any(&v127);
					if v128 {
						(v200, v201, v202) = (v127, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
						'l30: loop {
							'b38: {
								v203 = any(&v200);
								if v203 {
									v211 = clt_r(v201, v108);
									v212 = and_r(v200, v211);
									v213 = any(&v212);
									if v213 {
										v216 = lda_u64(a1, v212);
										v217 = add64(v106, splat64(8u64 as u64));
										v221 = lda_u16(add64(v217, cat_w(mul_r(splat(2u32 as u32), v201), R([vdupq_n_u32(0); 2]))), v212);
										v223 = i7146beddfb8011fb(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v212, a0, a2, v221);
										v225 = ie813978ce3be84b1(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v212, v216, 0u32, v202, v223);
										v226 = bsl_w(v212, v225, v202);
										v227 = bic_r(v212, v125);
										v228 = any(&v227);
										if v228 {
											v232 = bsl_r(v227, add_r(v201, splat(1u32 as u32)), v201);
											(v200, v201, v202) = (v227, v232, v226);
											continue 'l30;
										} else {
											v205 = v226;
											break 'b38;
										}
									} else {
										v205 = v202;
										break 'b38;
									}
								} else {
									v205 = v202;
									break 'b38;
								}
							}
							v206 = lda_u64(a1, v127);
							v207 = i60f67929296d798f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v127, v206, 0u32, 0u32, v205);
							v208 = v207;
							(v235, v236, v237, v238) = (v127, splat(0u32 as u32), v126, v125);
							'l44: loop {
								'b52: {
									v239 = any(&v235);
									if v239 {
										v246 = v208;
										v249 = clt_r(v236, (lo::<2, 4>(v246)));
										v250 = and_r(v235, v249);
										v251 = any(&v250);
										if v251 {
											v254 = lda_u64(a1, v250);
											v258 = i040184fdfe0521db(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v250, v254, 0u32, splat(0u32 as u32), add_r((lo::<2, 4>(shr64(v246, (32u64 as u32) % 64))), v236));
											v259 = idc219a90de603938(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v250, a0, a1, v258, a2);
											v260 = v259;
											v261 = and_r(v250, v260);
											v262 = bsl_r(v261, v258, v237);
											v263 = orr_r(v238, v261);
											v264 = bic_r(v250, v263);
											v265 = any(&v264);
											if v265 {
												v269 = bsl_r(v264, add_r(v236, splat(1u32 as u32)), v236);
												(v235, v236, v237, v238) = (v264, v269, v262, v263);
												continue 'l44;
											} else {
												(v241, v242) = (v263, v262);
												break 'b52;
											}
										} else {
											(v241, v242) = (v238, v237);
											break 'b52;
										}
									} else {
										(v241, v242) = (v238, v237);
										break 'b52;
									}
								}
								v243 = bic_r(v127, v241);
								v244 = bsl_r(v243, splat(4294967295u32 as u32), v242);
								v43 = v244;
								break 'b5;
							}
						}
					} else {
						v43 = v126;
						break 'b5;
					}
				} else {
					v43 = v58;
					break 'b5;
				}
			} else {
				v43 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v41 = i52c486e0a8dca18c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v20, v24, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `clif_f16_side`, called.
pub(super) unsafe fn ib9f6777da68c0b2a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v47: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v94: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v162: R<2>;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v166: R<2>;
	let mut v169: u64;
	let mut v176: u64;
	let mut v174: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v38 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, v37, 4u32);
		v39 = lo::<2, 4>(v38);
		v41 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, add_r(v37, splat(4u32 as u32)), 4u32);
		v42 = lo::<2, 4>(v41);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = sub_r(splat(v47.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v37);
		v52 = clt_r(splat(4u32 as u32), v50);
		v53 = bic_r(v5, v52);
		v54 = bsl_r(v53, v50, splat(4u32 as u32));
		v56 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v58 = ceq_r(v56, splat(0u32 as u32));
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			v64 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v66 = clt_r(v64, v42);
			v67 = bic_r(v59, v66);
			v69 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v59, a0, v29, bsl_r(v67, v42, v64), 2u32);
			v71 = bsl_r(v59, (lo::<2, 4>(v69)), splat(0u32 as u32));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v76 = add_r(v39, mul_r(splat(2u32 as u32), v56));
	v78 = clt_r(v76, v42);
	v79 = bic_r(v5, v78);
	v81 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v79, v42, v76), 2u32);
	v82 = lo::<2, 4>(v81);
	v84 = add_r(v39, mul_r(splat(2u32 as u32), v54));
	v87 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
	(v89, v90, v91) = (v5, v74, v74);
	'l4: loop {
		'b9: {
			v92 = any(&v89);
			if v92 {
				v124 = clt_r(v90, v82);
				v125 = and_r(v89, v124);
				v126 = any(&v125);
				if v126 {
					v129 = add_r(v84, v90);
					v131 = clt_r(v129, v42);
					v132 = bic_r(v125, v131);
					v134 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v125, splat64(a0 as u64), splat(v29 as u32), bsl_r(v132, v42, v129), 8u32);
					v135 = orr_r(v134, splat64(9259542123273814144u64 as u64));
					v138 = sub64(v135, and_r(v87, splat64(((!9259542123273814144u64)) as u64)));
					v140 = and_r(mvn_r(v134), v87);
					v142 = mvn_r(eor_r(v134, v87));
					v146 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v140, and_r(v142, mvn_r(v138))));
					v147 = sub_r(v82, v90);
					v149 = cge_r(v147, splat(8u32 as u32));
					v150 = bic_r(v125, v149);
					v158 = bsl_w(v150, and_r(v146, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v147), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v146);
					v159 = { let w0 = l64(v158); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v162 = bsl_r(v125, add_r(v91, (lo::<2, 4>(v159))), v91);
					if v126 {
						v166 = bsl_r(v125, add_r(v90, splat(8u32 as u32)), v90);
						(v89, v90, v91) = (v125, v166, v162);
						continue 'l4;
					} else {
						v94 = v162;
						break 'b9;
					}
				} else {
					v94 = v91;
					break 'b9;
				}
			} else {
				v94 = v91;
				break 'b9;
			}
		}
		'b14: {
			v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v106 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v54, splat(1u32 as u32))));
			v108 = clt_r(v106, v42);
			v109 = bic_r(v5, v108);
			v111 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v109, v42, v106), 2u32);
			v113 = add_r(v84, (lo::<2, 4>(v111)));
			v115 = add_r(v113, mul_r(v94, splat(v103 as u32)));
			v117 = clt_r(v115, v42);
			v118 = bic_r(v5, v117);
			v120 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v118, v42, v115), 8u32);
			if ((v103 >= 8u32)) {
				v169 = (!0u64);
				v176 = v169;
				break 'b14;
			} else {
				v174 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v176 = v174;
				break 'b14;
			}
		}
		return and_r(v120, splat64(v176 as u64));
	}
}

/// `consolidate_pscan_items`'s chunk of every lane.
pub(super) unsafe fn iba5356a31b18e3ad(cx: Cx) {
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
	ice8dab42b8d68daa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

