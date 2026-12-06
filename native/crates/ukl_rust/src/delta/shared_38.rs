//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
pub(super) unsafe extern "C" fn i976d876a7f6a571f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v24: R<2>;
	let mut v54: u32;
	let mut v66: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: bool;
	let mut v122: bool;
	let mut v119: u32;
	let mut v120: bool;
	let mut v127: R<2>;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v189: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v190: u32;
	let mut v191: u64;
	let mut v193: u32;
	let mut v186: u32;
	let mut v221: bool;
	let mut v201: bool;
	let mut v207: u32;
	let mut v204: u32;
	let mut v228: u32;
	let mut v229: u64;
	let mut v231: u32;
	let mut v209: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v246: R<2>;
	let mut v247: u32;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v253: u32;
	let mut v255: u32;
	let mut v261: u32;
	let mut v262: bool;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v824: R<2>;
	let mut v825: u32;
	let mut v826: R<2>;
	let mut v827: R<4>;
	let mut v830: R<4>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v281: bool;
	let mut v828: bool;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v283: R<2>;
	let mut v288: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v292: bool;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v337: u64;
	let mut v338: u32;
	let mut v331: R<2>;
	let mut v845: R<2>;
	let mut v303: u32;
	let mut v298: u32;
	let mut v300: R<2>;
	let mut v313: R<2>;
	let mut v314: u32;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v836: R<2>;
	let mut v837: u32;
	let mut v838: R<2>;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: bool;
	let mut v999: R<2>;
	let mut v320: u32;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v328: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v393: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: bool;
	let mut v891: u32;
	let mut v892: u64;
	let mut v893: u32;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v900: R<2>;
	let mut v903: R<2>;
	let mut v904: R<4>;
	let mut v991: R<2>;
	let mut v992: u32;
	let mut v993: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v1000: R<2>;
	let mut v1001: bool;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v398: bool;
	let mut v394: R<2>;
	let mut v859: u32;
	let mut v861: R<2>;
	let mut v864: R<2>;
	let mut v905: bool;
	let mut v996: u32;
	let mut v349: u32;
	let mut v355: u32;
	let mut v356: bool;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: bool;
	let mut v907: R<2>;
	let mut v908: u32;
	let mut v909: R<2>;
	let mut v910: R<4>;
	let mut v981: u32;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1015: bool;
	let mut v1049: R<2>;
	let mut v1050: u32;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1053: R<2>;
	let mut v1054: R<4>;
	let mut v1057: R<4>;
	let mut v366: u32;
	let mut v367: R<2>;
	let mut v368: u32;
	let mut v369: u32;
	let mut v371: R<2>;
	let mut v380: u32;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: u32;
	let mut v405: u32;
	let mut v407: u32;
	let mut v408: bool;
	let mut v869: u32;
	let mut v870: u32;
	let mut v872: R<2>;
	let mut v875: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v1011: R<2>;
	let mut v1012: bool;
	let mut v1019: bool;
	let mut v1055: bool;
	let mut v1058: R<2>;
	let mut v1059: bool;
	let mut v383: u32;
	let mut v384: R<2>;
	let mut v385: u32;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v922: u32;
	let mut v924: R<2>;
	let mut v927: R<2>;
	let mut v1037: u32;
	let mut v1022: u32;
	let mut v1023: R<2>;
	let mut v1028: R<2>;
	let mut v1030: R<4>;
	let mut v1034: R<2>;
	let mut v1069: R<2>;
	let mut v1189: u64;
	let mut v1190: u64;
	let mut v422: R<2>;
	let mut v423: u32;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v879: u32;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v930: bool;
	let mut v1063: R<2>;
	let mut v1064: u32;
	let mut v1065: R<2>;
	let mut v1070: R<2>;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v1075: R<2>;
	let mut v1076: bool;
	let mut v431: u32;
	let mut v436: u32;
	let mut v437: R<2>;
	let mut v438: u32;
	let mut v440: u32;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v447: u32;
	let mut v451: u32;
	let mut v452: bool;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v932: u32;
	let mut v933: u32;
	let mut v935: R<2>;
	let mut v938: R<2>;
	let mut v1066: u32;
	let mut v1107: u32;
	let mut v1108: u64;
	let mut v1109: u32;
	let mut v1110: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1116: R<2>;
	let mut v1119: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<4>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v569: R<2>;
	let mut v572: R<2>;
	let mut v575: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: bool;
	let mut v1083: bool;
	let mut v1091: R<2>;
	let mut v1123: bool;
	let mut v464: R<2>;
	let mut v465: u32;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v948: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: bool;
	let mut v958: R<2>;
	let mut v959: R<4>;
	let mut v1088: R<2>;
	let mut v1092: R<2>;
	let mut v1093: bool;
	let mut v1125: R<2>;
	let mut v1126: u32;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1130: R<4>;
	let mut v1181: u32;
	let mut v470: u32;
	let mut v554: u32;
	let mut v580: u64;
	let mut v581: bool;
	let mut v963: u32;
	let mut v964: u32;
	let mut v966: R<2>;
	let mut v967: u32;
	let mut v970: R<4>;
	let mut v960: R<2>;
	let mut v961: bool;
	let mut v1095: u32;
	let mut v1131: u32;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v493: bool;
	let mut v585: R<2>;
	let mut v973: u32;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1141: R<2>;
	let mut v1142: R<4>;
	let mut v1147: bool;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v497: bool;
	let mut v588: u32;
	let mut v589: u64;
	let mut v592: R<2>;
	let mut v593: u32;
	let mut v1143: R<2>;
	let mut v1144: bool;
	let mut v1150: bool;
	let mut v546: u32;
	let mut v505: u32;
	let mut v506: u64;
	let mut v508: u32;
	let mut v509: bool;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v594: bool;
	let mut v1173: u32;
	let mut v1153: u32;
	let mut v1154: R<2>;
	let mut v1159: R<2>;
	let mut v1161: R<4>;
	let mut v1165: R<2>;
	let mut v1166: R<2>;
	let mut v1168: R<2>;
	let mut v1170: R<4>;
	let mut v515: u32;
	let mut v516: R<2>;
	let mut v520: R<2>;
	let mut v518: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v596: R<2>;
	let mut v599: u32;
	let mut v604: u32;
	let mut v605: bool;
	let mut v524: bool;
	let mut v622: u32;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v625: R<2>;
	let mut v626: u32;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v658: R<2>;
	let mut v659: bool;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v532: R<2>;
	let mut v635: u32;
	let mut v640: u32;
	let mut v641: R<2>;
	let mut v642: u32;
	let mut v644: u32;
	let mut v649: u32;
	let mut v650: R<2>;
	let mut v651: u32;
	let mut v655: u32;
	let mut v656: bool;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v666: R<2>;
	let mut v667: u32;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v681: R<2>;
	let mut v682: bool;
	let mut v673: u32;
	let mut v811: u32;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v698: bool;
	let mut v694: R<2>;
	let mut v695: bool;
	let mut v702: bool;
	let mut v803: u32;
	let mut v704: u32;
	let mut v705: u32;
	let mut v706: R<2>;
	let mut v707: u32;
	let mut v708: u32;
	let mut v710: R<2>;
	let mut v715: u32;
	let mut v716: u64;
	let mut v718: u32;
	let mut v719: bool;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v725: u32;
	let mut v726: R<2>;
	let mut v730: R<2>;
	let mut v728: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: bool;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v741: R<2>;
	let mut v743: R<4>;
	let mut v746: R<2>;
	let mut v750: R<2>;
	let mut v754: R<2>;
	let mut v756: R<4>;
	let mut v773: R<2>;
	let mut v774: u32;
	let mut v775: bool;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v791: u32;
	let mut v792: R<2>;
	let mut v796: R<2>;
	let mut v797: bool;
	let mut v777: R<2>;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v800: u32;
	v24 = k;
	v54 = 0u32;
	v66 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(31744), v24[0], v24[1]);
	v90 = (fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = i21caf6f2fed31640(cx, fp.wrapping_add(31744), v24[0], v24[1], a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v97 = i7ae4700ab417ae6a(cx, fp.wrapping_add(31744), v24[0], v24[1], v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v113 = v112.wrapping_add(360u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = (v114 != 0u32);
			if v115 {
				v122 = v115;
				break 'b5;
			} else {
				v119 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v120 = (v119 != 0u32);
				v122 = v120;
				break 'b5;
			}
		}
		if v122 {
			return ;
		} else {
			v127 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v132 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v134 = cge_r(v127, splat(v132 as u32));
			v135 = and_r(v24, v134);
			v136 = bic_r(v24, v135);
			v137 = any(&v136);
			if v137 {
				v140 = cne_r(v127, splat(0u32 as u32));
				v141 = and_r(v136, v140);
				v142 = orr_r(v135, v141);
				v143 = bic_r(v136, v142);
				v144 = any(&v143);
				if v144 {
					'b16: {
						v148 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v149 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v143[0], v143[1], v87, v148);
						v151 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v152 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v143[0], v143[1], v87, v151);
						v154 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v155 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v143[0], v143[1], v87, v154);
						v157 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v158 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v143[0], v143[1], v87, v157);
						v160 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v161 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v143[0], v143[1], v87, v160);
						v163 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v164 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v143[0], v143[1], v87, v163);
						v165 = (((v104 as u64)) as *const u32).read_unaligned();
						v167 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v161.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v170 = (fp as u64).wrapping_add(22528);
						v171 = v101.wrapping_add(56u64);
						v172 = (((v171 as u64)) as *const u32).read_unaligned();
						v173 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v143[0], v143[1], v87, v172);
						v174 = v101.wrapping_add(60u64);
						v175 = (((v174 as u64)) as *const u32).read_unaligned();
						v176 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v143[0], v143[1], v87, v175);
						v177 = (fp as u64).wrapping_add(24064);
						i93a820c1c2c08525(cx, fp.wrapping_add(31744), v143[0], v143[1], v101, v173, v176, 5u32, v167, 2u32);
						v179 = (fp as u64).wrapping_add(34816);
						core::ptr::copy((v179 as u64) as *const u8, (v177 as u64) as *mut u8, 48);
						core::ptr::copy((v177 as u64) as *const u8, (v170 as u64) as *mut u8, 48);
						if v144 {
							if ((0u32 < v169)) {
								(v184, v185) = (0u32, 0u32);
								'l17: loop {
									'b27: {
										v186 = icc13b729296c8c1a(cx, fp.wrapping_add(31744), v143[0], v143[1], v149, v158, v161, v184, v165, v167);
										if ((v186 != 4294967295u32)) {
											v201 = i10e748df6dfd7646(cx, fp.wrapping_add(31744), v143[0], v143[1], v149, v158, v161, v184, v165);
											if v201 {
												v204 = v185.wrapping_add(1u32);
												v207 = v204;
												break 'b27;
											} else {
												v207 = v185;
												break 'b27;
											}
										} else {
											v207 = v185;
											break 'b27;
										}
									}
									if v144 {
										v209 = v184.wrapping_add(1u32);
										if v144 {
											if ((v209 < v169)) {
												(v184, v185) = (v209, v207);
												continue 'l17;
											} else {
												v189 = v207;
												break 'b16;
											}
										} else {
											v189 = v207;
											break 'b16;
										}
									} else {
										v189 = v207;
										break 'b16;
									}
								}
							} else {
								v189 = 0u32;
								break 'b16;
							}
						} else {
							v189 = 0u32;
							break 'b16;
						}
					}
					'b24: {
						v190 = (((v171 as u64)) as *const u32).read_unaligned();
						v191 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v143[0], v143[1], v87, v190);
						v193 = (((v191.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if ((v189 > 0u32)) {
							v221 = id7eb99bc5f9c8526(cx, fp.wrapping_add(31744), v143[0], v143[1], v112, 14u32, ((448u32.wrapping_add(32u32.wrapping_mul(v193.wrapping_add(v189))) as u64)));
							if ((!v221)) {
								return ;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					if v144 {
						'b38: {
							v228 = (((v171 as u64)) as *const u32).read_unaligned();
							v229 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v143[0], v143[1], v87, v228);
							v231 = (((v229.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							if ((v231 != 0u32)) {
								v235 = v229.wrapping_add(360u64);
								v236 = (((v235 as u64)) as *const u32).read_unaligned();
								if ((v236 == 0u32)) {
									'b46: {
										if v144 {
											(v246, v247, v248, v249, v250, v251) = (v143, 0u32, splat(if v66 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(0u32 as u32));
											'l45: loop {
												'b55: {
													v253 = v167.wrapping_mul(8u32).wrapping_add(v247);
													v255 = (((base_on(&v246, (v158.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
													v261 = (((base_on(&v246, (v158.wrapping_add(((v255.wrapping_add(128u32.wrapping_mul(v253)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v262 = (v261 != 0u32);
													v263 = bsl_r(v246, splat(if v262 { u32::MAX } else { 0 }), v248);
													v264 = v262;
													if ((!v264)) {
														(v274, v275, v276) = (v249, v250, v251);
														break 'b55;
													} else {
														v281 = any(&v246);
														if v281 {
															v283 = bsl_r(v246, splat(if true { u32::MAX } else { 0 }), v249);
															v288 = (((v101.wrapping_add((((5u32.wrapping_add(v247) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v289 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v246[0], v246[1], v87, v288);
															v291 = (((v289.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
															v292 = (v291 == 810440018u32);
															v293 = bsl_r(v246, splat(if v292 { u32::MAX } else { 0 }), v250);
															v294 = v292;
															if v294 {
																v298 = (((v289.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																v300 = bsl_r(v246, add_r(v251, splat(v298 as u32)), v251);
																(v274, v275, v276) = (v283, v293, v300);
																break 'b55;
															} else {
																(v274, v275, v276) = (v283, v293, v251);
																break 'b55;
															}
														} else {
															(v274, v275, v276) = (v249, v250, v251);
															break 'b55;
														}
													}
												}
												v277 = bic_r(v246, v142);
												v278 = any(&v277);
												if v278 {
													v303 = v247.wrapping_add(1u32);
													if v278 {
														if ((v303 < 8u32)) {
															(v246, v247, v248, v249, v250, v251) = (v277, v303, v263, v274, v275, v276);
															continue 'l45;
														} else {
															(v267, v268) = (v276, v274);
															break 'b46;
														}
													} else {
														(v267, v268) = (v276, v274);
														break 'b46;
													}
												} else {
													(v267, v268) = (v276, v274);
													break 'b46;
												}
											}
										} else {
											(v267, v268) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											break 'b46;
										}
									}
									v269 = bic_r(v143, v142);
									v270 = any(&v269);
									if v270 {
										'b70: {
											if v270 {
												v337 = v158.wrapping_add(320u64);
												v338 = (((v337 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v338)) {
													(v313, v314, v315, v316, v317, v318, v319) = (v269, 0u32, splat(v54 as u32), splat(if v66 { u32::MAX } else { 0 }), splat(v54 as u32), v267, splat(v54 as u32));
													'l78: loop {
														'b103: {
															v320 = 8u32.wrapping_mul(v314);
															v326 = (((base_on(&v313, (v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v320.wrapping_add(4u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v327 = bsl_r(v313, splat(v326 as u32), v315);
															v328 = v326;
															if ((v328 != 4294967295u32)) {
																if ((v328.checked_div(8u32).unwrap_or(0) == v167)) {
																	v349 = (((base_on(&v313, (v158.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
																	v355 = (((base_on(&v313, (v158.wrapping_add(((v349.wrapping_add(128u32.wrapping_mul(v328)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v356 = (v355 != 0u32);
																	v357 = bsl_r(v313, splat(if v356 { u32::MAX } else { 0 }), v316);
																	v358 = v356;
																	if v358 {
																		v366 = (((base_on(&v313, (v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v320.wrapping_add(2u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v367 = bsl_r(v313, splat(v366 as u32), v317);
																		v368 = v366;
																		v369 = ie6abcfe23180a6b3(cx, fp.wrapping_add(31744), v313[0], v313[1], v87, v368);
																		v371 = bsl_r(v313, add_r(v318, splat(v369 as u32)), v318);
																		(v374, v375, v376) = (v357, v367, v371);
																		break 'b103;
																	} else {
																		(v374, v375, v376) = (v357, v317, v318);
																		break 'b103;
																	}
																} else {
																	(v374, v375, v376) = (v316, v317, v318);
																	break 'b103;
																}
															} else {
																(v374, v375, v376) = (v316, v317, v318);
																break 'b103;
															}
														}
														v377 = bic_r(v313, v142);
														v378 = any(&v377);
														if v378 {
															v380 = v314.wrapping_add(1u32);
															if v378 {
																v383 = (((v337 as u64)) as *const u32).read_unaligned();
																v384 = bsl_r(v377, splat(v383 as u32), v319);
																v385 = v383;
																if ((v380 < v385)) {
																	(v313, v314, v315, v316, v317, v318, v319) = (v377, v380, v327, v374, v375, v376, v384);
																	continue 'l78;
																} else {
																	v331 = v376;
																	break 'b70;
																}
															} else {
																v331 = v376;
																break 'b70;
															}
														} else {
															v331 = v376;
															break 'b70;
														}
													}
												} else {
													v331 = v267;
													break 'b70;
												}
											} else {
												v331 = v267;
												break 'b70;
											}
										}
										'b92: {
											v332 = bic_r(v269, v142);
											v333 = v268;
											v334 = and_r(v332, v333);
											v335 = any(&v334);
											if v335 {
												(v396, v397) = (v334, splat(16u32 as u32));
												'l91: loop {
													'b121: {
														v398 = any(&v396);
														if v398 {
															v412 = clt_r(v397, mul_r(splat(2u32 as u32), v331));
															v413 = and_r(v396, v412);
															v414 = any(&v413);
															if v414 {
																v418 = bsl_r(v413, mul_r(v397, splat(2u32 as u32)), v397);
																v419 = bic_r(v413, v142);
																(v396, v397) = (v419, v418);
																continue 'l91;
															} else {
																break 'b121;
															}
														} else {
															break 'b121;
														}
													}
													'b153: {
														v400 = bic_r(v334, v142);
														v402 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v397));
														v403 = (words2(v402)[first(&v400) & 7] as u32);
														v405 = v403.wrapping_add(4u32).wrapping_add(160u32);
														v407 = (((base_on(&v400, (v149.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
														v408 = any(&v400);
														if v408 {
															if ((0u32 < v407)) {
																(v422, v423, v424, v425, v426, v427, v428, v429) = (v400, 0u32, splat(v54 as u32), splat(v54 as u32), splat(if v66 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), splat(v405 as u32));
																'l162: loop {
																	'b188: {
																		v431 = (((base_on(&v422, (v149.wrapping_add(524u64) as u64)) as u64)) as *const u32).read_unaligned();
																		v436 = (((base_on(&v422, (v149.wrapping_add(((v431.wrapping_add(4u32.wrapping_mul(v423)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v437 = bsl_r(v422, splat(v436 as u32), v424);
																		v438 = v436;
																		v440 = (((base_on(&v422, (v149.wrapping_add(488u64) as u64)) as u64)) as *const u32).read_unaligned();
																		v445 = (((base_on(&v422, (v149.wrapping_add(((v440.wrapping_add(4u32.wrapping_mul(v438)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v446 = bsl_r(v422, splat(v445 as u32), v425);
																		v447 = v445;
																		v451 = (((base_on(&v422, (v149.wrapping_add(((v447.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v452 = any(&v422);
																		if v452 {
																			if ((1u32 < v451)) {
																				(v464, v465, v466, v467, v468, v469) = (v422, 1u32, v426, v427, v428, v429);
																				'l199: loop {
																					'b226: {
																						v470 = i5d681ca35636da3a(cx, fp.wrapping_add(31744), v464[0], v464[1], v149, v158, v167, v423, v465);
																						if ((v470 == 0u32)) {
																							(v485, v486, v487, v488) = (v466, v467, v468, v469);
																							break 'b226;
																						} else {
																							v493 = id17035734112b1da(cx, fp.wrapping_add(31744), v464[0], v464[1], v149, v158, v167, v423, v465, v470);
																							if ((!v493)) {
																								(v485, v486, v487, v488) = (v466, v467, v468, v469);
																								break 'b226;
																							} else {
																								v497 = any(&v464);
																								if v497 {
																									'b261: {
																										v505 = (((v101.wrapping_add((((5u32.wrapping_add(((v470.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v506 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v464[0], v464[1], v87, v505);
																										v508 = (((v506.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										v509 = (v508 == 810440018u32);
																										v510 = bsl_r(v464, splat(if v509 { u32::MAX } else { 0 }), v466);
																										v511 = v509;
																										if v511 {
																											v515 = (((v506.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v516 = bsl_r(v464, splat(v515 as u32), v467);
																											v520 = v516;
																											break 'b261;
																										} else {
																											v518 = bsl_r(v464, splat(0u32 as u32), v467);
																											v520 = v518;
																											break 'b261;
																										}
																									}
																									(v522, v523) = (v464, splat(16u32 as u32));
																									'l267: loop {
																										'b279: {
																											v524 = any(&v522);
																											if v524 {
																												v536 = clt_r(v523, mul_r(splat(2u32 as u32), v520));
																												v537 = and_r(v522, v536);
																												v538 = any(&v537);
																												if v538 {
																													v542 = bsl_r(v537, mul_r(v523, splat(2u32 as u32)), v523);
																													v543 = bic_r(v537, v142);
																													(v522, v523) = (v543, v542);
																													continue 'l267;
																												} else {
																													break 'b279;
																												}
																											} else {
																												break 'b279;
																											}
																										}
																										v526 = bic_r(v464, v142);
																										v528 = bsl_r(v526, add_r(v468, splat(1u32 as u32)), v468);
																										v532 = bsl_r(v526, add_r(v469, mul_r(splat(4u32 as u32), add_r(v523, v520))), v469);
																										(v485, v486, v487, v488) = (v510, v520, v528, v532);
																										break 'b226;
																									}
																								} else {
																									(v485, v486, v487, v488) = (v466, v467, v468, v469);
																									break 'b226;
																								}
																							}
																						}
																					}
																					v489 = bic_r(v464, v142);
																					v490 = any(&v489);
																					if v490 {
																						v546 = v465.wrapping_add(1u32);
																						if v490 {
																							if ((v546 < v451)) {
																								(v464, v465, v466, v467, v468, v469) = (v489, v546, v485, v486, v487, v488);
																								continue 'l199;
																							} else {
																								(v473, v474, v475, v476) = (v485, v486, v487, v488);
																								break 'b188;
																							}
																						} else {
																							(v473, v474, v475, v476) = (v485, v486, v487, v488);
																							break 'b188;
																						}
																					} else {
																						(v473, v474, v475, v476) = (v485, v486, v487, v488);
																						break 'b188;
																					}
																				}
																			} else {
																				(v473, v474, v475, v476) = (v426, v427, v428, v429);
																				break 'b188;
																			}
																		} else {
																			(v473, v474, v475, v476) = (v426, v427, v428, v429);
																			break 'b188;
																		}
																	}
																	v477 = bic_r(v422, v142);
																	v478 = any(&v477);
																	if v478 {
																		v554 = v423.wrapping_add(1u32);
																		if v478 {
																			if ((v554 < v407)) {
																				(v422, v423, v424, v425, v426, v427, v428, v429) = (v477, v554, v437, v446, v473, v474, v475, v476);
																				continue 'l162;
																			} else {
																				(v454, v455) = (v475, v476);
																				break 'b153;
																			}
																		} else {
																			(v454, v455) = (v475, v476);
																			break 'b153;
																		}
																	} else {
																		(v454, v455) = (v475, v476);
																		break 'b153;
																	}
																}
															} else {
																(v454, v455) = (splat(0u32 as u32), splat(v405 as u32));
																break 'b153;
															}
														} else {
															(v454, v455) = (splat(0u32 as u32), splat(v405 as u32));
															break 'b153;
														}
													}
													v456 = bic_r(v400, v142);
													v457 = any(&v456);
													if v457 {
														'b189: {
															v563 = cgt_r(v454, splat(8u32 as u32));
															v564 = and_r(v456, v563);
															v565 = any(&v564);
															if v565 {
																{ let a = [(v229.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v564); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																(((v113 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v572 = orr_r(v142, v564);
																v575 = v572;
																break 'b189;
															} else {
																v575 = v142;
																break 'b189;
															}
														}
														v576 = bic_r(v456, v575);
														v577 = any(&v576);
														if v577 {
															v580 = (l64(cat_w(v455, R([vdupq_n_u32(0); 2])))[first(&v576) & 7] as u64);
															v581 = id7eb99bc5f9c8526(cx, fp.wrapping_add(31744), v576[0], v576[1], v112, 15u32, v580);
															if ((!v581)) {
																v585 = orr_r(v575, v576);
																v393 = v585;
																break 'b92;
															} else {
																if v577 {
																	v588 = (((v174 as u64)) as *const u32).read_unaligned();
																	v589 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v576[0], v576[1], v87, v588);
																	(v592, v593) = (v576, 0u32);
																	'l244: loop {
																		'b264: {
																			v594 = any(&v592);
																			if v594 {
																				v608 = clt_r(splat(v593 as u32), v397);
																				v609 = and_r(v592, v608);
																				v610 = any(&v609);
																				if v610 {
																					(((v589.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v593)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																					v618 = bic_r(v609, v575);
																					v619 = any(&v618);
																					if v619 {
																						v622 = v593.wrapping_add(1u32);
																						(v592, v593) = (v618, v622);
																						continue 'l244;
																					} else {
																						break 'b264;
																					}
																				} else {
																					break 'b264;
																				}
																			} else {
																				break 'b264;
																			}
																		}
																		'b276: {
																			v596 = bic_r(v576, v575);
																			if any(&v596) { (((v589.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v397)[last(&v596)] as u32)); }
																			v599 = (words2(v402)[first(&v596) & 7] as u32);
																			if any(&v596) { (((v589.wrapping_add(((v599 as u64))) as u64)) as *mut u32).write_unaligned((words2(v454)[last(&v596)] as u32)); }
																			v604 = v599.wrapping_add(4u32).wrapping_add(160u32);
																			v605 = any(&v596);
																			if v605 {
																				if ((0u32 < v407)) {
																					(v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v596, 0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v66 { u32::MAX } else { 0 }), splat(v54 as u32), splat(v604 as u32));
																					'l280: loop {
																						'b287: {
																							v635 = (((base_on(&v625, (v149.wrapping_add(524u64) as u64)) as u64)) as *const u32).read_unaligned();
																							v640 = (((base_on(&v625, (v149.wrapping_add(((v635.wrapping_add(4u32.wrapping_mul(v626)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																							v641 = bsl_r(v625, splat(v640 as u32), v627);
																							v642 = v640;
																							v644 = (((base_on(&v625, (v149.wrapping_add(488u64) as u64)) as u64)) as *const u32).read_unaligned();
																							v649 = (((base_on(&v625, (v149.wrapping_add(((v644.wrapping_add(4u32.wrapping_mul(v642)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																							v650 = bsl_r(v625, splat(v649 as u32), v628);
																							v651 = v649;
																							v655 = (((base_on(&v625, (v149.wrapping_add(((v651.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																							v656 = any(&v625);
																							if v656 {
																								if ((1u32 < v655)) {
																									(v666, v667, v668, v669, v670, v671, v672) = (v625, 1u32, v629, v630, v631, v632, v633);
																									'l288: loop {
																										'b295: {
																											v673 = i5d681ca35636da3a(cx, fp.wrapping_add(31744), v666[0], v666[1], v149, v158, v167, v626, v667);
																											if ((v673 == 0u32)) {
																												(v689, v690, v691, v692, v693) = (v668, v669, v670, v671, v672);
																												break 'b295;
																											} else {
																												v698 = id17035734112b1da(cx, fp.wrapping_add(31744), v666[0], v666[1], v149, v158, v167, v626, v667, v673);
																												if ((!v698)) {
																													(v689, v690, v691, v692, v693) = (v668, v669, v670, v671, v672);
																													break 'b295;
																												} else {
																													v702 = any(&v666);
																													if v702 {
																														'b310: {
																															v704 = v673.wrapping_sub(1u32);
																															v705 = (v704 & 255u32);
																															v706 = bsl_r(v666, v402, v668);
																															v707 = (words2(v706)[first(&v666) & 7] as u32);
																															v708 = v707.wrapping_add(4u32);
																															v710 = add_r(splat(v708 as u32), mul_r(splat(20u32 as u32), v669));
																															v715 = (((v101.wrapping_add((((5u32.wrapping_add(v705) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v716 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v666[0], v666[1], v87, v715);
																															v718 = (((v716.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															v719 = (v718 == 810440018u32);
																															v720 = bsl_r(v666, splat(if v719 { u32::MAX } else { 0 }), v670);
																															v721 = v719;
																															if v721 {
																																v725 = (((v716.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																v726 = bsl_r(v666, splat(v725 as u32), v671);
																																v730 = v726;
																																break 'b310;
																															} else {
																																v728 = bsl_r(v666, splat(0u32 as u32), v671);
																																v730 = v728;
																																break 'b310;
																															}
																														}
																														(v732, v733) = (v666, splat(16u32 as u32));
																														'l311: loop {
																															'b316: {
																																v734 = any(&v732);
																																if v734 {
																																	v763 = clt_r(v733, mul_r(splat(2u32 as u32), v730));
																																	v764 = and_r(v732, v763);
																																	v765 = any(&v764);
																																	if v765 {
																																		v769 = bsl_r(v764, mul_r(v733, splat(2u32 as u32)), v733);
																																		v770 = bic_r(v764, v575);
																																		(v732, v733) = (v770, v769);
																																		continue 'l311;
																																	} else {
																																		break 'b316;
																																	}
																																} else {
																																	break 'b316;
																																}
																															}
																															v736 = bic_r(v666, v575);
																															v737 = add_r(v710, splat(0u32 as u32));
																															{ let i = words2(v737); stj_u32(v736, splat(v705 as u32), |j| ((0u64.wrapping_add((v589 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v741 = add_r(v710, splat(4u32 as u32));
																															v743 = add64(splat64(v589 as u64), cat_w(v741, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v741); stj_u32(v736, splat(v704.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v589 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v746 = add_r(v710, splat(8u32 as u32));
																															{ let i = words2(v746); stj_u32(v736, v733, |j| ((0u64.wrapping_add((v589 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v750 = add_r(v710, splat(12u32 as u32));
																															{ let i = words2(v750); stj_u32(v736, v672, |j| ((0u64.wrapping_add((v589 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v754 = add_r(v710, splat(16u32 as u32));
																															v756 = add64(splat64(v589 as u64), cat_w(v754, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v754); stj_u32(v736, add_r(v672, mul_r(splat(4u32 as u32), v733)), |j| ((0u64.wrapping_add((v589 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v773, v774) = (v736, 0u32);
																															'l317: loop {
																																'b322: {
																																	v775 = any(&v773);
																																	if v775 {
																																		v786 = clt_r(splat(v774 as u32), v733);
																																		v787 = and_r(v773, v786);
																																		v788 = any(&v787);
																																		if v788 {
																																			v791 = 4u32.wrapping_mul(v774);
																																			v792 = add_r(v672, splat(v791 as u32));
																																			{ let i = words2(v792); stj_u32(v787, splat(0u32 as u32), |j| ((0u64.wrapping_add((v589 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v796 = bic_r(v787, v575);
																																			v797 = any(&v796);
																																			if v797 {
																																				v800 = v774.wrapping_add(1u32);
																																				(v773, v774) = (v796, v800);
																																				continue 'l317;
																																			} else {
																																				break 'b322;
																																			}
																																		} else {
																																			break 'b322;
																																		}
																																	} else {
																																		break 'b322;
																																	}
																																}
																																v777 = bic_r(v736, v575);
																																v781 = bsl_r(v777, add_r(v672, mul_r(splat(4u32 as u32), add_r(v733, v730))), v672);
																																v783 = bsl_r(v777, add_r(v669, splat(1u32 as u32)), v669);
																																(v689, v690, v691, v692, v693) = (v706, v783, v720, v730, v781);
																																break 'b295;
																															}
																														}
																													} else {
																														(v689, v690, v691, v692, v693) = (v668, v669, v670, v671, v672);
																														break 'b295;
																													}
																												}
																											}
																										}
																										v694 = bic_r(v666, v575);
																										v695 = any(&v694);
																										if v695 {
																											v803 = v667.wrapping_add(1u32);
																											if v695 {
																												if ((v803 < v655)) {
																													(v666, v667, v668, v669, v670, v671, v672) = (v694, v803, v689, v690, v691, v692, v693);
																													continue 'l288;
																												} else {
																													(v676, v677, v678, v679, v680) = (v689, v690, v691, v692, v693);
																													break 'b287;
																												}
																											} else {
																												(v676, v677, v678, v679, v680) = (v689, v690, v691, v692, v693);
																												break 'b287;
																											}
																										} else {
																											(v676, v677, v678, v679, v680) = (v689, v690, v691, v692, v693);
																											break 'b287;
																										}
																									}
																								} else {
																									(v676, v677, v678, v679, v680) = (v629, v630, v631, v632, v633);
																									break 'b287;
																								}
																							} else {
																								(v676, v677, v678, v679, v680) = (v629, v630, v631, v632, v633);
																								break 'b287;
																							}
																						}
																						v681 = bic_r(v625, v575);
																						v682 = any(&v681);
																						if v682 {
																							v811 = v626.wrapping_add(1u32);
																							if v682 {
																								if ((v811 < v407)) {
																									(v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v681, v811, v641, v650, v676, v677, v678, v679, v680);
																									continue 'l280;
																								} else {
																									break 'b276;
																								}
																							} else {
																								break 'b276;
																							}
																						} else {
																							break 'b276;
																						}
																					}
																				} else {
																					break 'b276;
																				}
																			} else {
																				break 'b276;
																			}
																		}
																		v658 = bic_r(v596, v575);
																		v659 = any(&v658);
																		if v659 {
																			(((v235 as u64)) as *mut u32).write_unaligned((words2(v397)[last(&v658)] as u32));
																			v393 = v575;
																			break 'b92;
																		} else {
																			v393 = v575;
																			break 'b92;
																		}
																	}
																} else {
																	v393 = v575;
																	break 'b92;
																}
															}
														} else {
															v393 = v575;
															break 'b92;
														}
													} else {
														v393 = v142;
														break 'b92;
													}
												}
											} else {
												v393 = v142;
												break 'b92;
											}
										}
										v394 = bic_r(v332, v393);
										(v242, v243) = (v394, v393);
										break 'b38;
									} else {
										(v242, v243) = (v269, v142);
										break 'b38;
									}
								} else {
									(v242, v243) = (v143, v142);
									break 'b38;
								}
							} else {
								(v242, v243) = (v143, v142);
								break 'b38;
							}
						}
						v244 = any(&v242);
						if v244 {
							'b54: {
								if v244 {
									(v824, v825, v826, v827) = (v242, 0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l53: loop {
										'b73: {
											v828 = any(&v824);
											if v828 {
												if ((0u32 < v169)) {
													(v836, v837, v838) = (v824, 0u32, splat(0u32 as u32));
													'l81: loop {
														'b106: {
															v839 = i7c0307499f9ebde4(cx, fp.wrapping_add(31744), v836[0], v836[1], v87, v149, v152, v155, v158, v170, v161, v164, v837, v165, v167);
															v840 = cne_r(v839, splat(4294967295u32 as u32));
															v841 = v840;
															v842 = and_r(v836, v841);
															v843 = any(&v842);
															if v843 {
																v859 = i273046b869955d28(cx, fp.wrapping_add(31744), v842[0], v842[1], v149, v158, v161, v837, v165);
																v861 = bsl_r(v842, splat(if ((v859 == v825)) { u32::MAX } else { 0 }), v840);
																v864 = v861;
																break 'b106;
															} else {
																v864 = v840;
																break 'b106;
															}
														}
														'b136: {
															v865 = v864;
															v866 = and_r(v836, v865);
															v867 = any(&v866);
															if v867 {
																v869 = (words2(v839)[first(&v866) & 7] as u32);
																v870 = iaf9e52f29bd837b4(cx, fp.wrapping_add(31744), v866[0], v866[1], v164, v869);
																v872 = bsl_r(v866, add_r(v838, splat(v870 as u32)), v838);
																v875 = v872;
																break 'b136;
															} else {
																v875 = v838;
																break 'b136;
															}
														}
														v876 = bic_r(v836, v243);
														v877 = any(&v876);
														if v877 {
															v879 = v837.wrapping_add(1u32);
															if v877 {
																if ((v879 < v169)) {
																	(v836, v837, v838) = (v876, v879, v875);
																	continue 'l81;
																} else {
																	v845 = v875;
																	break 'b73;
																}
															} else {
																v845 = v875;
																break 'b73;
															}
														} else {
															v845 = v875;
															break 'b73;
														}
													}
												} else {
													v845 = splat(0u32 as u32);
													break 'b73;
												}
											} else {
												v845 = splat(0u32 as u32);
												break 'b73;
											}
										}
										'b97: {
											v846 = bic_r(v824, v243);
											v848 = ceq_r(v845, splat(0u32 as u32));
											v849 = and_r(v846, v848);
											v850 = bic_r(v846, v849);
											v851 = bic_r(v850, v243);
											v852 = any(&v851);
											if v852 {
												v891 = (((v101.wrapping_add((((5u32.wrapping_add(v825) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v892 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v851[0], v851[1], v87, v891);
												v893 = (words2(v845)[first(&v851) & 7] as u32);
												v894 = i2e5a1d5af4fecb9a(cx, fp.wrapping_add(31744), v851[0], v851[1], v892, v893);
												v896 = ceq_r(v894, splat(4294967295u32 as u32));
												v897 = and_r(v851, v896);
												v898 = bic_r(v851, v896);
												v900 = bsl_r(v898, v894, bsl_r(v897, splat(268435455u32 as u32), v826));
												if v852 {
													if ((0u32 < v169)) {
														(v907, v908, v909, v910) = (v851, 0u32, v900, v827);
														'l124: loop {
															'b156: {
																v911 = i7c0307499f9ebde4(cx, fp.wrapping_add(31744), v907[0], v907[1], v87, v149, v152, v155, v158, v170, v161, v164, v908, v165, v167);
																v912 = ceq_r(v911, splat(4294967295u32 as u32));
																v913 = v912;
																v914 = bic_r(v907, v913);
																v915 = any(&v914);
																if v915 {
																	v922 = i273046b869955d28(cx, fp.wrapping_add(31744), v914[0], v914[1], v149, v158, v161, v908, v165);
																	v924 = bsl_r(v914, splat(if ((v922 != v825)) { u32::MAX } else { 0 }), v912);
																	v927 = v924;
																	break 'b156;
																} else {
																	v927 = v912;
																	break 'b156;
																}
															}
															'b180: {
																v928 = v927;
																v929 = bic_r(v907, v928);
																v930 = any(&v929);
																if v930 {
																	v932 = (words2(v911)[first(&v929) & 7] as u32);
																	v933 = iaf9e52f29bd837b4(cx, fp.wrapping_add(31744), v929[0], v929[1], v164, v932);
																	v935 = bsl_r(v929, splat(if ((v933 == 0u32)) { u32::MAX } else { 0 }), v927);
																	v938 = v935;
																	break 'b180;
																} else {
																	v938 = v927;
																	break 'b180;
																}
															}
															'b206: {
																v939 = v938;
																v940 = and_r(v907, v939);
																v941 = bic_r(v907, v940);
																v942 = bic_r(v941, v243);
																v943 = any(&v942);
																if v943 {
																	v948 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v911), splat(3u32 as u32))));
																	{ let i = words2(v948); stj_u32(v942, v909, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v953 = cne_r(v909, splat(268435455u32 as u32));
																	v954 = and_r(v942, v953);
																	v955 = any(&v954);
																	if v955 {
																		v963 = (words2(v911)[first(&v954) & 7] as u32);
																		v964 = iaf9e52f29bd837b4(cx, fp.wrapping_add(31744), v954[0], v954[1], v164, v963);
																		v966 = bsl_r(v954, add_r(v909, splat(v964 as u32)), v909);
																		v967 = iaf9e52f29bd837b4(cx, fp.wrapping_add(31744), v954[0], v954[1], v164, v963);
																		v970 = bsl_w(v954, add64(v910, splat64(((v967 as u64)) as u64)), v910);
																		(v958, v959) = (v966, v970);
																		break 'b206;
																	} else {
																		(v958, v959) = (v909, v910);
																		break 'b206;
																	}
																} else {
																	(v958, v959) = (v909, v910);
																	break 'b206;
																}
															}
															v960 = bic_r(v907, v243);
															v961 = any(&v960);
															if v961 {
																v973 = v908.wrapping_add(1u32);
																if v961 {
																	if ((v973 < v169)) {
																		(v907, v908, v909, v910) = (v960, v973, v958, v959);
																		continue 'l124;
																	} else {
																		(v903, v904) = (v900, v959);
																		break 'b97;
																	}
																} else {
																	(v903, v904) = (v900, v959);
																	break 'b97;
																}
															} else {
																(v903, v904) = (v900, v959);
																break 'b97;
															}
														}
													} else {
														(v903, v904) = (v900, v827);
														break 'b97;
													}
												} else {
													(v903, v904) = (v900, v827);
													break 'b97;
												}
											} else {
												(v903, v904) = (v826, v827);
												break 'b97;
											}
										}
										v905 = any(&v846);
										if v905 {
											v981 = v825.wrapping_add(1u32);
											if v905 {
												if ((v981 < 8u32)) {
													(v824, v825, v826, v827) = (v846, v981, v903, v904);
													continue 'l53;
												} else {
													v830 = v904;
													break 'b54;
												}
											} else {
												v830 = v904;
												break 'b54;
											}
										} else {
											v830 = v904;
											break 'b54;
										}
									}
								} else {
									v830 = splat64(0u64 as u64);
									break 'b54;
								}
							}
							v831 = bic_r(v242, v243);
							v832 = any(&v831);
							if v832 {
								'b86: {
									if v832 {
										if ((0u32 < v169)) {
											(v991, v992, v993, v994, v995) = (v831, 0u32, splat(v54 as u32), splat(v54 as u32), splat(v193 as u32));
											'l98: loop {
												'b127: {
													v996 = icc13b729296c8c1a(cx, fp.wrapping_add(31744), v991[0], v991[1], v149, v158, v161, v992, v165, v167);
													if ((v996 == 4294967295u32)) {
														(v1008, v1009, v1010) = (v993, v994, v995);
														break 'b127;
													} else {
														v1015 = i10e748df6dfd7646(cx, fp.wrapping_add(31744), v991[0], v991[1], v149, v158, v161, v992, v165);
														if ((!v1015)) {
															(v1008, v1009, v1010) = (v993, v994, v995);
															break 'b127;
														} else {
															v1019 = any(&v991);
															if v1019 {
																v1022 = (((v161.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v1023 = bsl_r(v991, splat(v1022 as u32), v993);
																v1028 = bsl_r(v991, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1023, splat(v992 as u32)), splat(3u32 as u32)))), v994);
																v1030 = add64(splat64(v161 as u64), cat_w(v1028, R([vdupq_n_u32(0); 2])));
																{ let i = words2(v1028); stj_u32(v991, orr_r(splat(1610612736u32 as u32), v995), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v1034 = bsl_r(v991, add_r(v995, splat(1u32 as u32)), v995);
																(v1008, v1009, v1010) = (v1023, v1028, v1034);
																break 'b127;
															} else {
																(v1008, v1009, v1010) = (v993, v994, v995);
																break 'b127;
															}
														}
													}
												}
												v1011 = bic_r(v991, v243);
												v1012 = any(&v1011);
												if v1012 {
													v1037 = v992.wrapping_add(1u32);
													if v1012 {
														if ((v1037 < v169)) {
															(v991, v992, v993, v994, v995) = (v1011, v1037, v1008, v1009, v1010);
															continue 'l98;
														} else {
															v999 = v1010;
															break 'b86;
														}
													} else {
														v999 = v1010;
														break 'b86;
													}
												} else {
													v999 = v1010;
													break 'b86;
												}
											}
										} else {
											v999 = splat(v193 as u32);
											break 'b86;
										}
									} else {
										v999 = splat(v193 as u32);
										break 'b86;
									}
								}
								v1000 = bic_r(v831, v243);
								v1001 = any(&v1000);
								if v1001 {
									'b131: {
										(((v229.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v999)[last(&v1000)] as u32));
										if v1001 {
											(v1049, v1050, v1051, v1052, v1053, v1054) = (v1000, 0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v830);
											'l130: loop {
												'b161: {
													v1055 = any(&v1049);
													if v1055 {
														if ((0u32 < v169)) {
															(v1063, v1064, v1065) = (v1049, 0u32, splat(0u32 as u32));
															'l171: loop {
																'b194: {
																	v1066 = icc13b729296c8c1a(cx, fp.wrapping_add(31744), v1063[0], v1063[1], v149, v158, v161, v1064, v165, v167);
																	if ((v1066 == v1050)) {
																		v1083 = i10e748df6dfd7646(cx, fp.wrapping_add(31744), v1063[0], v1063[1], v149, v158, v161, v1064, v165);
																		if ((!v1083)) {
																			v1088 = bsl_r(v1063, add_r(v1065, splat(1u32 as u32)), v1065);
																			v1091 = v1088;
																			break 'b194;
																		} else {
																			v1091 = v1065;
																			break 'b194;
																		}
																	} else {
																		v1091 = v1065;
																		break 'b194;
																	}
																}
																v1092 = bic_r(v1063, v243);
																v1093 = any(&v1092);
																if v1093 {
																	v1095 = v1064.wrapping_add(1u32);
																	if v1093 {
																		if ((v1095 < v169)) {
																			(v1063, v1064, v1065) = (v1092, v1095, v1091);
																			continue 'l171;
																		} else {
																			v1069 = v1091;
																			break 'b161;
																		}
																	} else {
																		v1069 = v1091;
																		break 'b161;
																	}
																} else {
																	v1069 = v1091;
																	break 'b161;
																}
															}
														} else {
															v1069 = splat(0u32 as u32);
															break 'b161;
														}
													} else {
														v1069 = splat(0u32 as u32);
														break 'b161;
													}
												}
												'b185: {
													v1070 = bic_r(v1049, v243);
													v1072 = ceq_r(v1069, splat(0u32 as u32));
													v1073 = and_r(v1070, v1072);
													v1074 = bic_r(v1070, v1073);
													v1075 = bic_r(v1074, v243);
													v1076 = any(&v1075);
													if v1076 {
														v1107 = (((v101.wrapping_add((((5u32.wrapping_add(v1050) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v1108 = ie1a04c412fb097b9(cx, fp.wrapping_add(31744), v1075[0], v1075[1], v87, v1107);
														v1109 = (words2(v1069)[first(&v1075) & 7] as u32);
														v1110 = i2e5a1d5af4fecb9a(cx, fp.wrapping_add(31744), v1075[0], v1075[1], v1108, v1109);
														v1112 = ceq_r(v1110, splat(4294967295u32 as u32));
														v1113 = and_r(v1075, v1112);
														v1114 = bic_r(v1075, v1112);
														v1116 = bsl_r(v1114, v1110, bsl_r(v1113, splat(268435455u32 as u32), v1051));
														if v1076 {
															if ((0u32 < v169)) {
																(v1125, v1126, v1127, v1128, v1129, v1130) = (v1075, 0u32, v1052, v1053, v1116, v1054);
																'l209: loop {
																	'b237: {
																		v1131 = icc13b729296c8c1a(cx, fp.wrapping_add(31744), v1125[0], v1125[1], v149, v158, v161, v1126, v165, v167);
																		if ((v1131 != v1050)) {
																			(v1139, v1140, v1141, v1142) = (v1127, v1128, v1129, v1130);
																			break 'b237;
																		} else {
																			v1147 = i10e748df6dfd7646(cx, fp.wrapping_add(31744), v1125[0], v1125[1], v149, v158, v161, v1126, v165);
																			if v1147 {
																				(v1139, v1140, v1141, v1142) = (v1127, v1128, v1129, v1130);
																				break 'b237;
																			} else {
																				v1150 = any(&v1125);
																				if v1150 {
																					v1153 = (((v161.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1154 = bsl_r(v1125, splat(v1153 as u32), v1127);
																					v1159 = bsl_r(v1125, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1154, splat(v1126 as u32)), splat(3u32 as u32)))), v1128);
																					v1161 = add64(splat64(v161 as u64), cat_w(v1159, R([vdupq_n_u32(0); 2])));
																					{ let i = words2(v1159); stj_u32(v1125, orr_r(splat(1610612736u32 as u32), v1129), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1165 = cne_r(v1129, splat(268435455u32 as u32));
																					v1166 = and_r(v1125, v1165);
																					v1168 = bsl_r(v1166, add_r(v1129, splat(1u32 as u32)), v1129);
																					v1170 = bsl_w(v1166, add64(v1130, splat64(1u64 as u64)), v1130);
																					(v1139, v1140, v1141, v1142) = (v1154, v1159, v1168, v1170);
																					break 'b237;
																				} else {
																					(v1139, v1140, v1141, v1142) = (v1127, v1128, v1129, v1130);
																					break 'b237;
																				}
																			}
																		}
																	}
																	v1143 = bic_r(v1125, v243);
																	v1144 = any(&v1143);
																	if v1144 {
																		v1173 = v1126.wrapping_add(1u32);
																		if v1144 {
																			if ((v1173 < v169)) {
																				(v1125, v1126, v1127, v1128, v1129, v1130) = (v1143, v1173, v1139, v1140, v1141, v1142);
																				continue 'l209;
																			} else {
																				(v1119, v1120, v1121, v1122) = (v1116, v1139, v1140, v1142);
																				break 'b185;
																			}
																		} else {
																			(v1119, v1120, v1121, v1122) = (v1116, v1139, v1140, v1142);
																			break 'b185;
																		}
																	} else {
																		(v1119, v1120, v1121, v1122) = (v1116, v1139, v1140, v1142);
																		break 'b185;
																	}
																}
															} else {
																(v1119, v1120, v1121, v1122) = (v1116, v1052, v1053, v1054);
																break 'b185;
															}
														} else {
															(v1119, v1120, v1121, v1122) = (v1116, v1052, v1053, v1054);
															break 'b185;
														}
													} else {
														(v1119, v1120, v1121, v1122) = (v1051, v1052, v1053, v1054);
														break 'b185;
													}
												}
												v1123 = any(&v1070);
												if v1123 {
													v1181 = v1050.wrapping_add(1u32);
													if v1123 {
														if ((v1181 < 8u32)) {
															(v1049, v1050, v1051, v1052, v1053, v1054) = (v1070, v1181, v1119, v1120, v1121, v1122);
															continue 'l130;
														} else {
															v1057 = v1122;
															break 'b131;
														}
													} else {
														v1057 = v1122;
														break 'b131;
													}
												} else {
													v1057 = v1122;
													break 'b131;
												}
											}
										} else {
											v1057 = v830;
											break 'b131;
										}
									}
									v1058 = bic_r(v1000, v243);
									v1059 = any(&v1058);
									if v1059 {
										v1189 = v229.wrapping_add(344u64);
										v1190 = (((v1189 as u64)) as *const u64).read_unaligned();
										(((v1189 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1190 as u64), v1057))[last(&v1058)] as u64));
										return ;
									} else {
										return ;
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
	}
}

/// `wv_port`, called.
pub(super) unsafe extern "C" fn i9784cd0e022d6903(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v24: u32;
	let mut v26: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v15 = ifd11905c617d7125(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v26 = (((v24 as i32)) < (0i64 as i32));
		if v26 {
			v28 = i8efaa92d1dc68cd0(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, a2, a3, a4);
			v29 = (v28 == 4294967295u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v26;
			break 'b3;
		}
	}
	'b6: {
		if v32 {
			v36 = 2147483648u32;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	return ((v15 | v36));
}

/// `sk_vput`, called.
pub(super) unsafe extern "C" fn i97c8c2f78560987a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v13: R<2>;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v36: R<4>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v10); stj_u8(v22, and_r(lo::<2, 4>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 2])));
		stg_u8_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v13, 1, v2, and_r(lo::<2, 4>(v9), splat(0xff)));
		return v14;
	}
}

/// `anti_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn i97f4508c02c7f94a(cx: Cx) {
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
	id9104723907c5f1e(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `src_get`, called.
pub(super) unsafe extern "C" fn i980a2c880a66bcb7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: i64;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v64: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = { let c0: R<2> = splat(a2 as u32); i6df3337434839141(cx, fp.wrapping_add(13312), v13[0], v13[1], v16[0], v16[1], v16[2], v16[3], a1[0], a1[1], c0[0], c0[1]) };
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = fla((fp as u64).wrapping_add(7680), 80);
				v26 = fla((fp as u64).wrapping_add(7168), 4);
				v64 = (fp as u64).wrapping_add(7168);
				v27 = fla((fp as u64).wrapping_add(7424), 1);
				v28 = fla((fp as u64).wrapping_add(10240), 80);
				i015121992f053203(cx, fp.wrapping_add(13312), v22[0], v22[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v64, v27[0], v27[1], v27[2], v27[3]);
				v30 = fla((fp as u64).wrapping_add(29184), 80);
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(29184), &v22, 80);
				cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(10240), &v22, 80);
				v33 = cne_r(ld_u8(((fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v34 = v33;
				v35 = and_r(v22, v34);
				v36 = bic_r(v22, v34);
				v37 = any(&v35);
				if v37 {
					v43 = lda_u32(add64(a0, splat64(192u64 as u64)), v35);
					v44 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r))));
					v45 = id19c0c243d6e9774(cx, fp.wrapping_add(23040), v35[0], v35[1], a0[0], a0[1], a0[2], a0[3], v43[0], v43[1], v44[0], v44[1]);
					v46 = fla((fp as u64).wrapping_add(19712), 80);
					ib82160de1abc9cf1(cx, fp.wrapping_add(23040), v35[0], v35[1], a0[0], a0[1], a0[2], a0[3], v45[0], v45[1]);
					v48 = fla((fp as u64).wrapping_add(31744), 80);
					cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(31744), &v35, 80);
					v50 = { let c0: R<2> = splat(a2 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(23040), v35[0], v35[1], v46[0], v46[1], v46[2], v46[3], v44[0], v44[1], c0[0], c0[1]) };
					v53 = v50;
					break 'b9;
				} else {
					v53 = splat64(v7 as u64);
					break 'b9;
				}
			}
			'b12: {
				v54 = any(&v36);
				if v54 {
					v56 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r))));
					v57 = { let c0: R<2> = splat(a2 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(13312), v36[0], v36[1], v25[0], v25[1], v25[2], v25[3], v56[0], v56[1], c0[0], c0[1]) };
					v58 = bsl_w(v36, v57, v53);
					v61 = v58;
					break 'b12;
				} else {
					v61 = v53;
					break 'b12;
				}
			}
			v62 = bsl_w(v22, v61, v21);
			v40 = v62;
			break 'b8;
		} else {
			v40 = v21;
			break 'b8;
		}
	}
	return v40;
}

/// `sk_label_slot`, called.
pub(super) unsafe extern "C" fn i981e926d5dbd5f7d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v24: bool;
	let mut v33: i64;
	let mut v34: bool;
	let mut v37: bool;
	let mut v26: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v44: u64;
	let mut v45: i64;
	let mut v46: bool;
	let mut v49: i64;
	let mut v50: bool;
	let mut v53: bool;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v13 = ((v11 as u32)).wrapping_sub(1u32);
		v15 = if8af43e2f46016c2(cx, fp.wrapping_add(2560), v1[0], v1[1], 0u64, 0u32, ((a1 as u64)));
		v17 = (((v15 as u32)) & v13);
		v18 = a0.wrapping_add(18768u64);
		v22 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
		v23 = (((v22 as u64)) as *const i64).read_unaligned();
		v24 = (v23 != (-1i64 as i64));
		if v24 {
			v33 = (((v22 as u64)) as *const i64).read_unaligned();
			v34 = (v33 != a1);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v24;
			break 'b3;
		}
	}
	'b7: {
		if v37 {
			v26 = v17;
			'l6: loop {
				v28 = (v26.wrapping_add(1u32) & v13);
				v29 = any(&v1);
				if v29 {
					'b12: {
						v44 = v18.wrapping_add((((v28 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						v46 = (v45 != (-1i64 as i64));
						if v46 {
							v49 = (((v44 as u64)) as *const i64).read_unaligned();
							v50 = (v49 != a1);
							v53 = v50;
							break 'b12;
						} else {
							v53 = v46;
							break 'b12;
						}
					}
					if v53 {
						v26 = v28;
						continue 'l6;
					} else {
						v31 = v28;
						break 'b7;
					}
				} else {
					v31 = v28;
					break 'b7;
				}
			}
		} else {
			v31 = v17;
			break 'b7;
		}
	}
	return v31;
}

/// `delta_batch_in`'s chunk of every lane.
pub(super) unsafe fn i983241f89ae808da(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	icbfb3848f304bc13(cx, fp.wrapping_add(1536), v1[0], v1[1], v40[0], v40[1]);
	return;
}

/// `wv_xval`, called.
pub(super) unsafe extern "C" fn i988839d1dbed7b5b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v8: i64;
	let mut v12: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	'b3: {
		v1 = k;
		v8 = 0i64;
		v12 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v15 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v1, a2), 1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v22 = add_r(a2, splat(4u32 as u32));
			v25 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v18, v22), 1);
			v26 = i15c87167cb8ace8e(cx, fp.wrapping_add(9216), v18[0], v18[1], a0, a1[0], a1[1], v25[0], v25[1]);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v8 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v32 = add_r(a2, splat(8u32 as u32));
			v35 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v19, v32), 1);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 2]));
			v37 = add_r(a2, splat(12u32 as u32));
			v40 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v19, v37), 1);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `wv_step`, called.
pub(super) unsafe extern "C" fn i98958ed5dd06083e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v17: R<2>;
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
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: u32;
	v2 = k;
	v12 = lda_u32_o(add64(a0, splat64(488u64 as u64)), v2);
	v17 = lda_u32_o(add64(a0, cat_w(add_r(v12, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
	v21 = lda_u32_o(add64(a0, cat_w(add_r(v17, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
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
					v42 = lda_u32(add64(a0, cat_w(add_r(v26, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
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

/// `runs_net`, called.
pub(super) unsafe extern "C" fn i994f8d6ab997b7c0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64_o(add64(a0, splat64(608u64 as u64)), v1);
			v18 = lda_u32_o(add64(a0, add64(v12, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v1);
			v19 = ic44885f254d4ccc8(cx, fp.wrapping_add(1024), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v18[0], v18[1]);
			v23 = v19;
			break 'b3;
		} else {
			v21 = ie5c7c7ccedfca8b2(cx, fp.wrapping_add(0), v1[0], v1[1], v5, a1[0], a1[1]);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe extern "C" fn i999a02521d33d465(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v46: R<4>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<2, 4>(v17);
			v20 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
			v21 = R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v23 = orr_r(v21, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v24 = R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v26 = orr_r(v24, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
			v36 = eor_r(v32, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
			v38 = eor_r(v34, R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v40 = eor_r(v36, R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 2]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = ie74ed2f3f2d6368a(cx, fp.wrapping_add(0), v4[0], v4[1], v11, a1, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3]);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `merge_encplan_inner`, called.
pub(super) unsafe extern "C" fn i99bc6815f123807e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v142: u64;
	let mut v144: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(56320), v6[0], v6[1]);
	v52 = (fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(56320), v6[0], v6[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56320), v6[0], v6[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v102 = cne_r(v89, splat(0u32 as u32));
				v103 = and_r(v98, v102);
				v104 = orr_r(v97, v103);
				v105 = bic_r(v98, v104);
				v106 = any(&v105);
				if v106 {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(26624);
					ic55cce682c4e3bad(cx, fp.wrapping_add(56320), v105[0], v105[1], v49, v63, v66, false);
					v112 = (fp as u64).wrapping_add(75776);
					core::ptr::copy((v112 as u64) as *const u8, (v110 as u64) as *mut u8, 208);
					core::ptr::copy((v110 as u64) as *const u8, (v109 as u64) as *mut u8, 208);
					v116 = (((v110.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v117 = (fp as u64).wrapping_add(33280);
					v118 = v63.wrapping_add(4u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					v120 = ie1a04c412fb097b9(cx, fp.wrapping_add(56320), v105[0], v105[1], v49, v119);
					v121 = (fp as u64).wrapping_add(35328);
					i9bfe04c43c9cc5c3(cx, fp.wrapping_add(56320), v105[0], v105[1], v120, v116);
					v123 = (fp as u64).wrapping_add(59392);
					core::ptr::copy((v123 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
					core::ptr::copy((v121 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					v126 = (((v118 as u64)) as *const u32).read_unaligned();
					v127 = ie1a04c412fb097b9(cx, fp.wrapping_add(56320), v105[0], v105[1], v49, v126);
					v128 = (fp as u64).wrapping_add(37632);
					v130 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = ie1a04c412fb097b9(cx, fp.wrapping_add(56320), v105[0], v105[1], v49, v130);
					v132 = (fp as u64).wrapping_add(56320);
					core::ptr::copy((v117 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v134 = (((v132 as u64)) as *const u64).read_unaligned();
					v136 = (((v134.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = (fp as u64).wrapping_add(40960);
					if646ffe564e7d69c(cx, fp.wrapping_add(56320), v105[0], v105[1], v131, v109, v136);
					v139 = (fp as u64).wrapping_add(81920);
					core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 104);
					core::ptr::copy((v137 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
					v142 = (fp as u64).wrapping_add(44288);
					ie391da092d9b9471(cx, fp.wrapping_add(56320), v105[0], v105[1], v109, v117, v127, v128);
					v144 = (fp as u64).wrapping_add(87552);
					core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 352);
					ifc25fa65a717631f(cx, fp.wrapping_add(56320), v105[0], v105[1], v142, v127, v74);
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

/// `ukl_sg_shuffle_up_u64`, called.
pub(super) unsafe extern "C" fn i99cc72ba5a876c7a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let v = words2(v4); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let v = words2(v12); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `blob_find`, called.
pub(super) unsafe extern "C" fn i99cfe20bf102b693(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v150: R<4>;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: R<4>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v52: R<2>;
	let mut v67: bool;
	let mut v79: bool;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v98: u64;
	let mut v160: u64;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v107: u32;
	let mut v147: R<2>;
	'b3: {
		v3 = k;
		v150 = fla((fp as u64).wrapping_add(0), 4);
		v151 = (fp as u64).wrapping_add(0);
		v152 = a2.wrapping_sub(v151);
		v153 = add64(v150, splat64(v152 as u64));
		v154 = fla((fp as u64).wrapping_add(0), 4);
		v155 = (fp as u64).wrapping_add(0);
		v156 = a3.wrapping_sub(v155);
		v157 = add64(v154, splat64(v156 as u64));
		v10 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = 0i64;
		v19 = fla((fp as u64).wrapping_add(6400), 352);
		v21 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v152 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v152 as u64)).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
		v22 = fla((fp as u64).wrapping_add(17664), 352);
		v23 = (l64(a0)[first(&v3) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			i909e723beae40136(cx, fp.wrapping_add(30208), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], 0u32, v21[0], v21[1], v21[2], v21[3]);
			v30 = fla((fp as u64).wrapping_add(59392), 352);
			cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(59392), &v3, 352);
			break 'b3;
		} else {
			idbc679288e244771(cx, fp.wrapping_add(30208), v3[0], v3[1], v23, a1[0], a1[1], 0u32, v21[0], v21[1], v21[2], v21[3]);
			v34 = fla((fp as u64).wrapping_add(59392), 352);
			cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(59392), &v3, 352);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(17664), &v3, 352);
	v38 = i1817308504ce928b(cx, fp.wrapping_add(30208), v3[0], v3[1], v19[0], v19[1], v19[2], v19[3]);
	(v40, v41, v42, v43, v44, v45, v46, v47) = (v3, v38, splat64(v18 as u64), v10, splat64(v18 as u64), splat64(v18 as u64), splat64(v18 as u64), splat(if v17 { u32::MAX } else { 0 }));
	'l4: loop {
		'b9: {
			v48 = any(&v40);
			if v48 {
				v56 = cne_r(v41, splat(4294967295u32 as u32));
				v57 = and_r(v40, v56);
				v58 = any(&v57);
				if v58 {
					(v63, v64, v65, v66) = (v57, 1u32, splat(if true { u32::MAX } else { 0 }), v42);
					'l10: loop {
						'b15: {
							v67 = any(&v63);
							if v67 {
								'b16: {
									v79 = (v64 < 4u32);
									if v79 {
										v82 = bsl_r(v63, v65, splat(if v79 { u32::MAX } else { 0 }));
										v85 = v82;
										break 'b16;
									} else {
										v85 = splat(if v79 { u32::MAX } else { 0 });
										break 'b16;
									}
								}
								v86 = v85;
								v87 = and_r(v63, v86);
								v88 = any(&v87);
								if v88 {
									v90 = id19c0c243d6e9774(cx, fp.wrapping_add(39936), v87[0], v87[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1]);
									v91 = fla((fp as u64).wrapping_add(36608), 80);
									ib82160de1abc9cf1(cx, fp.wrapping_add(39936), v87[0], v87[1], a0[0], a0[1], a0[2], a0[3], v90[0], v90[1]);
									v93 = fla((fp as u64).wrapping_add(48640), 80);
									cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(48640), &v87, 80);
									v95 = { let c0: R<2> = splat(v64 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(39936), v87[0], v87[1], v91[0], v91[1], v91[2], v91[3], v41[0], v41[1], c0[0], c0[1]) };
									v96 = bsl_w(v87, v95, v66);
									v98 = ((v64 as u64)).wrapping_mul(8u64);
									v160 = v98.wrapping_shl(5u64 as u32);
									v100 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v152 as u64)).wrapping_add((v160 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v152 as u64)).wrapping_add((v160 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
									v102 = bsl_r(v87, eq64(v96, v100), v65);
									v103 = bic_r(v87, v43);
									v104 = any(&v103);
									if v104 {
										v107 = v64.wrapping_add(1u32);
										(v63, v64, v65, v66) = (v103, v107, v102, v96);
										continue 'l10;
									} else {
										(v69, v70) = (v102, v96);
										break 'b15;
									}
								} else {
									(v69, v70) = (v65, v66);
									break 'b15;
								}
							} else {
								(v69, v70) = (v65, v66);
								break 'b15;
							}
						}
						'b21: {
							v71 = bic_r(v57, v43);
							v73 = ceq_r(v69, R([vdupq_n_u32(0); 2]));
							v74 = and_r(v71, v73);
							v75 = bic_r(v71, v74);
							v76 = bic_r(v75, v43);
							v77 = any(&v76);
							if v77 {
								v110 = id19c0c243d6e9774(cx, fp.wrapping_add(39936), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1]);
								v111 = fla((fp as u64).wrapping_add(36608), 80);
								ib82160de1abc9cf1(cx, fp.wrapping_add(39936), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], v110[0], v110[1]);
								v113 = fla((fp as u64).wrapping_add(48640), 80);
								cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(48640), &v76, 80);
								v115 = { let c0: R<2> = splat(4u32 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(39936), v76[0], v76[1], v111[0], v111[1], v111[2], v111[3], v41[0], v41[1], c0[0], c0[1]) };
								v116 = bsl_w(v76, v115, v44);
								{ let v = (lo::<2, 4>(v116)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v156 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v76, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v156 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v119 = add64(v157, splat64(128u64 as u64));
								v120 = id19c0c243d6e9774(cx, fp.wrapping_add(39936), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1]);
								ib82160de1abc9cf1(cx, fp.wrapping_add(39936), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], v120[0], v120[1]);
								cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(48640), &v76, 80);
								v123 = { let c0: R<2> = splat(5u32 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(39936), v76[0], v76[1], v111[0], v111[1], v111[2], v111[3], v41[0], v41[1], c0[0], c0[1]) };
								v124 = bsl_w(v76, v123, v45);
								{ let v = (lo::<2, 4>(v124)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v156 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v76, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v156 as u64)).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v127 = add64(v157, splat64(256u64 as u64));
								v128 = id19c0c243d6e9774(cx, fp.wrapping_add(39936), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1]);
								ib82160de1abc9cf1(cx, fp.wrapping_add(39936), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], v128[0], v128[1]);
								cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(48640), &v76, 80);
								v131 = { let c0: R<2> = splat(6u32 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(39936), v76[0], v76[1], v111[0], v111[1], v111[2], v111[3], v41[0], v41[1], c0[0], c0[1]) };
								v132 = bsl_w(v76, v131, v46);
								{ let v = (lo::<2, 4>(v132)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v156 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v76, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v156 as u64)).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v135 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), v47);
								v136 = orr_r(v43, v76);
								(v139, v140, v141, v142, v143) = (v136, v116, v124, v132, v135);
								break 'b21;
							} else {
								(v139, v140, v141, v142, v143) = (v43, v44, v45, v46, v47);
								break 'b21;
							}
						}
						v144 = bic_r(v57, v139);
						v145 = any(&v144);
						if v145 {
							v147 = i1817308504ce928b(cx, fp.wrapping_add(30208), v144[0], v144[1], v19[0], v19[1], v19[2], v19[3]);
							(v40, v41, v42, v43, v44, v45, v46, v47) = (v144, v147, v70, v139, v140, v141, v142, v143);
							continue 'l4;
						} else {
							(v50, v51) = (v139, v143);
							break 'b9;
						}
					}
				} else {
					(v50, v51) = (v43, v47);
					break 'b9;
				}
			} else {
				(v50, v51) = (v43, v47);
				break 'b9;
			}
		}
		v52 = bic_r(v3, v50);
		return bsl_r(v52, splat(if false { u32::MAX } else { 0 }), v51);
	}
}

/// `wv_doc`, called.
pub(super) unsafe extern "C" fn i99e75c4a7de0168e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64) {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a2);
	v17 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32))));
	v20 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = { let c0: R<2> = (lo::<2, 4>(v20)); i5d43ccd5fd22b4ad(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, c0[0], c0[1]) };
	v25 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32))));
	v28 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v25), 1);
	v31 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32))));
	v34 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v31), 1);
	v36 = { let c0: R<2> = (lo::<2, 4>(v34)); i5d43ccd5fd22b4ad(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, c0[0], c0[1]) };
	v39 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32))));
	v42 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v39), 1);
	v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32))));
	v48 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v45), 1);
	v51 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32))));
	v54 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v51), 1);
	v56 = { let c0: R<2> = (lo::<2, 4>(v54)); i5d43ccd5fd22b4ad(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, c0[0], c0[1]) };
	v57 = fla((fp as u64).wrapping_add(19200), 168);
	stj_u64(v0, add64(v22, v28), |j| (((fp as u64).wrapping_add(19200)).wrapping_add(j as u64 * 168)) as *mut u8);
	v61 = fla((fp as u64).wrapping_add(19208), 168);
	stj_u64(v0, add64(v36, v42), |j| (((fp as u64).wrapping_add(19208)).wrapping_add(j as u64 * 168)) as *mut u8);
	v65 = fla((fp as u64).wrapping_add(19216), 168);
	stj_u64(v0, v56, |j| (((fp as u64).wrapping_add(19216)).wrapping_add(j as u64 * 168)) as *mut u8);
	v67 = fla((fp as u64).wrapping_add(19224), 168);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19224)).wrapping_add(j as u64 * 168)) as *mut u8);
	v69 = ld_u64(((fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	{ let c0: R<4> = add64(v57, splat64(32u64 as u64)); i2ff36f7880f49ce7(cx, fp.wrapping_add(30208), v0[0], v0[1], v69[0], v69[1], v69[2], v69[3], v48[0], v48[1], v48[2], v48[3], c0[0], c0[1], c0[2], c0[3]) };
	v72 = fla((fp as u64).wrapping_add(24576), 168);
	cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((fp as u64).wrapping_add(6400), 168);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((fp as u64).wrapping_add(11776), 168);
	cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `clif_f16_column`, called.
pub(super) unsafe extern "C" fn i9a43700f62befa2c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = a4.wrapping_mul(v16);
		v18 = ic6f0ddecb3d27bbf(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, a2, 0u32);
		v19 = v17.wrapping_add(v18);
		if ((a3 == 0u32)) {
			v32 = v19;
			break 'b3;
		} else {
			'b6: {
				v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v29 = v27.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v29 < 1024u32)) {
					v36 = v29;
					break 'b6;
				} else {
					v36 = 1024u32;
					break 'b6;
				}
			}
			v37 = ic6f0ddecb3d27bbf(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, a2, a3);
			v39 = v19.wrapping_add(v36.wrapping_mul(v37));
			v32 = v39;
			break 'b3;
		}
	}
	return v32;
}

/// `rr_counted`, called.
pub(super) unsafe extern "C" fn i9aa205c20cb72195(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v0 = k;
		v7 = i1e7eb40230bc3275(cx, fp.wrapping_add(2048), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i1e7eb40230bc3275(cx, fp.wrapping_add(2048), v12[0], v12[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `merge_stats_items`'s chunk of every lane.
pub(super) unsafe fn i9af9676d56212165(cx: Cx) {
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
	i690a4da2cd39df07(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

