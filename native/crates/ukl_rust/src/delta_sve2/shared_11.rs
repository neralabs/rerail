//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i20c1fdcfe396fcf8(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v25: R<2>;
	let mut v67: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: bool;
	let mut v123: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: R<2>;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v188: R<2>;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v193: R<2>;
	let mut v209: u32;
	let mut v210: bool;
	let mut v194: u32;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v213: bool;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v232: u64;
	let mut v233: bool;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v225: u32;
	let mut v245: u32;
	let mut v246: u64;
	let mut v248: u32;
	let mut v249: bool;
	let mut v253: u32;
	let mut v254: bool;
	let mut v257: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v264: R<2>;
	let mut v268: R<2>;
	let mut v269: u32;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v273: u32;
	let mut v275: u32;
	let mut v281: u32;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v297: R<2>;
	let mut v302: u32;
	let mut v303: u64;
	let mut v305: u32;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v330: R<2>;
	let mut v331: u32;
	let mut v332: R<2>;
	let mut v779: u32;
	let mut v780: R<4>;
	let mut v782: R<4>;
	let mut v315: u32;
	let mut v317: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v333: bool;
	let mut v786: R<2>;
	let mut v787: u32;
	let mut v788: R<2>;
	let mut v320: u32;
	let mut v341: u32;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v335: R<2>;
	let mut v789: bool;
	let mut v940: R<2>;
	let mut v941: u32;
	let mut v942: R<2>;
	let mut v348: u32;
	let mut v354: u32;
	let mut v355: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: bool;
	let mut v791: R<2>;
	let mut v943: bool;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v805: u32;
	let mut v806: bool;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: bool;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: bool;
	let mut v945: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v423: bool;
	let mut v809: u32;
	let mut v816: u32;
	let mut v819: R<2>;
	let mut v822: R<2>;
	let mut v843: u32;
	let mut v844: u64;
	let mut v845: u32;
	let mut v846: u32;
	let mut v850: R<4>;
	let mut v953: u32;
	let mut v954: bool;
	let mut v369: u32;
	let mut v375: u32;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v854: R<2>;
	let mut v855: u32;
	let mut v856: R<2>;
	let mut v857: R<4>;
	let mut v962: R<2>;
	let mut v958: bool;
	let mut v960: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v425: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v431: u32;
	let mut v433: u32;
	let mut v434: u32;
	let mut v448: R<2>;
	let mut v449: u32;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v827: u32;
	let mut v829: R<2>;
	let mut v832: R<2>;
	let mut v858: bool;
	let mut v930: u32;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v994: u32;
	let mut v995: R<4>;
	let mut v997: R<4>;
	let mut v390: u32;
	let mut v391: u64;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v399: R<2>;
	let mut v452: bool;
	let mut v833: R<2>;
	let mut v834: bool;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: bool;
	let mut v970: u32;
	let mut v976: u64;
	let mut v980: R<2>;
	let mut v983: R<2>;
	let mut v1001: R<2>;
	let mut v1002: u32;
	let mut v1003: R<2>;
	let mut v403: u64;
	let mut v405: u64;
	let mut v408: u32;
	let mut v409: R<2>;
	let mut v412: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v836: u32;
	let mut v866: u32;
	let mut v867: bool;
	let mut v984: R<2>;
	let mut v985: bool;
	let mut v1004: bool;
	let mut v1211: u64;
	let mut v1212: u64;
	let mut v414: R<2>;
	let mut v416: u32;
	let mut v464: u32;
	let mut v466: u32;
	let mut v471: u32;
	let mut v475: u32;
	let mut v478: R<2>;
	let mut v479: u32;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v456: bool;
	let mut v883: R<2>;
	let mut v871: u32;
	let mut v878: u32;
	let mut v881: R<2>;
	let mut v987: u32;
	let mut v1015: R<2>;
	let mut v1016: R<2>;
	let mut v1017: bool;
	let mut v1006: R<2>;
	let mut v482: bool;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: bool;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: bool;
	let mut v1020: u32;
	let mut v1021: bool;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1012: bool;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v566: R<2>;
	let mut v569: R<2>;
	let mut v572: R<2>;
	let mut v888: u32;
	let mut v890: R<2>;
	let mut v893: R<2>;
	let mut v1024: bool;
	let mut v1026: R<2>;
	let mut v1029: R<2>;
	let mut v1081: u32;
	let mut v1082: u64;
	let mut v1083: u32;
	let mut v1084: u32;
	let mut v1088: R<4>;
	let mut v495: u32;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: bool;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1034: R<2>;
	let mut v1035: bool;
	let mut v1092: R<2>;
	let mut v1093: u32;
	let mut v1094: R<2>;
	let mut v1095: R<4>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v500: bool;
	let mut v556: u32;
	let mut v577: u64;
	let mut v578: bool;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: bool;
	let mut v913: R<2>;
	let mut v914: R<4>;
	let mut v1037: u32;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: bool;
	let mut v1044: R<2>;
	let mut v1096: bool;
	let mut v1203: u32;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v582: R<2>;
	let mut v918: u32;
	let mut v920: R<2>;
	let mut v921: u32;
	let mut v924: R<4>;
	let mut v915: R<2>;
	let mut v916: bool;
	let mut v1048: u32;
	let mut v1050: u32;
	let mut v1057: u32;
	let mut v1058: u32;
	let mut v1062: u32;
	let mut v1063: bool;
	let mut v1045: R<2>;
	let mut v1046: bool;
	let mut v1099: R<2>;
	let mut v1100: R<2>;
	let mut v1101: bool;
	let mut v553: u32;
	let mut v516: u32;
	let mut v517: u64;
	let mut v519: u32;
	let mut v585: u32;
	let mut v586: u64;
	let mut v589: R<2>;
	let mut v590: u32;
	let mut v927: u32;
	let mut v1068: u32;
	let mut v1074: u32;
	let mut v1104: u32;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v1108: R<2>;
	let mut v1109: bool;
	let mut v524: u32;
	let mut v527: u32;
	let mut v591: bool;
	let mut v1070: u32;
	let mut v1072: R<2>;
	let mut v1112: u32;
	let mut v1114: u32;
	let mut v1121: u32;
	let mut v1122: u32;
	let mut v1126: u32;
	let mut v1127: bool;
	let mut v1130: u32;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v1137: u32;
	let mut v1132: u32;
	let mut v531: bool;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v617: R<2>;
	let mut v618: u32;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v1139: u32;
	let mut v1142: u32;
	let mut v1148: u64;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1155: R<2>;
	let mut v1158: R<4>;
	let mut v1161: R<2>;
	let mut v1162: R<4>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v614: u32;
	let mut v621: bool;
	let mut v1163: R<2>;
	let mut v1164: bool;
	let mut v1166: u32;
	let mut v1167: bool;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v539: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v1200: u32;
	let mut v1174: R<2>;
	let mut v1171: bool;
	let mut v1172: R<2>;
	let mut v630: u32;
	let mut v632: u32;
	let mut v637: u32;
	let mut v641: u32;
	let mut v644: R<2>;
	let mut v645: u32;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1179: bool;
	let mut v648: bool;
	let mut v1182: u32;
	let mut v1188: u64;
	let mut v1192: R<2>;
	let mut v1193: R<2>;
	let mut v1195: R<2>;
	let mut v1197: R<4>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v661: u32;
	let mut v652: R<2>;
	let mut v653: bool;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v666: bool;
	let mut v770: u32;
	let mut v673: R<2>;
	let mut v674: bool;
	let mut v767: u32;
	let mut v676: u32;
	let mut v677: u32;
	let mut v679: R<2>;
	let mut v684: u32;
	let mut v685: u64;
	let mut v687: u32;
	let mut v692: u32;
	let mut v695: u32;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: bool;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v706: R<2>;
	let mut v708: R<4>;
	let mut v711: R<2>;
	let mut v715: R<2>;
	let mut v719: R<2>;
	let mut v721: R<4>;
	let mut v738: R<2>;
	let mut v739: u32;
	let mut v740: bool;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: bool;
	let mut v755: u32;
	let mut v756: R<2>;
	let mut v760: R<2>;
	let mut v761: bool;
	let mut v745: R<2>;
	let mut v747: R<2>;
	let mut v764: u32;
	v25 = k;
	v67 = 0u32;
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (fp as u64).wrapping_add(7936);
	v89 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(32256), v25);
	v91 = (fp as u64).wrapping_add(49152);
	core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 176);
	core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v94 = ia215259217eebe44(cx, fp.wrapping_add(32256), v25, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = i6506bd37c82c5674(cx, fp.wrapping_add(32256), v25, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v86) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v114 = v113.wrapping_add(360u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = (v115 != 0u32);
			if v116 {
				v123 = v116;
				break 'b5;
			} else {
				v120 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v121 = (v120 != 0u32);
				v123 = v121;
				break 'b5;
			}
		}
		if v123 {
			return ;
		} else {
			v128 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(8u32) as u32), a28);
			v133 = (((v112.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v135 = cge_r(v128, splat(v133 as u32));
			v136 = and_r(v25, v135);
			v137 = bic_r(v25, v136);
			v138 = any(&v137);
			if v138 {
				v141 = cne_r(v128, splat(0u32 as u32));
				v142 = and_r(v137, v141);
				v143 = orr_r(v136, v142);
				v144 = bic_r(v137, v143);
				v145 = any(&v144);
				if v145 {
					v149 = (((v102.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v150 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v144, v88, v149);
					v152 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v144, v88, v152);
					v155 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v156 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v144, v88, v155);
					v158 = (((v102.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v159 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v144, v88, v158);
					v161 = (((v102.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v162 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v144, v88, v161);
					v164 = (((v102.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v165 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v144, v88, v164);
					v166 = (((v105 as u64)) as *const u32).read_unaligned();
					v168 = (((v105.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v170 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v171 = (fp as u64).wrapping_add(22528);
					v172 = v102.wrapping_add(56u64);
					v173 = (((v172 as u64)) as *const u32).read_unaligned();
					v174 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v144, v88, v173);
					v175 = v102.wrapping_add(60u64);
					v176 = (((v175 as u64)) as *const u32).read_unaligned();
					v177 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v144, v88, v176);
					v179 = (((v102.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v180 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v144, v88, v179);
					v181 = (fp as u64).wrapping_add(24320);
					i2eaf1d84988a9335(cx, fp.wrapping_add(32256), v144, v102, v174, v177, 5u32, v168, 2u32, v180);
					v183 = (fp as u64).wrapping_add(35840);
					core::ptr::copy((v183 as u64) as *const u8, (v181 as u64) as *mut u8, 56);
					core::ptr::copy((v181 as u64) as *const u8, (v171 as u64) as *mut u8, 56);
					(v188, v189, v190) = (v144, 0u32, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v191 = any(&v188);
							if v191 {
								v204 = splat(if ((v189 < v170)) { u32::MAX } else { 0 });
								v205 = and_r(v188, v204);
								v206 = any(&v205);
								if v206 {
									'b22: {
										v209 = i545deb5c9eb2c121(cx, fp.wrapping_add(32256), v205, v150, v159, v162, v189, v166, v168);
										v210 = (v209 != 4294967295u32);
										if v210 {
											v213 = i21b6a0f7ec106ab9(cx, fp.wrapping_add(32256), v205, v150, v159, v162, v189, v166);
											v214 = bsl_r(v205, splat(if v213 { u32::MAX } else { 0 }), splat(if v210 { u32::MAX } else { 0 }));
											v217 = v214;
											break 'b22;
										} else {
											v217 = splat(if v210 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									v218 = v217;
									v219 = and_r(v205, v218);
									v221 = bsl_r(v219, add_r(v190, splat(1u32 as u32)), v190);
									v222 = bic_r(v205, v143);
									v223 = any(&v222);
									if v223 {
										v225 = v189.wrapping_add(1u32);
										(v188, v189, v190) = (v222, v225, v221);
										continue 'l12;
									} else {
										v193 = v221;
										break 'b17;
									}
								} else {
									v193 = v190;
									break 'b17;
								}
							} else {
								v193 = v190;
								break 'b17;
							}
						}
						'b23: {
							v194 = (((v172 as u64)) as *const u32).read_unaligned();
							v195 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v144, v88, v194);
							v197 = (((v195.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v198 = cgt_r(v193, splat(0u32 as u32));
							v199 = v198;
							v200 = and_r(v144, v199);
							v201 = any(&v200);
							if v201 {
								v232 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v197 as u32), v193))), R([vdupq_n_u32(0); 2])))[first(&v200) & 7] as u64);
								v233 = if537d84ca135c3d2(cx, fp.wrapping_add(32256), v200, v113, 14u32, v232);
								v235 = bsl_r(v200, splat(if ((!v233)) { u32::MAX } else { 0 }), v198);
								v238 = v235;
								break 'b23;
							} else {
								v238 = v198;
								break 'b23;
							}
						}
						v239 = v238;
						v240 = and_r(v144, v239);
						v241 = orr_r(v143, v240);
						v242 = bic_r(v144, v241);
						v243 = any(&v242);
						if v243 {
							'b30: {
								v245 = (((v172 as u64)) as *const u32).read_unaligned();
								v246 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v242, v88, v245);
								v248 = (((v246.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v249 = (v248 != 0u32);
								if v249 {
									v253 = (((v246.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v254 = (v253 == 0u32);
									v257 = v254;
									break 'b30;
								} else {
									v257 = v249;
									break 'b30;
								}
							}
							'b35: {
								v258 = splat(if v257 { u32::MAX } else { 0 });
								v259 = and_r(v242, v258);
								v260 = any(&v259);
								if v260 {
									'b37: {
										if v260 {
											(v268, v269, v270, v271) = (v259, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
											'l36: loop {
												'b48: {
													v273 = v168.wrapping_mul(8u32).wrapping_add(v269);
													v275 = (((base_on(&v268, (v159.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
													v281 = (((base_on(&v268, (v159.wrapping_add(((v275.wrapping_add(128u32.wrapping_mul(v273)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v284 = splat(if ((!((v281 != 0u32)))) { u32::MAX } else { 0 });
													v285 = and_r(v268, v284);
													v286 = bic_r(v268, v285);
													v287 = bic_r(v286, v241);
													v288 = any(&v287);
													if v288 {
														v297 = bsl_r(v287, splat(if true { u32::MAX } else { 0 }), v270);
														v302 = (((v102.wrapping_add((((5u32.wrapping_add(v269) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v303 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v287, v88, v302);
														v305 = (((v303.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														if ((v305 == 810440018u32)) {
															v315 = (((v303.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v317 = bsl_r(v287, add_r(v271, splat(v315 as u32)), v271);
															(v309, v310) = (v297, v317);
															break 'b48;
														} else {
															(v309, v310) = (v297, v271);
															break 'b48;
														}
													} else {
														(v309, v310) = (v270, v271);
														break 'b48;
													}
												}
												v311 = bic_r(v268, v241);
												v312 = any(&v311);
												if v312 {
													v320 = v269.wrapping_add(1u32);
													if v312 {
														if ((v320 < 8u32)) {
															(v268, v269, v270, v271) = (v311, v320, v309, v310);
															continue 'l36;
														} else {
															(v290, v291) = (v310, v309);
															break 'b37;
														}
													} else {
														(v290, v291) = (v310, v309);
														break 'b37;
													}
												} else {
													(v290, v291) = (v310, v309);
													break 'b37;
												}
											}
										} else {
											(v290, v291) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											break 'b37;
										}
									}
									v292 = bic_r(v259, v241);
									v293 = any(&v292);
									if v293 {
										(v330, v331, v332) = (v292, 0u32, v290);
										'l49: loop {
											'b63: {
												v333 = any(&v330);
												if v333 {
													v341 = (((v159.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v343 = splat(if ((v331 < v341)) { u32::MAX } else { 0 });
													v344 = and_r(v330, v343);
													v345 = any(&v344);
													if v345 {
														'b78: {
															v348 = 8u32.wrapping_mul(v331);
															v354 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v348.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v355 = (v354 != 4294967295u32);
															if v355 {
																v360 = bsl_r(v344, splat(if ((v354.checked_div(8u32).unwrap_or(0) == v168)) { u32::MAX } else { 0 }), splat(if v355 { u32::MAX } else { 0 }));
																v363 = v360;
																break 'b78;
															} else {
																v363 = splat(if v355 { u32::MAX } else { 0 });
																break 'b78;
															}
														}
														'b99: {
															v364 = v363;
															v365 = and_r(v344, v364);
															v366 = any(&v365);
															if v366 {
																v369 = (((v159.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v375 = (((v159.wrapping_add(((v369.wrapping_add(128u32.wrapping_mul(v354)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v377 = bsl_r(v365, splat(if ((v375 != 0u32)) { u32::MAX } else { 0 }), v363);
																v380 = v377;
																break 'b99;
															} else {
																v380 = v363;
																break 'b99;
															}
														}
														'b125: {
															v381 = v380;
															v382 = and_r(v344, v381);
															v383 = any(&v382);
															if v383 {
																'b138: {
																	v390 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v348.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v391 = (fp as u64).wrapping_add(32256);
																	core::ptr::copy((v88 as u64) as *const u8, (v391 as u64) as *mut u8, 176);
																	v394 = splat(if ((v390 == 4294967295u32)) { u32::MAX } else { 0 });
																	v395 = bic_r(v382, v394);
																	v396 = any(&v395);
																	if v396 {
																		v403 = (fp as u64).wrapping_add(38144);
																		i841100fc9a10d192(cx, fp.wrapping_add(41472), v395, v391, v390);
																		v405 = (fp as u64).wrapping_add(50176);
																		core::ptr::copy((v405 as u64) as *const u8, (v403 as u64) as *mut u8, 80);
																		v408 = (((v403.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v409 = bsl_r(v395, splat(v408 as u32), splat(0u32 as u32));
																		v412 = v409;
																		break 'b138;
																	} else {
																		v412 = splat(0u32 as u32);
																		break 'b138;
																	}
																}
																v414 = bsl_r(v382, add_r(v332, v412), v332);
																v399 = v414;
																break 'b125;
															} else {
																v399 = v332;
																break 'b125;
															}
														}
														v400 = bic_r(v344, v241);
														v401 = any(&v400);
														if v401 {
															v416 = v331.wrapping_add(1u32);
															(v330, v331, v332) = (v400, v416, v399);
															continue 'l49;
														} else {
															v335 = v399;
															break 'b63;
														}
													} else {
														v335 = v332;
														break 'b63;
													}
												} else {
													v335 = v332;
													break 'b63;
												}
											}
											v336 = v291;
											v337 = and_r(v292, v336);
											v338 = any(&v337);
											if v338 {
												(v421, v422) = (v337, splat(16u32 as u32));
												'l79: loop {
													'b102: {
														v423 = any(&v421);
														if v423 {
															v438 = clt_r(v422, mul_r(splat(2u32 as u32), v335));
															v439 = and_r(v421, v438);
															v440 = any(&v439);
															if v440 {
																v444 = bsl_r(v439, mul_r(v422, splat(2u32 as u32)), v422);
																v445 = bic_r(v439, v241);
																(v421, v422) = (v445, v444);
																continue 'l79;
															} else {
																break 'b102;
															}
														} else {
															break 'b102;
														}
													}
													v425 = bic_r(v337, v241);
													v427 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v422));
													v428 = add_r(v427, splat(4u32 as u32));
													v429 = add_r(v428, splat(160u32 as u32));
													v431 = (((base_on(&v425, (v150.wrapping_add(552u64) as u64)) as u64)) as *const u32).read_unaligned();
													v433 = (((base_on(&v425, (v150.wrapping_add(560u64) as u64)) as u64)) as *const u32).read_unaligned();
													v434 = v431.wrapping_add(v433);
													(v448, v449, v450, v451) = (v425, 0u32, splat(0u32 as u32), v429);
													'l113: loop {
														'b143: {
															v452 = any(&v448);
															if v452 {
																v459 = splat(if ((v449 < v434)) { u32::MAX } else { 0 });
																v460 = and_r(v448, v459);
																v461 = any(&v460);
																if v461 {
																	v464 = i8efb0b4f2d88b751(cx, fp.wrapping_add(32256), v460, v150, v449);
																	v466 = (((v150.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
																	v471 = (((v150.wrapping_add(((v466.wrapping_add(4u32.wrapping_mul(v464)) as u64))) as u64)) as *const u32).read_unaligned();
																	v475 = (((v150.wrapping_add(((v471.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v478, v479, v480, v481) = (v460, 1u32, v450, v451);
																	'l150: loop {
																		'b169: {
																			v482 = any(&v478);
																			if v482 {
																				v490 = splat(if ((v479 < v475)) { u32::MAX } else { 0 });
																				v491 = and_r(v478, v490);
																				v492 = any(&v491);
																				if v492 {
																					'b189: {
																						v495 = i29308f94e0a7e36a(cx, fp.wrapping_add(32256), v491, v150, v159, v168, v449, v479);
																						if ((v495 == 0u32)) {
																							(v505, v506) = (v480, v481);
																							break 'b189;
																						} else {
																							v500 = i5efd3b596af25aa3(cx, fp.wrapping_add(32256), v491, v150, v159, v168, v449, v479, v495);
																							if ((!v500)) {
																								(v505, v506) = (v480, v481);
																								break 'b189;
																							} else {
																								if v492 {
																									'b226: {
																										v516 = (((v102.wrapping_add((((5u32.wrapping_add(((v495.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v517 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v491, v88, v516);
																										v519 = (((v517.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v519 == 810440018u32)) {
																											v524 = (((v517.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v527 = v524;
																											break 'b226;
																										} else {
																											v527 = 0u32;
																											break 'b226;
																										}
																									}
																									(v529, v530) = (v491, splat(16u32 as u32));
																									'l232: loop {
																										'b249: {
																											v531 = any(&v529);
																											if v531 {
																												v543 = clt_r(v530, splat(2u32.wrapping_mul(v527) as u32));
																												v544 = and_r(v529, v543);
																												v545 = any(&v544);
																												if v545 {
																													v549 = bsl_r(v544, mul_r(v530, splat(2u32 as u32)), v530);
																													v550 = bic_r(v544, v241);
																													(v529, v530) = (v550, v549);
																													continue 'l232;
																												} else {
																													break 'b249;
																												}
																											} else {
																												break 'b249;
																											}
																										}
																										v533 = bic_r(v491, v241);
																										v535 = bsl_r(v533, add_r(v480, splat(1u32 as u32)), v480);
																										v539 = bsl_r(v533, add_r(v481, mul_r(splat(4u32 as u32), add_r(v530, splat(v527 as u32)))), v481);
																										(v505, v506) = (v535, v539);
																										break 'b189;
																									}
																								} else {
																									(v505, v506) = (v480, v481);
																									break 'b189;
																								}
																							}
																						}
																					}
																					v507 = bic_r(v491, v241);
																					v508 = any(&v507);
																					if v508 {
																						v553 = v479.wrapping_add(1u32);
																						(v478, v479, v480, v481) = (v507, v553, v505, v506);
																						continue 'l150;
																					} else {
																						(v484, v485) = (v505, v506);
																						break 'b169;
																					}
																				} else {
																					(v484, v485) = (v480, v481);
																					break 'b169;
																				}
																			} else {
																				(v484, v485) = (v480, v481);
																				break 'b169;
																			}
																		}
																		v486 = bic_r(v460, v241);
																		v487 = any(&v486);
																		if v487 {
																			v556 = v449.wrapping_add(1u32);
																			(v448, v449, v450, v451) = (v486, v556, v484, v485);
																			continue 'l113;
																		} else {
																			(v454, v455) = (v484, v485);
																			break 'b143;
																		}
																	}
																} else {
																	(v454, v455) = (v450, v451);
																	break 'b143;
																}
															} else {
																(v454, v455) = (v450, v451);
																break 'b143;
															}
														}
														v456 = any(&v425);
														if v456 {
															'b170: {
																v560 = cgt_r(v454, splat(8u32 as u32));
																v561 = and_r(v425, v560);
																v562 = any(&v561);
																if v562 {
																	{ let a = [(v246.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v561); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																	(((v114 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v569 = orr_r(v241, v561);
																	v572 = v569;
																	break 'b170;
																} else {
																	v572 = v241;
																	break 'b170;
																}
															}
															v573 = bic_r(v425, v572);
															v574 = any(&v573);
															if v574 {
																v577 = (l64(cat_w(v455, R([vdupq_n_u32(0); 2])))[first(&v573) & 7] as u64);
																v578 = if537d84ca135c3d2(cx, fp.wrapping_add(32256), v573, v113, 15u32, v577);
																if ((!v578)) {
																	v582 = orr_r(v572, v573);
																	v264 = v582;
																	break 'b35;
																} else {
																	if v574 {
																		v585 = (((v175 as u64)) as *const u32).read_unaligned();
																		v586 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v573, v88, v585);
																		(v589, v590) = (v573, 0u32);
																		'l222: loop {
																			'b235: {
																				v591 = any(&v589);
																				if v591 {
																					v600 = clt_r(splat(v590 as u32), v422);
																					v601 = and_r(v589, v600);
																					v602 = any(&v601);
																					if v602 {
																						(((v586.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v590)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						v610 = bic_r(v601, v572);
																						v611 = any(&v610);
																						if v611 {
																							v614 = v590.wrapping_add(1u32);
																							(v589, v590) = (v610, v614);
																							continue 'l222;
																						} else {
																							break 'b235;
																						}
																					} else {
																						break 'b235;
																					}
																				} else {
																					break 'b235;
																				}
																			}
																			(((v586.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v422)[last(&v573)] as u32));
																			stg_u32_o((0u64.wrapping_add((v586 as u64))) as *mut u8, v427, 1, v573, v454);
																			(v617, v618, v619, v620) = (v573, 0u32, splat(0u32 as u32), v429);
																			'l243: loop {
																				'b258: {
																					v621 = any(&v617);
																					if v621 {
																						v625 = splat(if ((v618 < v434)) { u32::MAX } else { 0 });
																						v626 = and_r(v617, v625);
																						v627 = any(&v626);
																						if v627 {
																							v630 = i8efb0b4f2d88b751(cx, fp.wrapping_add(32256), v626, v150, v618);
																							v632 = (((v150.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
																							v637 = (((v150.wrapping_add(((v632.wrapping_add(4u32.wrapping_mul(v630)) as u64))) as u64)) as *const u32).read_unaligned();
																							v641 = (((v150.wrapping_add(((v637.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v644, v645, v646, v647) = (v626, 1u32, v619, v620);
																							'l260: loop {
																								'b269: {
																									v648 = any(&v644);
																									if v648 {
																										v656 = splat(if ((v645 < v641)) { u32::MAX } else { 0 });
																										v657 = and_r(v644, v656);
																										v658 = any(&v657);
																										if v658 {
																											'b274: {
																												v661 = i29308f94e0a7e36a(cx, fp.wrapping_add(32256), v657, v150, v159, v168, v618, v645);
																												if ((v661 == 0u32)) {
																													(v671, v672) = (v646, v647);
																													break 'b274;
																												} else {
																													v666 = i5efd3b596af25aa3(cx, fp.wrapping_add(32256), v657, v150, v159, v168, v618, v645, v661);
																													if ((!v666)) {
																														(v671, v672) = (v646, v647);
																														break 'b274;
																													} else {
																														if v658 {
																															'b283: {
																																v676 = v661.wrapping_sub(1u32);
																																v677 = (v676 & 255u32);
																																v679 = add_r(v428, mul_r(splat(20u32 as u32), v646));
																																v684 = (((v102.wrapping_add((((5u32.wrapping_add(v677) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v685 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v657, v88, v684);
																																v687 = (((v685.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																if ((v687 == 810440018u32)) {
																																	v692 = (((v685.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v695 = v692;
																																	break 'b283;
																																} else {
																																	v695 = 0u32;
																																	break 'b283;
																																}
																															}
																															(v697, v698) = (v657, splat(16u32 as u32));
																															'l284: loop {
																																'b289: {
																																	v699 = any(&v697);
																																	if v699 {
																																		v728 = clt_r(v698, splat(2u32.wrapping_mul(v695) as u32));
																																		v729 = and_r(v697, v728);
																																		v730 = any(&v729);
																																		if v730 {
																																			v734 = bsl_r(v729, mul_r(v698, splat(2u32 as u32)), v698);
																																			v735 = bic_r(v729, v572);
																																			(v697, v698) = (v735, v734);
																																			continue 'l284;
																																		} else {
																																			break 'b289;
																																		}
																																	} else {
																																		break 'b289;
																																	}
																																}
																																v701 = bic_r(v657, v572);
																																v702 = add_r(v679, splat(0u32 as u32));
																																{ let i = words2(v702); stj_u32(v701, splat(v677 as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v706 = add_r(v679, splat(4u32 as u32));
																																v708 = add64(splat64(v586 as u64), cat_w(v706, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v706); stj_u32(v701, splat(v676.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v711 = add_r(v679, splat(8u32 as u32));
																																{ let i = words2(v711); stj_u32(v701, v698, |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v715 = add_r(v679, splat(12u32 as u32));
																																{ let i = words2(v715); stj_u32(v701, v647, |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v719 = add_r(v679, splat(16u32 as u32));
																																v721 = add64(splat64(v586 as u64), cat_w(v719, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v719); stj_u32(v701, add_r(v647, mul_r(splat(4u32 as u32), v698)), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v738, v739) = (v701, 0u32);
																																'l290: loop {
																																	'b295: {
																																		v740 = any(&v738);
																																		if v740 {
																																			v750 = clt_r(splat(v739 as u32), v698);
																																			v751 = and_r(v738, v750);
																																			v752 = any(&v751);
																																			if v752 {
																																				v755 = 4u32.wrapping_mul(v739);
																																				v756 = add_r(v647, splat(v755 as u32));
																																				{ let i = words2(v756); stj_u32(v751, splat(0u32 as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v760 = bic_r(v751, v572);
																																				v761 = any(&v760);
																																				if v761 {
																																					v764 = v739.wrapping_add(1u32);
																																					(v738, v739) = (v760, v764);
																																					continue 'l290;
																																				} else {
																																					break 'b295;
																																				}
																																			} else {
																																				break 'b295;
																																			}
																																		} else {
																																			break 'b295;
																																		}
																																	}
																																	v745 = bsl_r(v701, add_r(v647, mul_r(splat(4u32 as u32), add_r(v698, splat(v695 as u32)))), v647);
																																	v747 = bsl_r(v701, add_r(v646, splat(1u32 as u32)), v646);
																																	(v671, v672) = (v747, v745);
																																	break 'b274;
																																}
																															}
																														} else {
																															(v671, v672) = (v646, v647);
																															break 'b274;
																														}
																													}
																												}
																											}
																											v673 = bic_r(v657, v572);
																											v674 = any(&v673);
																											if v674 {
																												v767 = v645.wrapping_add(1u32);
																												(v644, v645, v646, v647) = (v673, v767, v671, v672);
																												continue 'l260;
																											} else {
																												(v650, v651) = (v671, v672);
																												break 'b269;
																											}
																										} else {
																											(v650, v651) = (v646, v647);
																											break 'b269;
																										}
																									} else {
																										(v650, v651) = (v646, v647);
																										break 'b269;
																									}
																								}
																								v652 = bic_r(v626, v572);
																								v653 = any(&v652);
																								if v653 {
																									v770 = v618.wrapping_add(1u32);
																									(v617, v618, v619, v620) = (v652, v770, v650, v651);
																									continue 'l243;
																								} else {
																									break 'b258;
																								}
																							}
																						} else {
																							break 'b258;
																						}
																					} else {
																						break 'b258;
																					}
																				}
																				if v574 {
																					(((v246.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v422)[last(&v573)] as u32));
																					v264 = v572;
																					break 'b35;
																				} else {
																					v264 = v572;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v264 = v572;
																		break 'b35;
																	}
																}
															} else {
																v264 = v572;
																break 'b35;
															}
														} else {
															v264 = v241;
															break 'b35;
														}
													}
												}
											} else {
												v264 = v241;
												break 'b35;
											}
										}
									} else {
										v264 = v241;
										break 'b35;
									}
								} else {
									v264 = v241;
									break 'b35;
								}
							}
							v265 = bic_r(v242, v264);
							v266 = any(&v265);
							if v266 {
								'b51: {
									if v266 {
										(v779, v780) = (0u32, splat64(0u64 as u64));
										'l50: loop {
											(v786, v787, v788) = (v265, 0u32, splat(0u32 as u32));
											'l56: loop {
												'b75: {
													v789 = any(&v786);
													if v789 {
														v800 = splat(if ((v787 < v170)) { u32::MAX } else { 0 });
														v801 = and_r(v786, v800);
														v802 = any(&v801);
														if v802 {
															'b91: {
																v805 = i4f85c91eef1acb01(cx, fp.wrapping_add(32256), v801, v88, v150, v153, v156, v159, v171, v162, v165, v787, v166, v168);
																v806 = (v805 != 4294967295u32);
																if v806 {
																	v809 = ie806e3d409b4df5a(cx, fp.wrapping_add(34304), v801, v150, v159, v162, v787, v166);
																	v816 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v809).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v819 = bsl_r(v801, splat(if ((v816.checked_rem(8u32).unwrap_or(0) == v779)) { u32::MAX } else { 0 }), splat(if v806 { u32::MAX } else { 0 }));
																	v822 = v819;
																	break 'b91;
																} else {
																	v822 = splat(if v806 { u32::MAX } else { 0 });
																	break 'b91;
																}
															}
															'b114: {
																v823 = v822;
																v824 = and_r(v801, v823);
																v825 = any(&v824);
																if v825 {
																	v827 = i8268bd0dc05c3dbe(cx, fp.wrapping_add(32256), v824, v165, v805);
																	v829 = bsl_r(v824, add_r(v788, splat(v827 as u32)), v788);
																	v832 = v829;
																	break 'b114;
																} else {
																	v832 = v788;
																	break 'b114;
																}
															}
															v833 = bic_r(v801, v264);
															v834 = any(&v833);
															if v834 {
																v836 = v787.wrapping_add(1u32);
																(v786, v787, v788) = (v833, v836, v832);
																continue 'l56;
															} else {
																v791 = v832;
																break 'b75;
															}
														} else {
															v791 = v788;
															break 'b75;
														}
													} else {
														v791 = v788;
														break 'b75;
													}
												}
												'b94: {
													v793 = ceq_r(v791, splat(0u32 as u32));
													v794 = and_r(v265, v793);
													v795 = bic_r(v265, v794);
													v796 = bic_r(v795, v264);
													v797 = any(&v796);
													if v797 {
														'b105: {
															v843 = (((v102.wrapping_add((((5u32.wrapping_add(v779) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v844 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v796, v88, v843);
															v845 = (words2(v791)[first(&v796) & 7] as u32);
															v846 = i74eaa523b97487ec(cx, fp.wrapping_add(32256), v796, v844, v845);
															if ((v846 == 4294967295u32)) {
																(v854, v855, v856, v857) = (v796, 0u32, splat(268435455u32 as u32), v780);
																break 'b105;
															} else {
																(v854, v855, v856, v857) = (v796, 0u32, splat(v846 as u32), v780);
																break 'b105;
															}
														}
														'l105: loop {
															v858 = any(&v854);
															if v858 {
																v861 = splat(if ((v855 < v170)) { u32::MAX } else { 0 });
																v862 = and_r(v854, v861);
																v863 = any(&v862);
																if v863 {
																	'b153: {
																		v866 = i4f85c91eef1acb01(cx, fp.wrapping_add(32256), v862, v88, v150, v153, v156, v159, v171, v162, v165, v855, v166, v168);
																		v867 = (v866 == 4294967295u32);
																		if v867 {
																			v883 = splat(if v867 { u32::MAX } else { 0 });
																			break 'b153;
																		} else {
																			v871 = ie806e3d409b4df5a(cx, fp.wrapping_add(34304), v862, v150, v159, v162, v855, v166);
																			v878 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v871).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v881 = bsl_r(v862, splat(if ((v878.checked_rem(8u32).unwrap_or(0) != v779)) { u32::MAX } else { 0 }), splat(if v867 { u32::MAX } else { 0 }));
																			v883 = v881;
																			break 'b153;
																		}
																	}
																	'b171: {
																		v884 = v883;
																		v885 = bic_r(v862, v884);
																		v886 = any(&v885);
																		if v886 {
																			v888 = i8268bd0dc05c3dbe(cx, fp.wrapping_add(32256), v885, v165, v866);
																			v890 = bsl_r(v885, splat(if ((v888 == 0u32)) { u32::MAX } else { 0 }), v883);
																			v893 = v890;
																			break 'b171;
																		} else {
																			v893 = v883;
																			break 'b171;
																		}
																	}
																	'b196: {
																		v894 = v893;
																		v895 = and_r(v862, v894);
																		v896 = bic_r(v862, v895);
																		v897 = bic_r(v896, v264);
																		v898 = any(&v897);
																		if v898 {
																			(((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v866).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v856)[last(&v897)] as u32));
																			v908 = cne_r(v856, splat(268435455u32 as u32));
																			v909 = and_r(v897, v908);
																			v910 = any(&v909);
																			if v910 {
																				v918 = i8268bd0dc05c3dbe(cx, fp.wrapping_add(32256), v909, v165, v866);
																				v920 = bsl_r(v909, add_r(v856, splat(v918 as u32)), v856);
																				v921 = i8268bd0dc05c3dbe(cx, fp.wrapping_add(32256), v909, v165, v866);
																				v924 = bsl_w(v909, add64(v857, splat64(((v921 as u64)) as u64)), v857);
																				(v913, v914) = (v920, v924);
																				break 'b196;
																			} else {
																				(v913, v914) = (v856, v857);
																				break 'b196;
																			}
																		} else {
																			(v913, v914) = (v856, v857);
																			break 'b196;
																		}
																	}
																	v915 = bic_r(v862, v264);
																	v916 = any(&v915);
																	if v916 {
																		v927 = v855.wrapping_add(1u32);
																		(v854, v855, v856, v857) = (v915, v927, v913, v914);
																		continue 'l105;
																	} else {
																		v850 = v914;
																		break 'b94;
																	}
																} else {
																	v850 = v857;
																	break 'b94;
																}
															} else {
																v850 = v857;
																break 'b94;
															}
														}
													} else {
														v850 = v780;
														break 'b94;
													}
												}
												if v266 {
													v930 = v779.wrapping_add(1u32);
													if v266 {
														if ((v930 < 8u32)) {
															(v779, v780) = (v930, v850);
															continue 'l50;
														} else {
															v782 = v850;
															break 'b51;
														}
													} else {
														v782 = v850;
														break 'b51;
													}
												} else {
													v782 = v850;
													break 'b51;
												}
											}
										}
									} else {
										v782 = splat64(0u64 as u64);
										break 'b51;
									}
								}
								if v266 {
									(v940, v941, v942) = (v265, 0u32, splat(v197 as u32));
									'l66: loop {
										'b86: {
											v943 = any(&v940);
											if v943 {
												v948 = splat(if ((v941 < v170)) { u32::MAX } else { 0 });
												v949 = and_r(v940, v948);
												v950 = any(&v949);
												if v950 {
													'b108: {
														v953 = i545deb5c9eb2c121(cx, fp.wrapping_add(32256), v949, v150, v159, v162, v941, v166, v168);
														v954 = (v953 == 4294967295u32);
														if v954 {
															v962 = splat(if v954 { u32::MAX } else { 0 });
															break 'b108;
														} else {
															v958 = i21b6a0f7ec106ab9(cx, fp.wrapping_add(32256), v949, v150, v159, v162, v941, v166);
															v960 = bsl_r(v949, splat(if ((!v958)) { u32::MAX } else { 0 }), splat(if v954 { u32::MAX } else { 0 }));
															v962 = v960;
															break 'b108;
														}
													}
													'b134: {
														v963 = v962;
														v964 = and_r(v949, v963);
														v965 = bic_r(v949, v964);
														v966 = bic_r(v965, v264);
														v967 = any(&v966);
														if v967 {
															v970 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v976 = v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v970.wrapping_mul(v941).wrapping_add(3u32))) as u64)));
															(((v976 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v942))[last(&v966)] as u32));
															v980 = bsl_r(v966, add_r(v942, splat(1u32 as u32)), v942);
															v983 = v980;
															break 'b134;
														} else {
															v983 = v942;
															break 'b134;
														}
													}
													v984 = bic_r(v949, v264);
													v985 = any(&v984);
													if v985 {
														v987 = v941.wrapping_add(1u32);
														(v940, v941, v942) = (v984, v987, v983);
														continue 'l66;
													} else {
														v945 = v983;
														break 'b86;
													}
												} else {
													v945 = v942;
													break 'b86;
												}
											} else {
												v945 = v942;
												break 'b86;
											}
										}
										if v266 {
											'b122: {
												(((v246.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v945)[last(&v265)] as u32));
												if v266 {
													(v994, v995) = (0u32, v782);
													'l121: loop {
														(v1001, v1002, v1003) = (v265, 0u32, splat(0u32 as u32));
														'l135: loop {
															'b156: {
																v1004 = any(&v1001);
																if v1004 {
																	v1015 = splat(if ((v1002 < v170)) { u32::MAX } else { 0 });
																	v1016 = and_r(v1001, v1015);
																	v1017 = any(&v1016);
																	if v1017 {
																		'b172: {
																			v1020 = i545deb5c9eb2c121(cx, fp.wrapping_add(32256), v1016, v150, v159, v162, v1002, v166, v168);
																			v1021 = (v1020 == v994);
																			if v1021 {
																				v1024 = i21b6a0f7ec106ab9(cx, fp.wrapping_add(32256), v1016, v150, v159, v162, v1002, v166);
																				v1026 = bsl_r(v1016, splat(if ((!v1024)) { u32::MAX } else { 0 }), splat(if v1021 { u32::MAX } else { 0 }));
																				v1029 = v1026;
																				break 'b172;
																			} else {
																				v1029 = splat(if v1021 { u32::MAX } else { 0 });
																				break 'b172;
																			}
																		}
																		'b199: {
																			v1030 = v1029;
																			v1031 = and_r(v1016, v1030);
																			v1032 = bic_r(v1016, v1030);
																			v1034 = bsl_r(v1031, add_r(v1003, splat(1u32 as u32)), v1003);
																			v1035 = any(&v1032);
																			if v1035 {
																				v1037 = i825e0e677cdb3dfc(cx, fp.wrapping_add(32256), v1032, v150, v159, v162, v1002, v166, v168);
																				v1039 = splat(if ((v1037 == v994)) { u32::MAX } else { 0 });
																				v1040 = and_r(v1032, v1039);
																				v1041 = any(&v1040);
																				if v1041 {
																					'b223: {
																						v1048 = i9962809130b31dcd(cx, fp.wrapping_add(32256), v1040, v88, v150, v153, v156, v159, v171, v162, v165, v1002, v166, v168);
																						v1050 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1057 = (((v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1050.wrapping_mul(v1002).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v1058 = if309c8e2ef9f6961(cx, fp.wrapping_add(32256), v1040, v150, v1057, v166);
																						v1062 = (((v150.wrapping_add(((v1058.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v1063 = i993d964ca2a82940(cx, fp.wrapping_add(33280), v1040, v150, v1058);
																						if v1063 {
																							v1068 = 1u32;
																							break 'b223;
																						} else {
																							v1068 = 0u32;
																							break 'b223;
																						}
																					}
																					v1070 = i86954ca3454c463e(cx, fp.wrapping_add(32256), v1040, v165, v162, v1002, v1048, v1062.wrapping_sub(v1068));
																					v1072 = bsl_r(v1040, add_r(v1034, splat(v1070 as u32)), v1034);
																					v1044 = v1072;
																					break 'b199;
																				} else {
																					v1044 = v1034;
																					break 'b199;
																				}
																			} else {
																				v1044 = v1034;
																				break 'b199;
																			}
																		}
																		v1045 = bic_r(v1016, v264);
																		v1046 = any(&v1045);
																		if v1046 {
																			v1074 = v1002.wrapping_add(1u32);
																			(v1001, v1002, v1003) = (v1045, v1074, v1044);
																			continue 'l135;
																		} else {
																			v1006 = v1044;
																			break 'b156;
																		}
																	} else {
																		v1006 = v1003;
																		break 'b156;
																	}
																} else {
																	v1006 = v1003;
																	break 'b156;
																}
															}
															'b175: {
																v1008 = ceq_r(v1006, splat(0u32 as u32));
																v1009 = and_r(v265, v1008);
																v1010 = bic_r(v265, v1009);
																v1011 = bic_r(v1010, v264);
																v1012 = any(&v1011);
																if v1012 {
																	'b186: {
																		v1081 = (((v102.wrapping_add((((5u32.wrapping_add(v994) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v1082 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v1011, v88, v1081);
																		v1083 = (words2(v1006)[first(&v1011) & 7] as u32);
																		v1084 = i74eaa523b97487ec(cx, fp.wrapping_add(32256), v1011, v1082, v1083);
																		if ((v1084 == 4294967295u32)) {
																			(v1092, v1093, v1094, v1095) = (v1011, 0u32, splat(268435455u32 as u32), v995);
																			break 'b186;
																		} else {
																			(v1092, v1093, v1094, v1095) = (v1011, 0u32, splat(v1084 as u32), v995);
																			break 'b186;
																		}
																	}
																	'l186: loop {
																		v1096 = any(&v1092);
																		if v1096 {
																			v1099 = splat(if ((v1093 < v170)) { u32::MAX } else { 0 });
																			v1100 = and_r(v1092, v1099);
																			v1101 = any(&v1100);
																			if v1101 {
																				'b231: {
																					v1104 = i825e0e677cdb3dfc(cx, fp.wrapping_add(32256), v1100, v150, v159, v162, v1093, v166, v168);
																					v1106 = splat(if ((v1104 == v994)) { u32::MAX } else { 0 });
																					v1107 = and_r(v1100, v1106);
																					v1108 = bic_r(v1100, v1106);
																					v1109 = any(&v1107);
																					if v1109 {
																						'b236: {
																							v1112 = i9962809130b31dcd(cx, fp.wrapping_add(32256), v1107, v88, v150, v153, v156, v159, v171, v162, v165, v1093, v166, v168);
																							v1114 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																							v1121 = (((v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1114.wrapping_mul(v1093).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
																							v1122 = if309c8e2ef9f6961(cx, fp.wrapping_add(32256), v1107, v150, v1121, v166);
																							v1126 = (((v150.wrapping_add(((v1122.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v1127 = i993d964ca2a82940(cx, fp.wrapping_add(33280), v1107, v150, v1122);
																							if v1127 {
																								v1137 = 1u32;
																								break 'b236;
																							} else {
																								v1137 = 0u32;
																								break 'b236;
																							}
																						}
																						v1139 = i86954ca3454c463e(cx, fp.wrapping_add(32256), v1107, v165, v162, v1093, v1112, v1126.wrapping_sub(v1137));
																						v1130 = v1139;
																						break 'b231;
																					} else {
																						v1130 = v67;
																						break 'b231;
																					}
																				}
																				'b244: {
																					v1132 = (words2(bsl_r(v1108, splat(0u32 as u32), splat(v1130 as u32)))[first(&v1100) & 7] as u32);
																					if ((v1132 > 0u32)) {
																						v1142 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1148 = v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1142.wrapping_mul(v1093).wrapping_add(3u32))) as u64)));
																						(((v1148 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1094))[last(&v1100)] as u32));
																						v1152 = cne_r(v1094, splat(268435455u32 as u32));
																						v1153 = and_r(v1100, v1152);
																						v1155 = bsl_r(v1153, add_r(v1094, splat(v1132 as u32)), v1094);
																						v1158 = bsl_w(v1153, add64(v1095, splat64(((v1132 as u64)) as u64)), v1095);
																						(v1161, v1162) = (v1155, v1158);
																						break 'b244;
																					} else {
																						if v1101 {
																							'b259: {
																								v1166 = i545deb5c9eb2c121(cx, fp.wrapping_add(32256), v1100, v150, v159, v162, v1093, v166, v168);
																								v1167 = (v1166 != v994);
																								if v1167 {
																									v1174 = splat(if v1167 { u32::MAX } else { 0 });
																									break 'b259;
																								} else {
																									v1171 = i21b6a0f7ec106ab9(cx, fp.wrapping_add(32256), v1100, v150, v159, v162, v1093, v166);
																									v1172 = bsl_r(v1100, splat(if v1171 { u32::MAX } else { 0 }), splat(if v1167 { u32::MAX } else { 0 }));
																									v1174 = v1172;
																									break 'b259;
																								}
																							}
																							v1175 = v1174;
																							v1176 = and_r(v1100, v1175);
																							v1177 = bic_r(v1100, v1176);
																							v1178 = bic_r(v1177, v264);
																							v1179 = any(&v1178);
																							if v1179 {
																								v1182 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																								v1188 = v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1182.wrapping_mul(v1093).wrapping_add(3u32))) as u64)));
																								(((v1188 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1094))[last(&v1178)] as u32));
																								v1192 = cne_r(v1094, splat(268435455u32 as u32));
																								v1193 = and_r(v1178, v1192);
																								v1195 = bsl_r(v1193, add_r(v1094, splat(1u32 as u32)), v1094);
																								v1197 = bsl_w(v1193, add64(v1095, splat64(1u64 as u64)), v1095);
																								(v1161, v1162) = (v1195, v1197);
																								break 'b244;
																							} else {
																								(v1161, v1162) = (v1094, v1095);
																								break 'b244;
																							}
																						} else {
																							(v1161, v1162) = (v1094, v1095);
																							break 'b244;
																						}
																					}
																				}
																				v1163 = bic_r(v1100, v264);
																				v1164 = any(&v1163);
																				if v1164 {
																					v1200 = v1093.wrapping_add(1u32);
																					(v1092, v1093, v1094, v1095) = (v1163, v1200, v1161, v1162);
																					continue 'l186;
																				} else {
																					v1088 = v1162;
																					break 'b175;
																				}
																			} else {
																				v1088 = v1095;
																				break 'b175;
																			}
																		} else {
																			v1088 = v1095;
																			break 'b175;
																		}
																	}
																} else {
																	v1088 = v995;
																	break 'b175;
																}
															}
															if v266 {
																v1203 = v994.wrapping_add(1u32);
																if v266 {
																	if ((v1203 < 8u32)) {
																		(v994, v995) = (v1203, v1088);
																		continue 'l121;
																	} else {
																		v997 = v1088;
																		break 'b122;
																	}
																} else {
																	v997 = v1088;
																	break 'b122;
																}
															} else {
																v997 = v1088;
																break 'b122;
															}
														}
													}
												} else {
													v997 = v782;
													break 'b122;
												}
											}
											if v266 {
												v1211 = v246.wrapping_add(344u64);
												v1212 = (((v1211 as u64)) as *const u64).read_unaligned();
												(((v1211 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1212 as u64), v997))[last(&v265)] as u64));
												return ;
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
					}
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `desc_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i20da52abc35fd108(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v23: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v24: bool;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v33: bool;
	let mut v51: u64;
	let mut v54: u64;
	'b4: {
		v2 = k;
		v9 = (((a0 as u64)) as *const u32).read_unaligned();
		v10 = a0.wrapping_add(8u64);
		if ((0u32 < v9)) {
			(v13, v14) = (0u32, v9);
			'l3: loop {
				'b9: {
					v16 = v13.wrapping_add(v14).checked_div(2u32).unwrap_or(0);
					v20 = (((v10.wrapping_add((((v16 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
					if ((v20 < a1)) {
						v28 = v16.wrapping_add(1u32);
						(v31, v32) = (v28, v14);
						break 'b9;
					} else {
						(v31, v32) = (v13, v16);
						break 'b9;
					}
				}
				v33 = any(&v2);
				if v33 {
					if ((v31 < v32)) {
						(v13, v14) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u32;
			break 'b4;
		}
	}
	'b10: {
		v24 = (v23 < v9);
		if v24 {
			v43 = (((v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
			v44 = (v43 == a1);
			v47 = v44;
			break 'b10;
		} else {
			v47 = v24;
			break 'b10;
		}
	}
	'b17: {
		if v47 {
			v51 = v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64)));
			v54 = v51;
			break 'b17;
		} else {
			v54 = 0u64;
			break 'b17;
		}
	}
	return v54;
}

/// `probe_price`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i20fc58aec80d2e9d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v70: R<4>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v90: R<4>;
	v3 = k;
	v17 = 0u64;
	v18 = 0u32;
	v19 = false;
	(v21, v22, v23, v24, v25, v26, v27, v28) = (v3, a1, splat64(v17 as u64), splat(v18 as u32), splat(v18 as u32), splat(v18 as u32), splat(if v19 { u32::MAX } else { 0 }), splat64(0u64 as u64));
	'l1: loop {
		v29 = any(&v21);
		if v29 {
			v32 = cne_r(v22, splat(4294967295u32 as u32));
			v33 = and_r(v21, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v37 = fla((fp as u64).wrapping_add(6912), 80);
					v38 = fla((fp as u64).wrapping_add(9472), 80);
					ibac819690b708a79(cx, fp.wrapping_add(13312), v33, a0, v22);
					v40 = fla((fp as u64).wrapping_add(22016), 80);
					cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v33, 80);
					cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v33, 80);
					v44 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(0u64)) as *const u8, iota(0), 80);
					v46 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v48 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v50 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v52 = cne_r(ld_u8(((fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v53 = bsl_w(v33, v44, v23);
					v54 = bsl_r(v33, v46, v24);
					v55 = bsl_r(v33, v48, v25);
					v56 = bsl_r(v33, v50, v26);
					v57 = bsl_r(v33, v52, v27);
					v59 = and_r((lo::<2, 4>(a2)), splat(15u32 as u32));
					v60 = v57;
					v61 = and_r(v33, v60);
					v62 = bic_r(v33, v60);
					v63 = cgt_r(a3, splat(0u32 as u32));
					v64 = v63;
					v65 = and_r(v61, v64);
					v70 = lda_u64(add64(v53, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v59)), R([vdupq_n_u32(0); 2]))), v65);
					v73 = and_r(and_r(v63, ne64(v70, splat64(0u64 as u64))), splat(1));
					v74 = any(&v62);
					if v74 {
						v77 = i93eae3c0eb9d9b26(cx, fp.wrapping_add(13312), v62, v37, a2, a3);
						v79 = bsl_r(v62, and_r(v77, splat(1)), v73);
						v82 = v79;
						break 'b8;
					} else {
						v82 = v73;
						break 'b8;
					}
				}
				v84 = cne_r(v82, R([vdupq_n_u32(0); 2]));
				v85 = bic_r(v33, v84);
				v90 = bsl_w(v33, add64(v28, bsl_w(v85, cat_w(sub_r(v55, v54), R([vdupq_n_u32(0); 2])), splat64(1u64 as u64))), v28);
				(v21, v22, v23, v24, v25, v26, v27, v28) = (v33, v56, v53, v54, v55, v56, v57, v90);
				continue 'l1;
			} else {
				return v28;
			}
		} else {
			return v28;
		}
	}
}

/// `consolidate_ranges_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i210e2fce737fb8eb(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i366ee57ad85434ff(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_join_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i21209678425d5fbe(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `ch_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i217314042565e580(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8192), 376);
			v19 = (fp as u64).wrapping_add(40192);
			v20 = (fp as u64).wrapping_add(52224);
			i175e58e74df58048(cx, fp.wrapping_add(76800), v1, a0, v14);
			v22 = (fp as u64).wrapping_add(94720);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 376);
			core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 376);
			v25 = (fp as u64).wrapping_add(40496);
			(((v25 as u64)) as *mut u32).write_unaligned(2u32);
			v27 = (fp as u64).wrapping_add(40472);
			(((v27 as u64)) as *mut u64).write_unaligned(16u64);
			v29 = (fp as u64).wrapping_add(40456);
			(((v29 as u64)) as *mut i64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(40464);
			(((v31 as u64)) as *mut i64).write_unaligned(a2);
			v33 = (fp as u64).wrapping_add(64512);
			core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 376);
			v35 = (fp as u64).wrapping_add(20224);
			core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 376);
			cpy(at((fp as u64).wrapping_add(8192), iota(0), 376), [(v35 as u64); 8], &v1, 376);
			v38 = ifce21769a95552e8(cx, fp.wrapping_add(33280), v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = ifbc6126f5f295dec(cx, fp.wrapping_add(33280), v49, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v54 = eq64(v53, splat64(a3 as u64));
							v55 = v54;
							v56 = and_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v60 = ifbc6126f5f295dec(cx, fp.wrapping_add(33280), v56, a0, splat(v14 as u32), v43, splat(3u32 as u32));
								v62 = bsl_r(v56, eq64(v60, splat64(a4 as u64)), v54);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v54;
								break 'b11;
							}
						}
						v66 = v65;
						v67 = and_r(v49, v66);
						v69 = bsl_r(v67, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v71 = ifce21769a95552e8(cx, fp.wrapping_add(33280), v49, v18);
							(v42, v43, v44) = (v49, v71, v69);
							continue 'l4;
						} else {
							v40 = v69;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `wv_scans`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2173739d506a7d73(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v59: R<2>;
	let mut v65: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v98: u32;
	'b3: {
		v2 = k;
		v15 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v2);
		v16 = cne_r(v15, splat(1u32 as u32));
		v18 = and_r(v16, cne_r(v15, splat(2u32 as u32)));
		v19 = v18;
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v26 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v20);
			v29 = bsl_r(v20, cne_r(and_r(v26, splat(255u32 as u32)), splat(255u32 as u32)), v18);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v18;
			break 'b3;
		}
	}
	'b6: {
		v33 = v32;
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v40 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v34);
			v44 = bsl_r(v34, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v32);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v32;
			break 'b6;
		}
	}
	'b10: {
		v48 = v47;
		v49 = and_r(v2, v48);
		v50 = bic_r(v2, v49);
		v51 = any(&v50);
		if v51 {
			v56 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v50);
			(v61, v62, v63, v64) = (v50, 0u32, splat(if false { u32::MAX } else { 0 }), v49);
			'l9: loop {
				'b15: {
					v65 = any(&v61);
					if v65 {
						v73 = clt_r(splat(v62 as u32), v56);
						v74 = and_r(v61, v73);
						v75 = any(&v74);
						if v75 {
							v84 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v62))) as u32)), R([vdupq_n_u32(0); 2]))), v74);
							v85 = ceq_r(v84, splat(2u32 as u32));
							v87 = orr_r(v85, ceq_r(v84, splat(4u32 as u32)));
							v90 = orr_r(v87, ceq_r(v84, splat(5u32 as u32)));
							v91 = and_r(v74, v90);
							v92 = bsl_r(v91, splat(if false { u32::MAX } else { 0 }), v63);
							v93 = orr_r(v64, v91);
							v94 = bic_r(v74, v93);
							v95 = any(&v94);
							if v95 {
								v98 = v62.wrapping_add(1u32);
								(v61, v62, v63, v64) = (v94, v98, v92, v93);
								continue 'l9;
							} else {
								(v67, v68) = (v93, v92);
								break 'b15;
							}
						} else {
							(v67, v68) = (v64, v63);
							break 'b15;
						}
					} else {
						(v67, v68) = (v64, v63);
						break 'b15;
					}
				}
				v69 = bic_r(v50, v67);
				v70 = bsl_r(v69, splat(if true { u32::MAX } else { 0 }), v68);
				v59 = v70;
				break 'b10;
			}
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b10;
		}
	}
	return v59;
}

