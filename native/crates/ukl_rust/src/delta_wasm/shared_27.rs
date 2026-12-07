//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i547df870a36af69a(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(32256), v25);
	v91 = (fp as u64).wrapping_add(49152);
	core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 176);
	core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v94 = ic2c17aa8155b9af3(cx, fp.wrapping_add(32256), v25, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = ib9bd12cf59c960a7(cx, fp.wrapping_add(32256), v25, v94);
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
					v150 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v88, v149);
					v152 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v88, v152);
					v155 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v156 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v88, v155);
					v158 = (((v102.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v159 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v88, v158);
					v161 = (((v102.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v162 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v88, v161);
					v164 = (((v102.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v165 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v88, v164);
					v166 = (((v105 as u64)) as *const u32).read_unaligned();
					v168 = (((v105.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v170 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v171 = (fp as u64).wrapping_add(22528);
					v172 = v102.wrapping_add(56u64);
					v173 = (((v172 as u64)) as *const u32).read_unaligned();
					v174 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v88, v173);
					v175 = v102.wrapping_add(60u64);
					v176 = (((v175 as u64)) as *const u32).read_unaligned();
					v177 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v88, v176);
					v179 = (((v102.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v180 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v88, v179);
					v181 = (fp as u64).wrapping_add(24320);
					ib4e65cb38e3db20f(cx, fp.wrapping_add(32256), v144, v102, v174, v177, 5u32, v168, 2u32, v180);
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
										v209 = i49be99d08fd45eee(cx, fp.wrapping_add(32256), v205, v150, v159, v162, v189, v166, v168);
										v210 = (v209 != 4294967295u32);
										if v210 {
											v213 = i2c80e007118b0dd8(cx, fp.wrapping_add(32256), v205, v150, v159, v162, v189, v166);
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
							v195 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v144, v88, v194);
							v197 = (((v195.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v198 = cgt_r(v193, splat(0u32 as u32));
							v199 = v198;
							v200 = and_r(v144, v199);
							v201 = any(&v200);
							if v201 {
								v232 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v197 as u32), v193))), R([vdupq_n_u32(0); 2])))[first(&v200) & 7] as u64);
								v233 = ide5e70a0c2d208a8(cx, fp.wrapping_add(32256), v200, v113, 14u32, v232);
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
								v246 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v242, v88, v245);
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
														v303 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v287, v88, v302);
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
																		i85e32a255a7901d9(cx, fp.wrapping_add(41472), v395, v391, v390);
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
																	v464 = i4ec0a0fce2272cf7(cx, fp.wrapping_add(32256), v460, v150, v449);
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
																						v495 = i77189cf97636fab0(cx, fp.wrapping_add(32256), v491, v150, v159, v168, v449, v479);
																						if ((v495 == 0u32)) {
																							(v505, v506) = (v480, v481);
																							break 'b189;
																						} else {
																							v500 = i557f54cffa084135(cx, fp.wrapping_add(32256), v491, v150, v159, v168, v449, v479, v495);
																							if ((!v500)) {
																								(v505, v506) = (v480, v481);
																								break 'b189;
																							} else {
																								if v492 {
																									'b226: {
																										v516 = (((v102.wrapping_add((((5u32.wrapping_add(((v495.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v517 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v491, v88, v516);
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
																	{ let mut b = bits(&v561); if b != 0 { let a = [(v246.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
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
																v578 = ide5e70a0c2d208a8(cx, fp.wrapping_add(32256), v573, v113, 15u32, v577);
																if ((!v578)) {
																	v582 = orr_r(v572, v573);
																	v264 = v582;
																	break 'b35;
																} else {
																	if v574 {
																		v585 = (((v175 as u64)) as *const u32).read_unaligned();
																		v586 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v573, v88, v585);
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
																							v630 = i4ec0a0fce2272cf7(cx, fp.wrapping_add(32256), v626, v150, v618);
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
																												v661 = i77189cf97636fab0(cx, fp.wrapping_add(32256), v657, v150, v159, v168, v618, v645);
																												if ((v661 == 0u32)) {
																													(v671, v672) = (v646, v647);
																													break 'b274;
																												} else {
																													v666 = i557f54cffa084135(cx, fp.wrapping_add(32256), v657, v150, v159, v168, v618, v645, v661);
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
																																v685 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v657, v88, v684);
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
																v805 = i5aef839a996da9a8(cx, fp.wrapping_add(32256), v801, v88, v150, v153, v156, v159, v171, v162, v165, v787, v166, v168);
																v806 = (v805 != 4294967295u32);
																if v806 {
																	v809 = i86988ec342d39302(cx, fp.wrapping_add(34304), v801, v150, v159, v162, v787, v166);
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
																	v827 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v824, v165, v805);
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
															v844 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v796, v88, v843);
															v845 = (words2(v791)[first(&v796) & 7] as u32);
															v846 = iee190e2f0069f82e(cx, fp.wrapping_add(32256), v796, v844, v845);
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
																		v866 = i5aef839a996da9a8(cx, fp.wrapping_add(32256), v862, v88, v150, v153, v156, v159, v171, v162, v165, v855, v166, v168);
																		v867 = (v866 == 4294967295u32);
																		if v867 {
																			v883 = splat(if v867 { u32::MAX } else { 0 });
																			break 'b153;
																		} else {
																			v871 = i86988ec342d39302(cx, fp.wrapping_add(34304), v862, v150, v159, v162, v855, v166);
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
																			v888 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v885, v165, v866);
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
																				v918 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v909, v165, v866);
																				v920 = bsl_r(v909, add_r(v856, splat(v918 as u32)), v856);
																				v921 = i389c325135d3dbec(cx, fp.wrapping_add(32256), v909, v165, v866);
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
														v953 = i49be99d08fd45eee(cx, fp.wrapping_add(32256), v949, v150, v159, v162, v941, v166, v168);
														v954 = (v953 == 4294967295u32);
														if v954 {
															v962 = splat(if v954 { u32::MAX } else { 0 });
															break 'b108;
														} else {
															v958 = i2c80e007118b0dd8(cx, fp.wrapping_add(32256), v949, v150, v159, v162, v941, v166);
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
																			v1020 = i49be99d08fd45eee(cx, fp.wrapping_add(32256), v1016, v150, v159, v162, v1002, v166, v168);
																			v1021 = (v1020 == v994);
																			if v1021 {
																				v1024 = i2c80e007118b0dd8(cx, fp.wrapping_add(32256), v1016, v150, v159, v162, v1002, v166);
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
																				v1037 = i206bc3399483a368(cx, fp.wrapping_add(32256), v1032, v150, v159, v162, v1002, v166, v168);
																				v1039 = splat(if ((v1037 == v994)) { u32::MAX } else { 0 });
																				v1040 = and_r(v1032, v1039);
																				v1041 = any(&v1040);
																				if v1041 {
																					'b223: {
																						v1048 = i9c021d4ef39e044a(cx, fp.wrapping_add(32256), v1040, v88, v150, v153, v156, v159, v171, v162, v165, v1002, v166, v168);
																						v1050 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1057 = (((v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1050.wrapping_mul(v1002).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v1058 = i708fbc1572d69e1f(cx, fp.wrapping_add(32256), v1040, v150, v1057, v166);
																						v1062 = (((v150.wrapping_add(((v1058.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v1063 = i53d3b5b9bbe6d04e(cx, fp.wrapping_add(33280), v1040, v150, v1058);
																						if v1063 {
																							v1068 = 1u32;
																							break 'b223;
																						} else {
																							v1068 = 0u32;
																							break 'b223;
																						}
																					}
																					v1070 = i11d734f86030b82f(cx, fp.wrapping_add(32256), v1040, v165, v162, v1002, v1048, v1062.wrapping_sub(v1068));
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
																		v1082 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v1011, v88, v1081);
																		v1083 = (words2(v1006)[first(&v1011) & 7] as u32);
																		v1084 = iee190e2f0069f82e(cx, fp.wrapping_add(32256), v1011, v1082, v1083);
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
																					v1104 = i206bc3399483a368(cx, fp.wrapping_add(32256), v1100, v150, v159, v162, v1093, v166, v168);
																					v1106 = splat(if ((v1104 == v994)) { u32::MAX } else { 0 });
																					v1107 = and_r(v1100, v1106);
																					v1108 = bic_r(v1100, v1106);
																					v1109 = any(&v1107);
																					if v1109 {
																						'b236: {
																							v1112 = i9c021d4ef39e044a(cx, fp.wrapping_add(32256), v1107, v88, v150, v153, v156, v159, v171, v162, v165, v1093, v166, v168);
																							v1114 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																							v1121 = (((v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1114.wrapping_mul(v1093).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
																							v1122 = i708fbc1572d69e1f(cx, fp.wrapping_add(32256), v1107, v150, v1121, v166);
																							v1126 = (((v150.wrapping_add(((v1122.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v1127 = i53d3b5b9bbe6d04e(cx, fp.wrapping_add(33280), v1107, v150, v1122);
																							if v1127 {
																								v1137 = 1u32;
																								break 'b236;
																							} else {
																								v1137 = 0u32;
																								break 'b236;
																							}
																						}
																						v1139 = i11d734f86030b82f(cx, fp.wrapping_add(32256), v1107, v165, v162, v1093, v1112, v1126.wrapping_sub(v1137));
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
																								v1166 = i49be99d08fd45eee(cx, fp.wrapping_add(32256), v1100, v150, v159, v162, v1093, v166, v168);
																								v1167 = (v1166 != v994);
																								if v1167 {
																									v1174 = splat(if v1167 { u32::MAX } else { 0 });
																									break 'b259;
																								} else {
																									v1171 = i2c80e007118b0dd8(cx, fp.wrapping_add(32256), v1100, v150, v159, v162, v1093, v166);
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

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i548c766a3a93e0ad(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v10: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v138: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v156: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v170: u32;
	let mut v196: u32;
	let mut v191: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v209: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u64;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: u32;
	let mut v241: u32;
	let mut v223: u32;
	let mut v249: u32;
	let mut v244: u32;
	let mut v251: u32;
	let mut v252: u64;
	let mut v253: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v262: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v271: u64;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v290: u32;
	let mut v294: u32;
	let mut v276: u32;
	let mut v302: u32;
	let mut v297: u32;
	let mut v304: u32;
	let mut v305: u64;
	let mut v306: u32;
	let mut v309: u64;
	let mut v310: u32;
	let mut v311: u64;
	let mut v315: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v324: u64;
	let mut v337: u64;
	let mut v338: u32;
	let mut v339: u64;
	let mut v341: u32;
	let mut v343: u32;
	let mut v347: u32;
	let mut v329: u32;
	let mut v355: u32;
	let mut v350: u32;
	let mut v357: u32;
	let mut v358: u64;
	let mut v359: u32;
	let mut v362: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v368: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v377: u64;
	let mut v390: u64;
	let mut v391: u32;
	let mut v392: u64;
	let mut v394: u32;
	let mut v396: u32;
	let mut v400: u32;
	let mut v382: u32;
	let mut v408: u32;
	let mut v403: u32;
	let mut v410: u32;
	let mut v411: u64;
	let mut v412: u32;
	let mut v415: u64;
	let mut v416: u32;
	let mut v417: u64;
	let mut v421: u32;
	let mut v424: u64;
	let mut v425: u32;
	let mut v426: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v430: u64;
	let mut v443: u64;
	let mut v444: u32;
	let mut v445: u64;
	let mut v447: u32;
	let mut v449: u32;
	let mut v453: u32;
	let mut v435: u32;
	let mut v461: u32;
	let mut v456: u32;
	let mut v463: u32;
	let mut v464: u64;
	let mut v465: u32;
	let mut v468: u64;
	let mut v469: u32;
	let mut v470: u64;
	let mut v474: u32;
	let mut v477: u64;
	let mut v478: u32;
	let mut v479: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v483: u64;
	let mut v496: u64;
	let mut v497: u32;
	let mut v498: u64;
	let mut v500: u32;
	let mut v502: u32;
	let mut v506: u32;
	let mut v488: u32;
	let mut v509: u32;
	let mut v511: u32;
	let mut v512: u64;
	let mut v513: u32;
	let mut v516: u64;
	let mut v517: u32;
	let mut v518: u64;
	let mut v522: u32;
	let mut v525: u64;
	let mut v526: u32;
	let mut v527: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v531: u64;
	let mut v536: u32;
	v10 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20992), v10);
	v67 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = (((v65.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v72 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20992), v10, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20992), v10, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v62) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v10, v113);
			v115 = bic_r(v10, v114);
			v116 = any(&v115);
			if v116 {
				'b14: {
					v118 = v83.wrapping_add(16u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v119.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v125 = v80.wrapping_add(0u64);
							v126 = (((v125 as u64)) as *const u32).read_unaligned();
							v127 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v126);
							v129 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v131 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v135 = v129.wrapping_add(128u32.wrapping_mul(v131.wrapping_mul(8u32).wrapping_add(0u32)));
							if v116 {
								v143 = 0u32;
								'l15: loop {
									v145 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v146 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v145);
									v147 = 4u32.wrapping_mul(v143);
									v150 = v146.wrapping_add(((344u32.wrapping_add(v147) as u64)));
									v151 = (((v125 as u64)) as *const u32).read_unaligned();
									v152 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v151);
									v156 = (((v152.wrapping_add(((v135.wrapping_add(v147) as u64))) as u64)) as *const u32).read_unaligned();
									(((v150 as u64)) as *mut u32).write_unaligned(v156);
									if v116 {
										v170 = v143.wrapping_add(1u32);
										if v116 {
											if ((v170 < 32u32)) {
												v143 = v170;
												continue 'l15;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						}
						v159 = v80.wrapping_add(8u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v160);
						v162 = (((v159 as u64)) as *const u32).read_unaligned();
						v163 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v162);
						v165 = (((v163.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v161, v165);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v138 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v138.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v178 = v80.wrapping_add(0u64);
							v179 = (((v178 as u64)) as *const u32).read_unaligned();
							v180 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v179);
							v182 = (((v180.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v184 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v188 = v182.wrapping_add(128u32.wrapping_mul(v184.wrapping_mul(8u32).wrapping_add(1u32)));
							if v116 {
								v196 = 0u32;
								'l26: loop {
									v198 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v199 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v198);
									v200 = 4u32.wrapping_mul(v196);
									v203 = v199.wrapping_add(((344u32.wrapping_add(v200) as u64)));
									v204 = (((v178 as u64)) as *const u32).read_unaligned();
									v205 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v204);
									v209 = (((v205.wrapping_add(((v188.wrapping_add(v200) as u64))) as u64)) as *const u32).read_unaligned();
									(((v203 as u64)) as *mut u32).write_unaligned(v209);
									if v116 {
										v223 = v196.wrapping_add(1u32);
										if v116 {
											if ((v223 < 32u32)) {
												v196 = v223;
												continue 'l26;
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								}
							} else {
								break 'b27;
							}
						}
						v212 = v80.wrapping_add(12u64);
						v213 = (((v212 as u64)) as *const u32).read_unaligned();
						v214 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v213);
						v215 = (((v212 as u64)) as *const u32).read_unaligned();
						v216 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v215);
						v218 = (((v216.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v214, v218);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v191 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v191.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v231 = v80.wrapping_add(0u64);
							v232 = (((v231 as u64)) as *const u32).read_unaligned();
							v233 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v232);
							v235 = (((v233.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v237 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v241 = v235.wrapping_add(128u32.wrapping_mul(v237.wrapping_mul(8u32).wrapping_add(2u32)));
							if v116 {
								v249 = 0u32;
								'l39: loop {
									v251 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v252 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v251);
									v253 = 4u32.wrapping_mul(v249);
									v256 = v252.wrapping_add(((344u32.wrapping_add(v253) as u64)));
									v257 = (((v231 as u64)) as *const u32).read_unaligned();
									v258 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v257);
									v262 = (((v258.wrapping_add(((v241.wrapping_add(v253) as u64))) as u64)) as *const u32).read_unaligned();
									(((v256 as u64)) as *mut u32).write_unaligned(v262);
									if v116 {
										v276 = v249.wrapping_add(1u32);
										if v116 {
											if ((v276 < 32u32)) {
												v249 = v276;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v265 = v80.wrapping_add(16u64);
						v266 = (((v265 as u64)) as *const u32).read_unaligned();
						v267 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v266);
						v268 = (((v265 as u64)) as *const u32).read_unaligned();
						v269 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v268);
						v271 = (((v269.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v267, v271);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v244 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v244.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v284 = v80.wrapping_add(0u64);
							v285 = (((v284 as u64)) as *const u32).read_unaligned();
							v286 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v285);
							v288 = (((v286.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v290 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v294 = v288.wrapping_add(128u32.wrapping_mul(v290.wrapping_mul(8u32).wrapping_add(3u32)));
							if v116 {
								v302 = 0u32;
								'l52: loop {
									v304 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v305 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v304);
									v306 = 4u32.wrapping_mul(v302);
									v309 = v305.wrapping_add(((344u32.wrapping_add(v306) as u64)));
									v310 = (((v284 as u64)) as *const u32).read_unaligned();
									v311 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v310);
									v315 = (((v311.wrapping_add(((v294.wrapping_add(v306) as u64))) as u64)) as *const u32).read_unaligned();
									(((v309 as u64)) as *mut u32).write_unaligned(v315);
									if v116 {
										v329 = v302.wrapping_add(1u32);
										if v116 {
											if ((v329 < 32u32)) {
												v302 = v329;
												continue 'l52;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
							} else {
								break 'b53;
							}
						}
						v318 = v80.wrapping_add(20u64);
						v319 = (((v318 as u64)) as *const u32).read_unaligned();
						v320 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v319);
						v321 = (((v318 as u64)) as *const u32).read_unaligned();
						v322 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v321);
						v324 = (((v322.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v320, v324);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v297 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v297.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v337 = v80.wrapping_add(0u64);
							v338 = (((v337 as u64)) as *const u32).read_unaligned();
							v339 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v338);
							v341 = (((v339.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v343 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v347 = v341.wrapping_add(128u32.wrapping_mul(v343.wrapping_mul(8u32).wrapping_add(4u32)));
							if v116 {
								v355 = 0u32;
								'l65: loop {
									v357 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v358 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v357);
									v359 = 4u32.wrapping_mul(v355);
									v362 = v358.wrapping_add(((344u32.wrapping_add(v359) as u64)));
									v363 = (((v337 as u64)) as *const u32).read_unaligned();
									v364 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v363);
									v368 = (((v364.wrapping_add(((v347.wrapping_add(v359) as u64))) as u64)) as *const u32).read_unaligned();
									(((v362 as u64)) as *mut u32).write_unaligned(v368);
									if v116 {
										v382 = v355.wrapping_add(1u32);
										if v116 {
											if ((v382 < 32u32)) {
												v355 = v382;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v371 = v80.wrapping_add(24u64);
						v372 = (((v371 as u64)) as *const u32).read_unaligned();
						v373 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v372);
						v374 = (((v371 as u64)) as *const u32).read_unaligned();
						v375 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v374);
						v377 = (((v375.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v373, v377);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v350 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v350.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v390 = v80.wrapping_add(0u64);
							v391 = (((v390 as u64)) as *const u32).read_unaligned();
							v392 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v391);
							v394 = (((v392.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v396 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v400 = v394.wrapping_add(128u32.wrapping_mul(v396.wrapping_mul(8u32).wrapping_add(5u32)));
							if v116 {
								v408 = 0u32;
								'l78: loop {
									v410 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v411 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v410);
									v412 = 4u32.wrapping_mul(v408);
									v415 = v411.wrapping_add(((344u32.wrapping_add(v412) as u64)));
									v416 = (((v390 as u64)) as *const u32).read_unaligned();
									v417 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v416);
									v421 = (((v417.wrapping_add(((v400.wrapping_add(v412) as u64))) as u64)) as *const u32).read_unaligned();
									(((v415 as u64)) as *mut u32).write_unaligned(v421);
									if v116 {
										v435 = v408.wrapping_add(1u32);
										if v116 {
											if ((v435 < 32u32)) {
												v408 = v435;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v424 = v80.wrapping_add(28u64);
						v425 = (((v424 as u64)) as *const u32).read_unaligned();
						v426 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v425);
						v427 = (((v424 as u64)) as *const u32).read_unaligned();
						v428 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v427);
						v430 = (((v428.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v426, v430);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v403 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v403.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v443 = v80.wrapping_add(0u64);
							v444 = (((v443 as u64)) as *const u32).read_unaligned();
							v445 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v444);
							v447 = (((v445.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v449 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v453 = v447.wrapping_add(128u32.wrapping_mul(v449.wrapping_mul(8u32).wrapping_add(6u32)));
							if v116 {
								v461 = 0u32;
								'l91: loop {
									v463 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v464 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v463);
									v465 = 4u32.wrapping_mul(v461);
									v468 = v464.wrapping_add(((344u32.wrapping_add(v465) as u64)));
									v469 = (((v443 as u64)) as *const u32).read_unaligned();
									v470 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v469);
									v474 = (((v470.wrapping_add(((v453.wrapping_add(v465) as u64))) as u64)) as *const u32).read_unaligned();
									(((v468 as u64)) as *mut u32).write_unaligned(v474);
									if v116 {
										v488 = v461.wrapping_add(1u32);
										if v116 {
											if ((v488 < 32u32)) {
												v461 = v488;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v477 = v80.wrapping_add(32u64);
						v478 = (((v477 as u64)) as *const u32).read_unaligned();
						v479 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v478);
						v480 = (((v477 as u64)) as *const u32).read_unaligned();
						v481 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v480);
						v483 = (((v481.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v479, v483);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v456 = (((v118 as u64)) as *const u32).read_unaligned();
				if ((((v456.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v496 = v80.wrapping_add(0u64);
						v497 = (((v496 as u64)) as *const u32).read_unaligned();
						v498 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v497);
						v500 = (((v498.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v502 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v506 = v500.wrapping_add(128u32.wrapping_mul(v502.wrapping_mul(8u32).wrapping_add(7u32)));
						if v116 {
							v509 = 0u32;
							'l103: loop {
								v511 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v512 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v511);
								v513 = 4u32.wrapping_mul(v509);
								v516 = v512.wrapping_add(((344u32.wrapping_add(v513) as u64)));
								v517 = (((v496 as u64)) as *const u32).read_unaligned();
								v518 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v517);
								v522 = (((v518.wrapping_add(((v506.wrapping_add(v513) as u64))) as u64)) as *const u32).read_unaligned();
								(((v516 as u64)) as *mut u32).write_unaligned(v522);
								if v116 {
									v536 = v509.wrapping_add(1u32);
									if v116 {
										if ((v536 < 32u32)) {
											v509 = v536;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v525 = v80.wrapping_add(36u64);
					v526 = (((v525 as u64)) as *const u32).read_unaligned();
					v527 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v115, v64, v526);
					v528 = (((v525 as u64)) as *const u32).read_unaligned();
					v529 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v115, v71, v528);
					v531 = (((v529.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20992), v115, v527, v531);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i54b83b1546fc88d9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<4> {
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	v9 = lo::<2, 4>(a2);
	v11 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v28);
}

/// `consolidate_encsum_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i54dae152d9035e29(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(56832), v5);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ic2c17aa8155b9af3(cx, fp.wrapping_add(56832), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = ib9bd12cf59c960a7(cx, fp.wrapping_add(56832), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				iafb74137ba2c8dac(cx, fp.wrapping_add(56832), v97, v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v97, v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				i6607c243d359cf84(cx, fp.wrapping_add(56832), v97, v111, v107);
				v114 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v97, v48, v117);
				v119 = fla((fp as u64).wrapping_add(38144), 104);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v97, v48, v121);
				v123 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v97, 64);
				v125 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v127 = lda_u32_o(add64(v125, splat64(4u64 as u64)), v97);
				v128 = fla((fp as u64).wrapping_add(41472), 104);
				ia5f6d3bbe92e429b(cx, fp.wrapping_add(56832), v97, splat64(v122 as u64), v100, v127);
				v130 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v97, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v97, 104);
				v133 = fla((fp as u64).wrapping_add(44800), 360);
				i460d3da25270d032(cx, fp.wrapping_add(56832), v97, v100, v108, splat64(v118 as u64), v119);
				v135 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v97, 360);
				i2d7b74ae88dba242(cx, fp.wrapping_add(56832), v97, v133, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_group_work`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i54ed676c924977f9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: u32;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b3: {
		v2 = k;
		v18 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, a6), 1);
		v19 = cne_r(v18, splat(2u32 as u32));
		v20 = v19;
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = (((a4.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a5), splat(0u32 as u32))));
			v32 = ldg_u32_o((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v21, v29), 1);
			v34 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
			v36 = add_r(splat(v34 as u32), mul_r(splat(4u32 as u32), v32));
			v39 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v36), 1);
			v40 = add_r(v39, splat(20u32 as u32));
			v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v40), 1);
			v45 = bsl_r(v21, ceq_r(v43, splat(0u32 as u32)), v19);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v19;
			break 'b3;
		}
	}
	'b6: {
		v49 = v48;
		v50 = and_r(v2, v49);
		v51 = bic_r(v2, v50);
		v52 = any(&v51);
		if v52 {
			v54 = fla((fp as u64).wrapping_add(8704), 4);
			{ let p = ((fp as u64).wrapping_add(8704)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v51.0[r], v.0[r], o)); } }
			v56 = fla((fp as u64).wrapping_add(8960), 4);
			{ let p = ((fp as u64).wrapping_add(8960)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v51.0[r], v.0[r], o)); } }
			v58 = fla((fp as u64).wrapping_add(27904), 288);
			i708422408aae6328(cx, fp.wrapping_add(46592), v51, a0, a1, a2, a4, a5, a3, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v60 = fla((fp as u64).wrapping_add(66048), 288);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66048), &v51, 288);
			v62 = fla((fp as u64).wrapping_add(37376), 288);
			cpyb((fp as u64).wrapping_add(37376), (fp as u64).wrapping_add(27904), &v51, 288);
			v64 = fla((fp as u64).wrapping_add(9472), 288);
			cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(37376), &v51, 288);
			v66 = i5271f920f594b68e(cx, fp.wrapping_add(19456), v51, v64, a6, v54, v56);
			v67 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8960)) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v69 = cne_r(v66, splat(4294967295u32 as u32));
			v70 = and_r(v51, v69);
			v71 = bic_r(v51, v69);
			v72 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704)) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v75 = bsl_r(v51, add_r(v67, bsl_r(v71, splat(0u32 as u32), v72)), splat(0u32 as u32));
			v78 = v75;
			break 'b6;
		} else {
			v78 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v78;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i54f597bfb1d03f21(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v34: u32;
	'b3: {
		v1 = k;
		v11 = id0cf112f3fee44b5(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
		v13 = (v11.wrapping_shr(32u64 as u32) as u32);
		v14 = (v11 as u32);
		if ((v14 == 4294967295u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v18 = ice07057a28c3e1de(cx, fp.wrapping_add(3072), v1, a0, v13, 0u32, 4u32);
			v19 = (v18 as u32);
			if ((1u32 <= v14)) {
				(v24, v25) = (1u32, v19);
				'l6: loop {
					v28 = id3e6013598bcc0c1(cx, fp.wrapping_add(3072), v1, a0, a1, a2, v13, v24, 1u32, 2u32, a3.wrapping_sub(v14).wrapping_add(v24));
					v29 = v25.wrapping_add(v28);
					v30 = any(&v1);
					if v30 {
						v34 = v24.wrapping_add(1u32);
						if v30 {
							if ((v34 <= v14)) {
								(v24, v25) = (v34, v29);
								continue 'l6;
							} else {
								v22 = v29;
								break 'b3;
							}
						} else {
							v22 = v29;
							break 'b3;
						}
					} else {
						v22 = v29;
						break 'b3;
					}
				}
			} else {
				v22 = v19;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `wv_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5527a98cc14bed51(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(splat(v25 as u32), a2);
				v34 = and_r(v31, clt_r(splat(v25 as u32), v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v50 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v35, v50, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `po_key_order`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5543c8e8bbb9d0c3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v20: u32;
	let mut v24: R<4>;
	let mut v32: R<2>;
	let mut v38: bool;
	let mut v40: u32;
	v1 = k;
	v11 = (l64(a0)[first(&v1) & 7] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v1, v13);
	v15 = any(&v14);
	if v15 {
		v20 = 0u32;
		'l3: loop {
			v24 = add64(a0, cat_w(add_r(add_r(a1, splat(24u32 as u32)), splat(v20 as u32)), R([vdupq_n_u32(0); 2])));
			sta_u8(v24, v1, splat(((v20 as u8)) as u32));
			sta_u8(add64(a0, cat_w(add_r(add_r(a1, splat(88u32 as u32)), splat(v20 as u32)), R([vdupq_n_u32(0); 2]))), v1, splat(0u8 as u32));
			v32 = add_r(a1, splat(152u32 as u32));
			sta_u32(add64(a0, cat_w(add_r(v32, splat(4u32.wrapping_mul(v20) as u32)), R([vdupq_n_u32(0); 2]))), v1, splat(0u32 as u32));
			v38 = any(&v1);
			if v38 {
				v40 = v20.wrapping_add(1u32);
				if v38 {
					if ((v40 < 64u32)) {
						v20 = v40;
						continue 'l3;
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
		i0d9cc116513b31d0(cx, fp.wrapping_add(0), v1, v11, a1);
		return ;
	}
}

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55513b8eec60a886(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

