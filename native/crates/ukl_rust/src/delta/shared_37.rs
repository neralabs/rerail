//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn i9afb729329e33411(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v97 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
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
						v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v148);
						v151 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v151);
						v154 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v155 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v154);
						v157 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v157);
						v160 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v161 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v160);
						v163 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v164 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v163);
						v165 = (((v104 as u64)) as *const u32).read_unaligned();
						v167 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v161.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v170 = (cx.fp as u64).wrapping_add(22528);
						v171 = v101.wrapping_add(56u64);
						v172 = (((v171 as u64)) as *const u32).read_unaligned();
						v173 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v172);
						v174 = v101.wrapping_add(60u64);
						v175 = (((v174 as u64)) as *const u32).read_unaligned();
						v176 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v175);
						v177 = (cx.fp as u64).wrapping_add(24064);
						if43f96b001c56725(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v101, v173, v176, 5u32, v167, 2u32);
						v179 = (cx.fp as u64).wrapping_add(34816);
						core::ptr::copy((v179 as u64) as *const u8, (v177 as u64) as *mut u8, 48);
						core::ptr::copy((v177 as u64) as *const u8, (v170 as u64) as *mut u8, 48);
						if v144 {
							if ((0u32 < v169)) {
								(v184, v185) = (0u32, 0u32);
								'l17: loop {
									'b27: {
										v186 = ib004d0995e6bc186(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v149, v158, v161, v184, v165, v167);
										if ((v186 != 4294967295u32)) {
											v201 = iae43c16c195c2de3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v149, v158, v161, v184, v165);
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
						v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v190);
						v193 = (((v191.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if ((v189 > 0u32)) {
							v221 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v112, 14u32, ((448u32.wrapping_add(32u32.wrapping_mul(v193.wrapping_add(v189))) as u64)));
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
							v229 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v228);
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
															v289 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v246, v87, v288);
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
																		v369 = i99b0eef847ec2bd4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v313, v87, v368);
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
																						v470 = ie4386a9b7156c35c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v464, v149, v158, v167, v423, v465);
																						if ((v470 == 0u32)) {
																							(v485, v486, v487, v488) = (v466, v467, v468, v469);
																							break 'b226;
																						} else {
																							v493 = i2eb60fbad263f2ab(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v464, v149, v158, v167, v423, v465, v470);
																							if ((!v493)) {
																								(v485, v486, v487, v488) = (v466, v467, v468, v469);
																								break 'b226;
																							} else {
																								v497 = any(&v464);
																								if v497 {
																									'b261: {
																										v505 = (((v101.wrapping_add((((5u32.wrapping_add(((v470.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v506 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v464, v87, v505);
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
															v581 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v576, v112, 15u32, v580);
															if ((!v581)) {
																v585 = orr_r(v575, v576);
																v393 = v585;
																break 'b92;
															} else {
																if v577 {
																	v588 = (((v174 as u64)) as *const u32).read_unaligned();
																	v589 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v576, v87, v588);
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
																											v673 = ie4386a9b7156c35c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v666, v149, v158, v167, v626, v667);
																											if ((v673 == 0u32)) {
																												(v689, v690, v691, v692, v693) = (v668, v669, v670, v671, v672);
																												break 'b295;
																											} else {
																												v698 = i2eb60fbad263f2ab(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v666, v149, v158, v167, v626, v667, v673);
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
																															v716 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v666, v87, v715);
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
															v839 = i8c1aba9729ad301e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v836, v87, v149, v152, v155, v158, v170, v161, v164, v837, v165, v167);
															v840 = cne_r(v839, splat(4294967295u32 as u32));
															v841 = v840;
															v842 = and_r(v836, v841);
															v843 = any(&v842);
															if v843 {
																v859 = ie7aa40187026ea8c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v842, v149, v158, v161, v837, v165);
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
																v870 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v866, v164, v869);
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
												v892 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v851, v87, v891);
												v893 = (words2(v845)[first(&v851) & 7] as u32);
												v894 = ibf68183e601ebeb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v851, v892, v893);
												v896 = ceq_r(v894, splat(4294967295u32 as u32));
												v897 = and_r(v851, v896);
												v898 = bic_r(v851, v896);
												v900 = bsl_r(v898, v894, bsl_r(v897, splat(268435455u32 as u32), v826));
												if v852 {
													if ((0u32 < v169)) {
														(v907, v908, v909, v910) = (v851, 0u32, v900, v827);
														'l124: loop {
															'b156: {
																v911 = i8c1aba9729ad301e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v907, v87, v149, v152, v155, v158, v170, v161, v164, v908, v165, v167);
																v912 = ceq_r(v911, splat(4294967295u32 as u32));
																v913 = v912;
																v914 = bic_r(v907, v913);
																v915 = any(&v914);
																if v915 {
																	v922 = ie7aa40187026ea8c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v914, v149, v158, v161, v908, v165);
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
																	v933 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v929, v164, v932);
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
																		v964 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v954, v164, v963);
																		v966 = bsl_r(v954, add_r(v909, splat(v964 as u32)), v909);
																		v967 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v954, v164, v963);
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
													v996 = ib004d0995e6bc186(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v991, v149, v158, v161, v992, v165, v167);
													if ((v996 == 4294967295u32)) {
														(v1008, v1009, v1010) = (v993, v994, v995);
														break 'b127;
													} else {
														v1015 = iae43c16c195c2de3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v991, v149, v158, v161, v992, v165);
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
																	v1066 = ib004d0995e6bc186(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1063, v149, v158, v161, v1064, v165, v167);
																	if ((v1066 == v1050)) {
																		v1083 = iae43c16c195c2de3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1063, v149, v158, v161, v1064, v165);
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
														v1108 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1075, v87, v1107);
														v1109 = (words2(v1069)[first(&v1075) & 7] as u32);
														v1110 = ibf68183e601ebeb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1075, v1108, v1109);
														v1112 = ceq_r(v1110, splat(4294967295u32 as u32));
														v1113 = and_r(v1075, v1112);
														v1114 = bic_r(v1075, v1112);
														v1116 = bsl_r(v1114, v1110, bsl_r(v1113, splat(268435455u32 as u32), v1051));
														if v1076 {
															if ((0u32 < v169)) {
																(v1125, v1126, v1127, v1128, v1129, v1130) = (v1075, 0u32, v1052, v1053, v1116, v1054);
																'l209: loop {
																	'b237: {
																		v1131 = ib004d0995e6bc186(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1125, v149, v158, v161, v1126, v165, v167);
																		if ((v1131 != v1050)) {
																			(v1139, v1140, v1141, v1142) = (v1127, v1128, v1129, v1130);
																			break 'b237;
																		} else {
																			v1147 = iae43c16c195c2de3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1125, v149, v158, v161, v1126, v165);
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

/// `merge_encwords_inner`, called.
pub(super) unsafe fn i9b1c2e677a096df3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v136: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v55);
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
				v101 = (cx.fp as u64).wrapping_add(19968);
				v102 = (cx.fp as u64).wrapping_add(26624);
				i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v63, v66, false);
				v104 = (cx.fp as u64).wrapping_add(75776);
				core::ptr::copy((v104 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				core::ptr::copy((v102 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				v108 = (((v102.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v109 = (cx.fp as u64).wrapping_add(33280);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v111);
				v113 = (cx.fp as u64).wrapping_add(35328);
				i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v112, v108);
				v115 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				core::ptr::copy((v113 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v118);
				v120 = (cx.fp as u64).wrapping_add(37632);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v122);
				v124 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v109 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v126 = (((v124 as u64)) as *const u64).read_unaligned();
				v128 = (((v126.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v129 = (cx.fp as u64).wrapping_add(40960);
				if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v123, v101, v128);
				v131 = (cx.fp as u64).wrapping_add(81920);
				core::ptr::copy((v131 as u64) as *const u8, (v129 as u64) as *mut u8, 104);
				core::ptr::copy((v129 as u64) as *const u8, (v120 as u64) as *mut u8, 104);
				v134 = (cx.fp as u64).wrapping_add(44288);
				ifad3c780efe13f73(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v101, v109, v119, v120);
				v136 = (cx.fp as u64).wrapping_add(87552);
				core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 352);
				i00c40aeca7a3bb30(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v134, v119, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `member_kills`, called.
pub(super) unsafe fn i9b7962ecf7d7b283(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: i32;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	'b5: {
		v0 = k;
		v7 = 0i32;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
				v21 = v20;
				v22 = and_r(v0, v21);
				v23 = bic_r(v0, v21);
				v24 = any(&v22);
				if v24 {
					v30 = i8febd4246422b18b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v22, a0, a1, a3);
					v32 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v30.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
					v35 = v32;
					break 'b6;
				} else {
					v35 = splat(v7 as u32);
					break 'b6;
				}
			}
			'b9: {
				v36 = any(&v23);
				if v36 {
					v38 = i0735efc4d1c6e829(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v23, a0, a2, a3);
					v40 = bsl_r(v23, and_r(v38, splat(1)), v35);
					v43 = v40;
					break 'b9;
				} else {
					v43 = v35;
					break 'b9;
				}
			}
			v44 = cne_r(v43, R([vdupq_n_u32(0); 2]));
			v28 = v44;
			break 'b5;
		} else {
			v26 = i2b6c1aa4186d0e23(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `consolidate_digests_inner`, called.
pub(super) unsafe fn i9b79c9ffb5aaa404(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u64;
	let mut v118: R<2>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = (cx.fp as u64).wrapping_add(20992);
			v122 = (cx.fp as u64).wrapping_add(27648);
			i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v52, v66, v69, true);
			v124 = (cx.fp as u64).wrapping_add(65536);
			core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
			core::ptr::copy((v122 as u64) as *const u8, (v121 as u64) as *mut u8, 208);
			v128 = (((v122.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v129 = (cx.fp as u64).wrapping_add(34304);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v52, v131);
			v133 = (cx.fp as u64).wrapping_add(36352);
			i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v132, v128);
			v135 = (cx.fp as u64).wrapping_add(49152);
			core::ptr::copy((v135 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
			core::ptr::copy((v133 as u64) as *const u8, (v129 as u64) as *mut u8, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v52, v138);
			v140 = (cx.fp as u64).wrapping_add(38656);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v52, v142);
			v144 = (cx.fp as u64).wrapping_add(46080);
			core::ptr::copy((v129 as u64) as *const u8, (v144 as u64) as *mut u8, 64);
			v146 = (((v144 as u64)) as *const u64).read_unaligned();
			v148 = (((v146.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = (cx.fp as u64).wrapping_add(41984);
			if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v143, v121, v148);
			v151 = (cx.fp as u64).wrapping_add(71680);
			core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 104);
			core::ptr::copy((v149 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
			ifbeceb19bb586855(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v121, v129, v140, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `order_seal_items_n`, called.
pub(super) unsafe fn i9bc02a7595eb272d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: bool;
	let mut v15: u32;
	let mut v16: u64;
	let mut v20: u32;
	'b3: {
		v0 = k;
		v8 = (cx.fp as u64).wrapping_add(12032);
		idbe5c669d93aa71b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v10 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 144);
		v13 = ((((v8.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v15);
		if v13 {
			v20 = 0u32;
			break 'b3;
		} else {
			v20 = 1u32;
			break 'b3;
		}
	}
	return v20;
}

/// `consolidate_ranks`'s chunk of every lane.
pub(super) unsafe fn i9bc2b5d22e573335(cx: Cx) {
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
	ia7086e29efeb864f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f17_start`, called.
#[inline]
pub(super) unsafe fn i9c4fb28211db882f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v8 = i313927204afde9dd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `ix_of`, called.
pub(super) unsafe fn i9c558ebff90ee675(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v44: u64;
	'b4: {
		v1 = k;
		v13 = (cx.fp as u64).wrapping_add(6912);
		v14 = (cx.fp as u64).wrapping_add(22016);
		i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0);
		v16 = (cx.fp as u64).wrapping_add(67584);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v21 = (v20 as u32);
		v22 = v13.wrapping_add(232u64);
		v23 = (cx.fp as u64).wrapping_add(28928);
		i1c97078f3b865afd(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0, a1);
		v25 = (cx.fp as u64).wrapping_add(69120);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 240);
		core::ptr::copy((v23 as u64) as *const u8, (v22 as u64) as *mut u8, 240);
		v28 = i06192742d3c87aba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v22);
		v32 = (((a1.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((1u32 < v28)) {
			v35 = 1u32;
			'l3: loop {
				v36 = v35.wrapping_mul(2u32);
				v37 = any(&v1);
				if v37 {
					if ((v36 < v28)) {
						v35 = v36;
						continue 'l3;
					} else {
						v39 = v36;
						break 'b4;
					}
				} else {
					v39 = v36;
					break 'b4;
				}
			}
		} else {
			v39 = 1u32;
			break 'b4;
		}
	}
	v40 = (cx.fp as u64).wrapping_add(36864);
	v41 = v40.wrapping_add(0u64);
	v42 = v13.wrapping_add(0u64);
	core::ptr::copy((v42 as u64) as *const u8, (v41 as u64) as *mut u8, 216);
	v44 = v40.wrapping_add(232u64);
	core::ptr::copy((v22 as u64) as *const u8, (v44 as u64) as *mut u8, 240);
	(((v40.wrapping_add(216u64) as u64)) as *mut u32).write_unaligned(v21);
	(((v40.wrapping_add(220u64) as u64)) as *mut u32).write_unaligned(v28);
	(((v40.wrapping_add(224u64) as u64)) as *mut u32).write_unaligned(v32);
	(((v40.wrapping_add(228u64) as u64)) as *mut u32).write_unaligned(v39);
	return ;
}

/// `k0_nodes`, called.
pub(super) unsafe fn i9cb1736a1eabcfef(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `drop_parts_drop_items_inner`, called.
pub(super) unsafe fn i9ccff51586e952cd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_slope`, called.
pub(super) unsafe fn i9cd34b62026962ad(cx: Cx, k: R<2>, a0: i64, a1: i64, a2: u32) -> i64 {
	let mut v6: R<2>;
	let mut v56: i64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v42: i64;
	let mut v43: bool;
	let mut v47: u64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v60: u64;
	let mut v64: i64;
	let mut v69: i64;
	let mut v66: u64;
	let mut v67: i64;
	let mut v70: u64;
	let mut v75: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: i64;
	let mut v101: i64;
	'b3: {
		v6 = k;
		if ((a2 < 2u32)) {
			v56 = (0i64 as i64);
			break 'b3;
		} else {
			'b6: {
				v18 = (cx.fp as u64).wrapping_add(768);
				v19 = (cx.fp as u64).wrapping_add(7424);
				(((v19 as u64)) as *mut u64).write_unaligned(((a1 as u64)));
				v22 = (cx.fp as u64).wrapping_add(7432);
				(((v22 as u64)) as *mut i64).write_unaligned(a1.wrapping_shr((63i64 as i64) as u32));
				v25 = (cx.fp as u64).wrapping_add(8192);
				core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 16);
				v27 = (cx.fp as u64).wrapping_add(1792);
				core::ptr::copy((v25 as u64) as *const u8, (v27 as u64) as *mut u8, 16);
				(((v19 as u64)) as *mut u64).write_unaligned(((a0 as u64)));
				(((v22 as u64)) as *mut i64).write_unaligned(a0.wrapping_shr((63i64 as i64) as u32));
				core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 16);
				v34 = (cx.fp as u64).wrapping_add(2304);
				core::ptr::copy((v25 as u64) as *const u8, (v34 as u64) as *mut u8, 16);
				v36 = (cx.fp as u64).wrapping_add(1280);
				ie0222959271116f8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v27, v34);
				v38 = (cx.fp as u64).wrapping_add(8704);
				core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 16);
				core::ptr::copy((v36 as u64) as *const u8, (v18 as u64) as *mut u8, 16);
				v42 = (((v36.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				v43 = (v42 < (0i64 as i64));
				(((v19 as u64)) as *mut u64).write_unaligned(0u64);
				(((v22 as u64)) as *mut i64).write_unaligned((0i64 as i64));
				core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 16);
				v47 = (cx.fp as u64).wrapping_add(4096);
				core::ptr::copy((v25 as u64) as *const u8, (v47 as u64) as *mut u8, 16);
				v49 = (cx.fp as u64).wrapping_add(3584);
				ie0222959271116f8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v47, v18);
				core::ptr::copy((v38 as u64) as *const u8, (v49 as u64) as *mut u8, 16);
				core::ptr::copy((v49 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
				v53 = (cx.fp as u64).wrapping_add(7936);
				core::ptr::copy((v18 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
				if v43 {
					v58 = (((v19 as u64)) as *const u64).read_unaligned();
					v62 = v58;
					break 'b6;
				} else {
					v60 = (((v53 as u64)) as *const u64).read_unaligned();
					v62 = v60;
					break 'b6;
				}
			}
			'b9: {
				if v43 {
					v64 = (((v22 as u64)) as *const i64).read_unaligned();
					v69 = v64;
					break 'b9;
				} else {
					v66 = (cx.fp as u64).wrapping_add(7944);
					v67 = (((v66 as u64)) as *const i64).read_unaligned();
					v69 = v67;
					break 'b9;
				}
			}
			v70 = (cx.fp as u64).wrapping_add(9216);
			(((v70.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v62);
			(((v70.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v69);
			v75 = (cx.fp as u64).wrapping_add(3072);
			core::ptr::copy((v70 as u64) as *const u8, (v75 as u64) as *mut u8, 16);
			core::ptr::copy((v75 as u64) as *const u8, (v18 as u64) as *mut u8, 16);
			v79 = (((v75.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v81 = (a2.wrapping_sub(1u32) as u64);
			v82 = v79.wrapping_shl(16u64 as u32);
			v85 = v79.wrapping_shr(48u64 as u32).checked_rem(v81).unwrap_or(0).wrapping_shl(32u64 as u32);
			v87 = (v85 | v82.wrapping_shr(32u64 as u32));
			v88 = v87.checked_div(v81).unwrap_or(0);
			v90 = v87.checked_rem(v81).unwrap_or(0).wrapping_shl(32u64 as u32);
			v93 = (v90 | ((v82 & ((4294967295u32 as u64)))));
			v94 = v88.wrapping_shl(32u64 as u32);
			v96 = (v94 | v93.checked_div(v81).unwrap_or(0));
			if v43 {
				v99 = (0u64.wrapping_sub(v96) as i64);
				v56 = v99;
				break 'b3;
			} else {
				v101 = (v96 as i64);
				v56 = v101;
				break 'b3;
			}
		}
	}
	return v56;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn i9cd85b8358879aa5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `rr_lang_name`, called.
pub(super) unsafe fn i9cf0d7b4b7a4e42e(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla((cx.fp as u64).wrapping_add(1536), 24);
	zrob((cx.fp as u64).wrapping_add(1536), &v3, 24);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(1544), 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((cx.fp as u64).wrapping_add(1544)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(1548), 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((cx.fp as u64).wrapping_add(1548)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(1552), 24);
	{ let i = words2(iota(0)); stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1552)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `wv_value`, called.
pub(super) unsafe fn i9d3bc8eaa89514b9(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64, a3: u64, a4: u32, a5: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v25: R<4>;
	let mut v23: bool;
	let mut v30: bool;
	let mut v28: bool;
	let mut v44: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v42: u32;
	let mut v45: R<4>;
	'b3: {
		v1 = k;
		v15 = (a5 & 255u32);
		v17 = (a5.wrapping_shr(8u32 as u32) & 255u32);
		v19 = (a5.wrapping_shr(16u32 as u32) & 255u32);
		if ((v17 == 255u32)) {
			v25 = splat64(a2 as u64);
			break 'b3;
		} else {
			'b6: {
				v23 = (v17 == 6u32);
				if v23 {
					v30 = v23;
					break 'b6;
				} else {
					v28 = (v15 == 255u32);
					v30 = v28;
					break 'b6;
				}
			}
			'b9: {
				if v30 {
					v44 = 0u32;
					break 'b9;
				} else {
					v33 = 4u32.wrapping_add(v15);
					v35 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v42 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v35.wrapping_mul(a4).wrapping_add(v33))) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = v42;
					break 'b9;
				}
			}
			v45 = i8dfe5c023adfc9dd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, v17, v44, v19);
			v25 = v45;
			break 'b3;
		}
	}
	return v25;
}

/// `probe_none`, called.
pub(super) unsafe fn i9d70fb852419add2(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v2: R<2>;
	let mut v26: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	v2 = k;
	v26 = (cx.fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v26 as u64) as *mut u8, 176);
	v28 = (cx.fp as u64).wrapping_add(17408);
	v29 = v28.wrapping_add(0u64);
	v30 = v26.wrapping_add(0u64);
	core::ptr::copy((v30 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	(((v28.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v28.wrapping_add(264u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v28.wrapping_add(272u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v28.wrapping_add(280u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v28.wrapping_add(288u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v28.wrapping_add(296u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v28.wrapping_add(300u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v28.wrapping_add(304u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v28.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v28.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v28.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(2u32);
	(((v28.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v28.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v28.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v28.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v28.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v28.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

/// `wave_head_size`'s chunk of every lane.
pub(super) unsafe fn i9d94af4cb7d14b38(cx: Cx) {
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
	ifed315b8c9b6b860(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xemit`, called.
pub(super) unsafe fn i9ddd6cbc5fe32940(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: u32, a7: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a5 != 0u64)) {
			v20 = add_r(splat(a6 as u32), a7);
			v21 = add_r(a2, splat(24u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v21), 1);
			i6e527249f8034f58(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, v15, a1, a5, v20, a4, v24, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a7, splat(1u32 as u32));
}

/// `merge_seal_items_inner`, called.
pub(super) unsafe fn i9de20ca69ba1b8b9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_settle_items`'s chunk of every lane.
pub(super) unsafe fn i9dffce84824d0922(cx: Cx) {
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
	id75bbb88a80898f5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

