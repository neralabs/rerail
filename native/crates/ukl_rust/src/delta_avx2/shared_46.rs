//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb43e56aafa830e8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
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
	let mut v127: R<1>;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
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
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v253: u32;
	let mut v255: u32;
	let mut v261: u32;
	let mut v262: bool;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v824: R<1>;
	let mut v825: u32;
	let mut v826: R<1>;
	let mut v827: R<2>;
	let mut v830: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v281: bool;
	let mut v828: bool;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v283: R<1>;
	let mut v288: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v292: bool;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v337: u64;
	let mut v338: u32;
	let mut v331: R<1>;
	let mut v845: R<1>;
	let mut v303: u32;
	let mut v298: u32;
	let mut v300: R<1>;
	let mut v313: R<1>;
	let mut v314: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v836: R<1>;
	let mut v837: u32;
	let mut v838: R<1>;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: bool;
	let mut v999: R<1>;
	let mut v320: u32;
	let mut v326: u32;
	let mut v327: R<1>;
	let mut v328: u32;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v393: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: bool;
	let mut v891: u32;
	let mut v892: u64;
	let mut v893: u32;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v900: R<1>;
	let mut v903: R<1>;
	let mut v904: R<2>;
	let mut v991: R<1>;
	let mut v992: u32;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v1000: R<1>;
	let mut v1001: bool;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v398: bool;
	let mut v394: R<1>;
	let mut v859: u32;
	let mut v861: R<1>;
	let mut v864: R<1>;
	let mut v905: bool;
	let mut v996: u32;
	let mut v349: u32;
	let mut v355: u32;
	let mut v356: bool;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v907: R<1>;
	let mut v908: u32;
	let mut v909: R<1>;
	let mut v910: R<2>;
	let mut v981: u32;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1015: bool;
	let mut v1049: R<1>;
	let mut v1050: u32;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: R<2>;
	let mut v1057: R<2>;
	let mut v366: u32;
	let mut v367: R<1>;
	let mut v368: u32;
	let mut v369: u32;
	let mut v371: R<1>;
	let mut v380: u32;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: u32;
	let mut v405: u32;
	let mut v407: u32;
	let mut v408: bool;
	let mut v869: u32;
	let mut v870: u32;
	let mut v872: R<1>;
	let mut v875: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v1011: R<1>;
	let mut v1012: bool;
	let mut v1019: bool;
	let mut v1055: bool;
	let mut v1058: R<1>;
	let mut v1059: bool;
	let mut v383: u32;
	let mut v384: R<1>;
	let mut v385: u32;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v922: u32;
	let mut v924: R<1>;
	let mut v927: R<1>;
	let mut v1037: u32;
	let mut v1022: u32;
	let mut v1023: R<1>;
	let mut v1028: R<1>;
	let mut v1030: R<2>;
	let mut v1034: R<1>;
	let mut v1069: R<1>;
	let mut v1189: u64;
	let mut v1190: u64;
	let mut v422: R<1>;
	let mut v423: u32;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v879: u32;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v930: bool;
	let mut v1063: R<1>;
	let mut v1064: u32;
	let mut v1065: R<1>;
	let mut v1070: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: bool;
	let mut v431: u32;
	let mut v436: u32;
	let mut v437: R<1>;
	let mut v438: u32;
	let mut v440: u32;
	let mut v445: u32;
	let mut v446: R<1>;
	let mut v447: u32;
	let mut v451: u32;
	let mut v452: bool;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v932: u32;
	let mut v933: u32;
	let mut v935: R<1>;
	let mut v938: R<1>;
	let mut v1066: u32;
	let mut v1107: u32;
	let mut v1108: u64;
	let mut v1109: u32;
	let mut v1110: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1116: R<1>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<2>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v569: R<1>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: bool;
	let mut v1083: bool;
	let mut v1091: R<1>;
	let mut v1123: bool;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v948: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: bool;
	let mut v958: R<1>;
	let mut v959: R<2>;
	let mut v1088: R<1>;
	let mut v1092: R<1>;
	let mut v1093: bool;
	let mut v1125: R<1>;
	let mut v1126: u32;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1130: R<2>;
	let mut v1181: u32;
	let mut v470: u32;
	let mut v554: u32;
	let mut v580: u64;
	let mut v581: bool;
	let mut v963: u32;
	let mut v964: u32;
	let mut v966: R<1>;
	let mut v967: u32;
	let mut v970: R<2>;
	let mut v960: R<1>;
	let mut v961: bool;
	let mut v1095: u32;
	let mut v1131: u32;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v493: bool;
	let mut v585: R<1>;
	let mut v973: u32;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1142: R<2>;
	let mut v1147: bool;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v497: bool;
	let mut v588: u32;
	let mut v589: u64;
	let mut v592: R<1>;
	let mut v593: u32;
	let mut v1143: R<1>;
	let mut v1144: bool;
	let mut v1150: bool;
	let mut v546: u32;
	let mut v505: u32;
	let mut v506: u64;
	let mut v508: u32;
	let mut v509: bool;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v594: bool;
	let mut v1173: u32;
	let mut v1153: u32;
	let mut v1154: R<1>;
	let mut v1159: R<1>;
	let mut v1161: R<2>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1168: R<1>;
	let mut v1170: R<2>;
	let mut v515: u32;
	let mut v516: R<1>;
	let mut v520: R<1>;
	let mut v518: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v596: R<1>;
	let mut v599: u32;
	let mut v604: u32;
	let mut v605: bool;
	let mut v524: bool;
	let mut v622: u32;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v625: R<1>;
	let mut v626: u32;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v532: R<1>;
	let mut v635: u32;
	let mut v640: u32;
	let mut v641: R<1>;
	let mut v642: u32;
	let mut v644: u32;
	let mut v649: u32;
	let mut v650: R<1>;
	let mut v651: u32;
	let mut v655: u32;
	let mut v656: bool;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v666: R<1>;
	let mut v667: u32;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v681: R<1>;
	let mut v682: bool;
	let mut v673: u32;
	let mut v811: u32;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v698: bool;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v702: bool;
	let mut v803: u32;
	let mut v704: u32;
	let mut v705: u32;
	let mut v706: R<1>;
	let mut v707: u32;
	let mut v708: u32;
	let mut v710: R<1>;
	let mut v715: u32;
	let mut v716: u64;
	let mut v718: u32;
	let mut v719: bool;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v725: u32;
	let mut v726: R<1>;
	let mut v730: R<1>;
	let mut v728: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: bool;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v741: R<1>;
	let mut v743: R<2>;
	let mut v746: R<1>;
	let mut v750: R<1>;
	let mut v754: R<1>;
	let mut v756: R<2>;
	let mut v773: R<1>;
	let mut v774: u32;
	let mut v775: bool;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v791: u32;
	let mut v792: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v777: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v800: u32;
	v24 = k;
	v54 = 0u32;
	v66 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v97 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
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
						v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v148);
						v151 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v151);
						v154 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v155 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v154);
						v157 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v157);
						v160 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v161 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v160);
						v163 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v164 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v163);
						v165 = (((v104 as u64)) as *const u32).read_unaligned();
						v167 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v161.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v170 = (cx.fp as u64).wrapping_add(22528);
						v171 = v101.wrapping_add(56u64);
						v172 = (((v171 as u64)) as *const u32).read_unaligned();
						v173 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v172);
						v174 = v101.wrapping_add(60u64);
						v175 = (((v174 as u64)) as *const u32).read_unaligned();
						v176 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v175);
						v177 = (cx.fp as u64).wrapping_add(24064);
						i16afd95ad9d3b1fa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v101, v173, v176, 5u32, v167, 2u32);
						v179 = (cx.fp as u64).wrapping_add(34816);
						core::ptr::copy((v179 as u64) as *const u8, (v177 as u64) as *mut u8, 48);
						core::ptr::copy((v177 as u64) as *const u8, (v170 as u64) as *mut u8, 48);
						if v144 {
							if ((0u32 < v169)) {
								(v184, v185) = (0u32, 0u32);
								'l17: loop {
									'b27: {
										v186 = i49e334e6cd83ace0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v149, v158, v161, v184, v165, v167);
										if ((v186 != 4294967295u32)) {
											v201 = i69ff155e3ab35a5d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v149, v158, v161, v184, v165);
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
						v191 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v190);
						v193 = (((v191.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if ((v189 > 0u32)) {
							v221 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v112, 14u32, ((448u32.wrapping_add(32u32.wrapping_mul(v193.wrapping_add(v189))) as u64)));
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
							v229 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v143, v87, v228);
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
															v289 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v246, v87, v288);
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
																		v369 = id110e1a5906b0abf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v313, v87, v368);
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
														v403 = (words1(v402)[first(&v400) & 7] as u32);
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
																						v470 = i6be7be692617f40e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v464, v149, v158, v167, v423, v465);
																						if ((v470 == 0u32)) {
																							(v485, v486, v487, v488) = (v466, v467, v468, v469);
																							break 'b226;
																						} else {
																							v493 = i1a524cb08654e7ad(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v464, v149, v158, v167, v423, v465, v470);
																							if ((!v493)) {
																								(v485, v486, v487, v488) = (v466, v467, v468, v469);
																								break 'b226;
																							} else {
																								v497 = any(&v464);
																								if v497 {
																									'b261: {
																										v505 = (((v101.wrapping_add((((5u32.wrapping_add(((v470.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v506 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v464, v87, v505);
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
																{ let a = [(v229.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v564); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
															v580 = (l64(cat_w(v455, R([vdupq_n_u32(0); 1])))[first(&v576) & 7] as u64);
															v581 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v576, v112, 15u32, v580);
															if ((!v581)) {
																v585 = orr_r(v575, v576);
																v393 = v585;
																break 'b92;
															} else {
																if v577 {
																	v588 = (((v174 as u64)) as *const u32).read_unaligned();
																	v589 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v576, v87, v588);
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
																			if any(&v596) { (((v589.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v397)[last(&v596)] as u32)); }
																			v599 = (words1(v402)[first(&v596) & 7] as u32);
																			if any(&v596) { (((v589.wrapping_add(((v599 as u64))) as u64)) as *mut u32).write_unaligned((words1(v454)[last(&v596)] as u32)); }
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
																											v673 = i6be7be692617f40e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v666, v149, v158, v167, v626, v667);
																											if ((v673 == 0u32)) {
																												(v689, v690, v691, v692, v693) = (v668, v669, v670, v671, v672);
																												break 'b295;
																											} else {
																												v698 = i1a524cb08654e7ad(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v666, v149, v158, v167, v626, v667, v673);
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
																															v707 = (words1(v706)[first(&v666) & 7] as u32);
																															v708 = v707.wrapping_add(4u32);
																															v710 = add_r(splat(v708 as u32), mul_r(splat(20u32 as u32), v669));
																															v715 = (((v101.wrapping_add((((5u32.wrapping_add(v705) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v716 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v666, v87, v715);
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
																															{ let i = words1(v737); stj_u32(v736, splat(v705 as u32), |j| ((0u64.wrapping_add((v589 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v741 = add_r(v710, splat(4u32 as u32));
																															v743 = add64(splat64(v589 as u64), cat_w(v741, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v741); stj_u32(v736, splat(v704.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v589 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v746 = add_r(v710, splat(8u32 as u32));
																															{ let i = words1(v746); stj_u32(v736, v733, |j| ((0u64.wrapping_add((v589 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v750 = add_r(v710, splat(12u32 as u32));
																															{ let i = words1(v750); stj_u32(v736, v672, |j| ((0u64.wrapping_add((v589 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v754 = add_r(v710, splat(16u32 as u32));
																															v756 = add64(splat64(v589 as u64), cat_w(v754, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v754); stj_u32(v736, add_r(v672, mul_r(splat(4u32 as u32), v733)), |j| ((0u64.wrapping_add((v589 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																																			{ let i = words1(v792); stj_u32(v787, splat(0u32 as u32), |j| ((0u64.wrapping_add((v589 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																			(((v235 as u64)) as *mut u32).write_unaligned((words1(v397)[last(&v658)] as u32));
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
															v839 = i59a5b6e8a6743379(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v836, v87, v149, v152, v155, v158, v170, v161, v164, v837, v165, v167);
															v840 = cne_r(v839, splat(4294967295u32 as u32));
															v841 = v840;
															v842 = and_r(v836, v841);
															v843 = any(&v842);
															if v843 {
																v859 = i79dde4a1cc9f8e7c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v842, v149, v158, v161, v837, v165);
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
																v869 = (words1(v839)[first(&v866) & 7] as u32);
																v870 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v866, v164, v869);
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
												v892 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v851, v87, v891);
												v893 = (words1(v845)[first(&v851) & 7] as u32);
												v894 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v851, v892, v893);
												v896 = ceq_r(v894, splat(4294967295u32 as u32));
												v897 = and_r(v851, v896);
												v898 = bic_r(v851, v896);
												v900 = bsl_r(v898, v894, bsl_r(v897, splat(268435455u32 as u32), v826));
												if v852 {
													if ((0u32 < v169)) {
														(v907, v908, v909, v910) = (v851, 0u32, v900, v827);
														'l124: loop {
															'b156: {
																v911 = i59a5b6e8a6743379(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v907, v87, v149, v152, v155, v158, v170, v161, v164, v908, v165, v167);
																v912 = ceq_r(v911, splat(4294967295u32 as u32));
																v913 = v912;
																v914 = bic_r(v907, v913);
																v915 = any(&v914);
																if v915 {
																	v922 = i79dde4a1cc9f8e7c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v914, v149, v158, v161, v908, v165);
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
																	v932 = (words1(v911)[first(&v929) & 7] as u32);
																	v933 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v929, v164, v932);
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
																	{ let i = words1(v948); stj_u32(v942, v909, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v953 = cne_r(v909, splat(268435455u32 as u32));
																	v954 = and_r(v942, v953);
																	v955 = any(&v954);
																	if v955 {
																		v963 = (words1(v911)[first(&v954) & 7] as u32);
																		v964 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v954, v164, v963);
																		v966 = bsl_r(v954, add_r(v909, splat(v964 as u32)), v909);
																		v967 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v954, v164, v963);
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
													v996 = i49e334e6cd83ace0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v991, v149, v158, v161, v992, v165, v167);
													if ((v996 == 4294967295u32)) {
														(v1008, v1009, v1010) = (v993, v994, v995);
														break 'b127;
													} else {
														v1015 = i69ff155e3ab35a5d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v991, v149, v158, v161, v992, v165);
														if ((!v1015)) {
															(v1008, v1009, v1010) = (v993, v994, v995);
															break 'b127;
														} else {
															v1019 = any(&v991);
															if v1019 {
																v1022 = (((v161.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v1023 = bsl_r(v991, splat(v1022 as u32), v993);
																v1028 = bsl_r(v991, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1023, splat(v992 as u32)), splat(3u32 as u32)))), v994);
																v1030 = add64(splat64(v161 as u64), cat_w(v1028, R([vdupq_n_u32(0); 1])));
																{ let i = words1(v1028); stj_u32(v991, orr_r(splat(1610612736u32 as u32), v995), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
										(((v229.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v999)[last(&v1000)] as u32));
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
																	v1066 = i49e334e6cd83ace0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1063, v149, v158, v161, v1064, v165, v167);
																	if ((v1066 == v1050)) {
																		v1083 = i69ff155e3ab35a5d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1063, v149, v158, v161, v1064, v165);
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
														v1108 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1075, v87, v1107);
														v1109 = (words1(v1069)[first(&v1075) & 7] as u32);
														v1110 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1075, v1108, v1109);
														v1112 = ceq_r(v1110, splat(4294967295u32 as u32));
														v1113 = and_r(v1075, v1112);
														v1114 = bic_r(v1075, v1112);
														v1116 = bsl_r(v1114, v1110, bsl_r(v1113, splat(268435455u32 as u32), v1051));
														if v1076 {
															if ((0u32 < v169)) {
																(v1125, v1126, v1127, v1128, v1129, v1130) = (v1075, 0u32, v1052, v1053, v1116, v1054);
																'l209: loop {
																	'b237: {
																		v1131 = i49e334e6cd83ace0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1125, v149, v158, v161, v1126, v165, v167);
																		if ((v1131 != v1050)) {
																			(v1139, v1140, v1141, v1142) = (v1127, v1128, v1129, v1130);
																			break 'b237;
																		} else {
																			v1147 = i69ff155e3ab35a5d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1125, v149, v158, v161, v1126, v165);
																			if v1147 {
																				(v1139, v1140, v1141, v1142) = (v1127, v1128, v1129, v1130);
																				break 'b237;
																			} else {
																				v1150 = any(&v1125);
																				if v1150 {
																					v1153 = (((v161.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1154 = bsl_r(v1125, splat(v1153 as u32), v1127);
																					v1159 = bsl_r(v1125, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1154, splat(v1126 as u32)), splat(3u32 as u32)))), v1128);
																					v1161 = add64(splat64(v161 as u64), cat_w(v1159, R([vdupq_n_u32(0); 1])));
																					{ let i = words1(v1159); stj_u32(v1125, orr_r(splat(1610612736u32 as u32), v1129), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `sk_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb6224b56b04fbfc(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u32;
	let mut v25: u64;
	let mut v31: u64;
	let mut v29: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v52: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: bool;
	let mut v53: u32;
	let mut v54: i64;
	let mut v57: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u64;
	let mut v79: u64;
	let mut v82: i64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v90: u32;
	let mut v175: u32;
	let mut v91: u64;
	let mut v95: bool;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u32;
	let mut v101: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v190: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v195: u32;
	let mut v111: u64;
	let mut v114: u64;
	let mut v116: i64;
	let mut v196: u32;
	let mut v121: u32;
	let mut v125: i64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u8;
	let mut v137: u64;
	let mut v138: u32;
	let mut v142: u32;
	let mut v207: u8;
	let mut v163: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v147: u8;
	let mut v166: u64;
	let mut v167: u64;
	'b3: {
		v9 = k;
		v14 = 0u32;
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v25)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = (((a0 as u64)) as *const u64).read_unaligned();
			v31 = v29;
			break 'b3;
		}
	}
	if ((v31 == 0u64)) {
		return ;
	} else {
		'b9: {
			v36 = i31ac96214b45afa3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, ((a1 as u64)));
			v38 = (((v36 as i64)) as u64);
			v40 = (v38.wrapping_shr(56u64 as u32) as u32);
			v42 = (v38.wrapping_shl(8u64 as u32) | 128u64);
			if ((((v42 & 9223372036854775808u64)) == 0u64)) {
				(v46, v47) = (v42, 0u32);
				'l8: loop {
					v48 = v46.wrapping_shl(1u64 as u32);
					v49 = v47.wrapping_add(1u32);
					v50 = any(&v9);
					if v50 {
						if ((((v48 & 9223372036854775808u64)) == 0u64)) {
							(v46, v47) = (v48, v49);
							continue 'l8;
						} else {
							v52 = v49;
							break 'b9;
						}
					} else {
						v52 = v49;
						break 'b9;
					}
				}
			} else {
				v52 = 0u32;
				break 'b9;
			}
		}
		v53 = v52.wrapping_add(1u32);
		v54 = (v31 as i64);
		i622cb027f6622e1a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v36, v54.wrapping_neg());
		v57 = (((a0 as u64)) as *const u64).read_unaligned();
		(((a0 as u64)) as *mut u64).write_unaligned(v57.wrapping_sub(v31));
		v60 = a0.wrapping_add(8u64);
		v61 = (((v60 as u64)) as *const u64).read_unaligned();
		if ((v61 == 2u64)) {
			i153c7057bb17fe32(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v31);
			return ;
		} else {
			v74 = (((v60 as u64)) as *const u64).read_unaligned();
			if ((v74 == 1u64)) {
				i3db7e456eb658b30(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v31);
				return ;
			} else {
				v79 = (((v60 as u64)) as *const u64).read_unaligned();
				if ((v79 == 0u64)) {
					v82 = id164ae642f7706e0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v54);
					if ((v82 != (0i64 as i64))) {
						return ;
					} else {
						v90 = 0u32;
						'l24: loop {
							'b32: {
								v91 = a0.wrapping_add(80u64);
								(((v91.wrapping_add(((v90 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
								v95 = any(&v9);
								if v95 {
									v101 = v90.wrapping_add(1u32);
									if v95 {
										if ((v101 < 256u32)) {
											v90 = v101;
											continue 'l24;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
							v97 = a0.wrapping_add(16u64);
							v98 = (((v97 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v98)) {
								(v109, v110) = (0u32, v14);
								'l40: loop {
									'b46: {
										v111 = a0.wrapping_add(1360u64);
										v114 = v111.wrapping_add((((v109 as u64)).wrapping_mul(16u64)));
										v116 = (((v114.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
										if ((v116 <= (0i64 as i64))) {
											v121 = v110;
											break 'b46;
										} else {
											'b54: {
												v125 = (((v114.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
												v127 = i31ac96214b45afa3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, ((v125 as u64)));
												v129 = (((v127 as i64)) as u64);
												v131 = (v129.wrapping_shr(56u64 as u32) as u32);
												v133 = (v129.wrapping_shl(8u64 as u32) | 128u64);
												if ((((v133 & 9223372036854775808u64)) == 0u64)) {
													(v137, v138) = (v133, 0u32);
													'l53: loop {
														v139 = v137.wrapping_shl(1u64 as u32);
														v140 = v138.wrapping_add(1u32);
														if v95 {
															if ((((v139 & 9223372036854775808u64)) == 0u64)) {
																(v137, v138) = (v139, v140);
																continue 'l53;
															} else {
																v142 = v140;
																break 'b54;
															}
														} else {
															v142 = v140;
															break 'b54;
														}
													}
												} else {
													v142 = 0u32;
													break 'b54;
												}
											}
											v144 = if any(&v9) { v142.wrapping_add(1u32) } else { v110 };
											v146 = v91.wrapping_add(((v131 as u64)));
											v147 = (((v146 as u64)) as *const u8).read_unaligned();
											if ((v144 > ((v147 as u32)))) {
												(((v146 as u64)) as *mut u8).write_unaligned(((v144 as u8)));
												v121 = v144;
												break 'b46;
											} else {
												v121 = v144;
												break 'b46;
											}
										}
									}
									if v95 {
										v163 = v109.wrapping_add(1u32);
										if v95 {
											v166 = (v163 as u64);
											v167 = (((v97 as u64)) as *const u64).read_unaligned();
											if ((v166 < v167)) {
												(v109, v110) = (v163, v121);
												continue 'l40;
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
						}
					}
				} else {
					'b25: {
						v85 = v40.wrapping_mul(32u32);
						v86 = (v53 < 32u32);
						if v86 {
							v175 = v53;
							break 'b25;
						} else {
							v175 = 32u32;
							break 'b25;
						}
					}
					'b33: {
						v177 = v85.wrapping_add(v175).wrapping_sub(1u32);
						v178 = a0.wrapping_add(51536u64);
						v181 = v178.wrapping_add((((v177 as u64)).wrapping_mul(4u64)));
						v182 = (((v181 as u64)) as *const u32).read_unaligned();
						v183 = (v31 as u32);
						if ((v182 > v183)) {
							v186 = (((v181 as u64)) as *const u32).read_unaligned();
							v187 = v186.wrapping_sub(v183);
							v190 = v187;
							break 'b33;
						} else {
							v190 = 0u32;
							break 'b33;
						}
					}
					'b41: {
						(((v181 as u64)) as *mut u32).write_unaligned(v190);
						if v86 {
							v195 = v53;
							break 'b41;
						} else {
							v195 = 32u32;
							break 'b41;
						}
					}
					v196 = (((v181 as u64)) as *const u32).read_unaligned();
					if ((v196 == 0u32)) {
						v199 = a0.wrapping_add(80u64);
						v201 = v199.wrapping_add(((v40 as u64)));
						v202 = (((v201 as u64)) as *const u8).read_unaligned();
						if ((v195 >= ((v202 as u32)))) {
							v207 = i1853103939719717(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v40);
							(((v201 as u64)) as *mut u8).write_unaligned(v207);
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
	}
}

/// `replaced_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb7ee480c02cec13(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: i64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v76: R<1>;
	let mut v160: R<1>;
	let mut v202: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v162: u32;
	let mut v167: u64;
	let mut v168: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v163: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v181: u32;
	let mut v224: R<1>;
	let mut v123: R<2>;
	let mut v106: R<1>;
	let mut v149: R<1>;
	let mut v230: R<2>;
	let mut v234: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v236: u32;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v128: R<1>;
	let mut v245: bool;
	let mut v238: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v318: u32;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v141: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v334: R<1>;
	let mut v335: R<2>;
	let mut v396: R<1>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v398: u32;
	let mut v403: R<1>;
	let mut v405: u64;
	let mut v406: R<1>;
	let mut v289: R<2>;
	let mut v272: R<1>;
	let mut v315: R<1>;
	let mut v359: R<2>;
	let mut v342: R<1>;
	let mut v385: u32;
	let mut v399: R<1>;
	let mut v400: R<2>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v276: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v293: u64;
	let mut v294: R<1>;
	let mut v344: R<1>;
	let mut v345: u32;
	let mut v346: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: u64;
	let mut v364: R<1>;
	let mut v419: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v307: u32;
	let mut v377: u32;
	'b5: {
		v2 = k;
		v17 = 0i64;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 1]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((cx.fp as u64).wrapping_add(7680), 352);
									v62 = fla((cx.fp as u64).wrapping_add(18944), 352);
									idd232acbbd1b52b0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, a0, a1, a2, a3, a5);
									v64 = fla((cx.fp as u64).wrapping_add(60928), 352);
									cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(60928), &v40, 352);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(18944), &v40, 352);
									v67 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, v61);
									(v70, v71, v72, v73) = (v40, v67, splat(0u32 as u32), splat64(v17 as u64));
									'l18: loop {
										'b31: {
											v74 = any(&v70);
											if v74 {
												v82 = cne_r(v71, splat(4294967295u32 as u32));
												v83 = and_r(v70, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = i81f3440a8624d04a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v83, a0, a1, v71, a2, a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v90 {
																			if ((0u32 < a4)) {
																				(v108, v109, v110) = (v89, 0u32, v73);
																				'l69: loop {
																					v111 = add_r(a7, v72);
																					v112 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v108, splat64(a0 as u64), splat(a1 as u32), v71);
																					v113 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v108, splat64(a0 as u64), v112);
																					v115 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v108, 80);
																					v117 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v108, v113, v71, splat(v109 as u32));
																					v118 = bsl_w(v108, v117, v110);
																					i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v108, a6, v111, v109, v118);
																					v120 = bic_r(v108, v29);
																					v121 = any(&v120);
																					if v121 {
																						v141 = v109.wrapping_add(1u32);
																						if v121 {
																							if ((v141 < a4)) {
																								(v108, v109, v110) = (v120, v141, v118);
																								continue 'l69;
																							} else {
																								v123 = v118;
																								break 'b63;
																							}
																						} else {
																							v123 = v118;
																							break 'b63;
																						}
																					} else {
																						v123 = v118;
																						break 'b63;
																					}
																				}
																			} else {
																				v123 = v73;
																				break 'b63;
																			}
																		} else {
																			v123 = v73;
																			break 'b63;
																		}
																	}
																	v124 = bic_r(v89, v29);
																	v125 = add_r(a7, v72);
																	v127 = (((base_on(&v124, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v128 = mul_r(splat(4u32 as u32), v125);
																	{ let i = words1(v128); stj_u32(v124, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v127 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i281c055aa4d9e46a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v124, a6, v125, (-1i64 as i32));
																	(v103, v104) = (v124, v123);
																	break 'b54;
																} else {
																	(v103, v104) = (v89, v73);
																	break 'b54;
																}
															}
															v106 = bsl_r(v103, add_r(v72, splat(1u32 as u32)), v72);
															(v96, v97) = (v106, v104);
															break 'b45;
														} else {
															(v96, v97) = (v72, v73);
															break 'b45;
														}
													}
													v98 = bic_r(v83, v29);
													v99 = any(&v98);
													if v99 {
														v149 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v98, v61);
														(v70, v71, v72, v73) = (v98, v149, v96, v97);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v72;
													break 'b31;
												}
											} else {
												v76 = v72;
												break 'b31;
											}
										}
										v77 = bic_r(v40, v29);
										v78 = bsl_r(v77, v76, splat(0u32 as u32));
										v79 = orr_r(v29, v77);
										(v49, v50) = (v79, v78);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v162 = 0u32;
										'l39: loop {
											v163 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a2, a3, v162);
											i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a6, a7, v162, v163);
											if v52 {
												v181 = v162.wrapping_add(1u32);
												if v52 {
													if ((v181 < a4)) {
														v162 = v181;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v167 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v168 = mul_r(splat(4u32 as u32), a7);
							{ let i = words1(v168); stj_u32(v51, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v167 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i281c055aa4d9e46a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v160 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v160;
					break 'b5;
				} else {
					if v52 {
						v189 = fla((cx.fp as u64).wrapping_add(7424), 352);
						v190 = fla((cx.fp as u64).wrapping_add(18688), 352);
						idd232acbbd1b52b0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a0, a1, a2, a3, a5);
						v192 = fla((cx.fp as u64).wrapping_add(60928), 352);
						cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60928), &v51, 352);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(18688), &v51, 352);
						v195 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, v189);
						(v198, v199, v200, v201) = (v51, v195, v50, v49);
						'l28: loop {
							'b42: {
								v202 = any(&v198);
								if v202 {
									v210 = cne_r(v199, splat(4294967295u32 as u32));
									v211 = and_r(v198, v210);
									v212 = any(&v211);
									if v212 {
										v215 = i81f3440a8624d04a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v211, a0, a1, v199, a2, a3, a4);
										v216 = v215;
										v217 = and_r(v211, v216);
										v218 = bsl_r(v217, splat(0u32 as u32), v200);
										v219 = orr_r(v201, v217);
										v220 = bic_r(v211, v219);
										v221 = any(&v220);
										if v221 {
											v224 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v220, v189);
											(v198, v199, v200, v201) = (v220, v224, v218, v219);
											continue 'l28;
										} else {
											(v204, v205) = (v219, v218);
											break 'b42;
										}
									} else {
										(v204, v205) = (v201, v200);
										break 'b42;
									}
								} else {
									(v204, v205) = (v201, v200);
									break 'b42;
								}
							}
							v206 = bic_r(v51, v204);
							v207 = any(&v206);
							if v207 {
								'b74: {
									if ((a5 > 0u32)) {
										v230 = fla((cx.fp as u64).wrapping_add(30208), 352);
										idd232acbbd1b52b0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(60928), &v206, 352);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(30208), &v206, 352);
										v234 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, v189);
										(v241, v242, v243, v244) = (v206, v234, splat(0u32 as u32), splat64(v17 as u64));
										'l66: loop {
											v245 = any(&v241);
											if v245 {
												v248 = cne_r(v242, splat(4294967295u32 as u32));
												v249 = and_r(v241, v248);
												v250 = any(&v249);
												if v250 {
													'b95: {
														v253 = i81f3440a8624d04a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v249, a0, a1, v242, a2, a3, a5);
														v254 = v253;
														v255 = and_r(v249, v254);
														v256 = any(&v255);
														if v256 {
															'b104: {
																if ((a6 != 0u64)) {
																	'b115: {
																		if v256 {
																			if ((0u32 < a4)) {
																				(v274, v275, v276) = (v255, 0u32, v244);
																				'l123: loop {
																					v277 = add_r(a7, v243);
																					v278 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v274, splat64(a0 as u64), splat(a1 as u32), v242);
																					v279 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v274, splat64(a0 as u64), v278);
																					v281 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v274, 80);
																					v283 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v274, v279, v242, splat(v275 as u32));
																					v284 = bsl_w(v274, v283, v276);
																					i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v274, a6, v277, v275, v284);
																					v286 = bic_r(v274, v204);
																					v287 = any(&v286);
																					if v287 {
																						v307 = v275.wrapping_add(1u32);
																						if v287 {
																							if ((v307 < a4)) {
																								(v274, v275, v276) = (v286, v307, v284);
																								continue 'l123;
																							} else {
																								v289 = v284;
																								break 'b115;
																							}
																						} else {
																							v289 = v284;
																							break 'b115;
																						}
																					} else {
																						v289 = v284;
																						break 'b115;
																					}
																				}
																			} else {
																				v289 = v244;
																				break 'b115;
																			}
																		} else {
																			v289 = v244;
																			break 'b115;
																		}
																	}
																	v290 = bic_r(v255, v204);
																	v291 = add_r(a7, v243);
																	v293 = (((base_on(&v290, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v294 = mul_r(splat(4u32 as u32), v291);
																	{ let i = words1(v294); stj_u32(v290, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v293 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i281c055aa4d9e46a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v290, a6, v291, (-1i64 as i32));
																	(v269, v270) = (v290, v289);
																	break 'b104;
																} else {
																	(v269, v270) = (v255, v244);
																	break 'b104;
																}
															}
															v272 = bsl_r(v269, add_r(v243, splat(1u32 as u32)), v243);
															(v262, v263) = (v272, v270);
															break 'b95;
														} else {
															(v262, v263) = (v243, v244);
															break 'b95;
														}
													}
													v264 = bic_r(v249, v204);
													v265 = any(&v264);
													if v265 {
														v315 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v264, v189);
														(v241, v242, v243, v244) = (v264, v315, v262, v263);
														continue 'l66;
													} else {
														v238 = v262;
														break 'b74;
													}
												} else {
													v238 = v243;
													break 'b74;
												}
											} else {
												v238 = v243;
												break 'b74;
											}
										}
									} else {
										v236 = id110e1a5906b0abf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a0, a1);
										if v207 {
											if ((0u32 < v236)) {
												(v318, v319, v320) = (0u32, splat(0u32 as u32), splat64(v17 as u64));
												'l79: loop {
													'b98: {
														v321 = i4f8884363a305f9d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a0, a1, v318);
														v322 = v321;
														v323 = and_r(v206, v322);
														v324 = any(&v323);
														if v324 {
															'b109: {
																if ((a6 != 0u64)) {
																	'b118: {
																		if v324 {
																			if ((0u32 < a4)) {
																				(v344, v345, v346) = (v323, 0u32, v320);
																				'l124: loop {
																					v347 = add_r(a7, v319);
																					v348 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v344, splat64(a0 as u64), splat(a1 as u32), splat(v318 as u32));
																					v349 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v344, splat64(a0 as u64), v348);
																					v351 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v344, 80);
																					v353 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v344, v349, splat(v318 as u32), splat(v345 as u32));
																					v354 = bsl_w(v344, v353, v346);
																					i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v344, a6, v347, v345, v354);
																					v356 = bic_r(v344, v204);
																					v357 = any(&v356);
																					if v357 {
																						v377 = v345.wrapping_add(1u32);
																						if v357 {
																							if ((v377 < a4)) {
																								(v344, v345, v346) = (v356, v377, v354);
																								continue 'l124;
																							} else {
																								v359 = v354;
																								break 'b118;
																							}
																						} else {
																							v359 = v354;
																							break 'b118;
																						}
																					} else {
																						v359 = v354;
																						break 'b118;
																					}
																				}
																			} else {
																				v359 = v320;
																				break 'b118;
																			}
																		} else {
																			v359 = v320;
																			break 'b118;
																		}
																	}
																	v360 = bic_r(v323, v204);
																	v361 = add_r(a7, v319);
																	v363 = (((base_on(&v360, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v364 = mul_r(splat(4u32 as u32), v361);
																	{ let i = words1(v364); stj_u32(v360, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v363 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i281c055aa4d9e46a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v360, a6, v361, (-1i64 as i32));
																	(v339, v340) = (v360, v359);
																	break 'b109;
																} else {
																	(v339, v340) = (v323, v320);
																	break 'b109;
																}
															}
															v342 = bsl_r(v339, add_r(v319, splat(1u32 as u32)), v319);
															(v334, v335) = (v342, v340);
															break 'b98;
														} else {
															(v334, v335) = (v319, v320);
															break 'b98;
														}
													}
													if v207 {
														v385 = v318.wrapping_add(1u32);
														if v207 {
															if ((v385 < v236)) {
																(v318, v319, v320) = (v385, v334, v335);
																continue 'l79;
															} else {
																v238 = v334;
																break 'b74;
															}
														} else {
															v238 = v334;
															break 'b74;
														}
													} else {
														v238 = v334;
														break 'b74;
													}
												}
											} else {
												v238 = splat(0u32 as u32);
												break 'b74;
											}
										} else {
											v238 = splat(0u32 as u32);
											break 'b74;
										}
									}
								}
								'b90: {
									if ((a6 != 0u64)) {
										'b101: {
											if v207 {
												if ((0u32 < a4)) {
													v398 = 0u32;
													'l112: loop {
														v399 = add_r(a7, v238);
														v400 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a2, a3, v398);
														i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a6, v399, v398, v400);
														if v207 {
															v419 = v398.wrapping_add(1u32);
															if v207 {
																if ((v419 < a4)) {
																	v398 = v419;
																	continue 'l112;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v403 = add_r(a7, v238);
										v405 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v406 = mul_r(splat(4u32 as u32), v403);
										{ let i = words1(v406); stj_u32(v206, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v405 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i281c055aa4d9e46a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v206, a6, v403, (1i64 as i32));
										break 'b90;
									} else {
										break 'b90;
									}
								}
								v396 = bsl_r(v206, add_r(v238, splat(1u32 as u32)), v205);
								v44 = v396;
								break 'b5;
							} else {
								v44 = v205;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `same_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb954020ea6a1549(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v33: u64;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v48: u32;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, 0u32, splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(splat(v16 as u32), a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v33 = (4u32.wrapping_mul(v16) as u64);
					v36 = and_r((lo::<1, 2>(shr64(a1, (v33 as u32) % 64))), splat(15u32 as u32));
					v37 = ia4533d49de2462de(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a3, v36);
					v38 = ia4533d49de2462de(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `sk_clear`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbb1798344b2266e(cx: Cx, k: R<1>, a0: u64) {
	let mut v2: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: bool;
	let mut v26: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v41: u32;
	v2 = k;
	(((a0 as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(0u64);
	v19 = 0u32;
	'l1: loop {
		'b6: {
			v20 = a0.wrapping_add(80u64);
			(((v20.wrapping_add(((v19 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
			v24 = any(&v2);
			if v24 {
				v26 = v19.wrapping_add(1u32);
				if v24 {
					if ((v26 < 256u32)) {
						v19 = v26;
						continue 'l1;
					} else {
						v34 = 0u32;
						break 'b6;
					}
				} else {
					v34 = 0u32;
					break 'b6;
				}
			} else {
				v34 = 0u32;
				break 'b6;
			}
		}
		'l6: loop {
			v35 = a0.wrapping_add(336u64);
			(((v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64))) as u64)) as *mut i32).write_unaligned((0i64 as i32));
			if v24 {
				v41 = v34.wrapping_add(1u32);
				if v24 {
					if ((v41 < 256u32)) {
						v34 = v41;
						continue 'l6;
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

/// `src_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc13932f57a37166(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v13: R<1>;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v49: bool;
	let mut v56: u32;
	let mut v57: u64;
	let mut v62: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v71: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v78: u32;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v95: u32;
	v2 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v17 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
	v20 = (cx.fp as u64).wrapping_add(7424);
	v21 = (cx.fp as u64).wrapping_add(9984);
	if0f878fe65053d93(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v17);
	v23 = (cx.fp as u64).wrapping_add(27136);
	core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 80);
	core::ptr::copy((v21 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
	v27 = (((v21.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v29 = (((v21.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v31 = (((v21.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v33 = (((v21.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	(v35, v36, v37, v38, v39, v40, v41) = (v31, v29, a1, 0u32, v27, v13, v33);
	'l1: loop {
		'b9: {
			'b4: {
				v42 = v35.wrapping_sub(v36);
				v43 = ic95f4a92d04dfbd1(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v20);
				v44 = v42.wrapping_add(v43);
				if ((v37 < v44)) {
					break 'b4;
				} else {
					if ((v38.wrapping_add(1u32) == v19)) {
						break 'b4;
					} else {
						v56 = v37.wrapping_sub(v44);
						v57 = (cx.fp as u64).wrapping_add(13312);
						if0f878fe65053d93(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v41);
						core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 80);
						core::ptr::copy((v57 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
						v62 = (((v57.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
						v64 = (((v57.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v66 = (((v57.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v68 = (((v57.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						(v86, v87, v88, v89, v90, v91) = (v40, v66, v64, v56, v62, v68);
						break 'b9;
					}
				}
			}
			'b10: {
				(((a3 as u64)) as *mut u8).write_unaligned((((v37 >= v42)) as u8));
				v49 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
				if v49 {
					v71 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v74 = i5a9f8b0602ad00a1(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v2, v39, 0u32, v71.wrapping_add(v37).wrapping_sub(v42), 1u32, 0u64);
					v76 = (((v74 as i64)) as u32);
					v80 = v76;
					break 'b10;
				} else {
					v78 = v36.wrapping_add(v37);
					v80 = v78;
					break 'b10;
				}
			}
			(((a2 as u64)) as *mut u32).write_unaligned(v80);
			v82 = (cx.fp as u64).wrapping_add(15872);
			core::ptr::copy((v20 as u64) as *const u8, (v82 as u64) as *mut u8, 80);
			v84 = orr_r(v40, v2);
			(v86, v87, v88, v89, v90, v91) = (v84, v35, v36, v37, v39, v41);
			break 'b9;
		}
		v92 = bic_r(v2, v86);
		v93 = any(&v92);
		if v93 {
			v95 = v38.wrapping_add(1u32);
			if v93 {
				(v35, v36, v37, v38, v39, v40, v41) = (v87, v88, v89, v95, v90, v86, v91);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc1e33b853adac3e(cx: Cx) {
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
	iae4760f0dfc23d09(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc1eac83a74c8c14(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v8 = 0i64;
		v9 = a3;
		v10 = and_r(v1, v9);
		v11 = lda_u32(a1, v10);
		v14 = and_r(a3, ceq_r(v11, splat(0u32 as u32)));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v14);
		v17 = any(&v15);
		if v17 {
			v20 = lda_u32(add64(a1, splat64(16u64 as u64)), v15);
			v22 = ib1f2b5bdba07b1eb(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v15, a0, add_r(v20, a2), 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat64(v8 as u64);
			break 'b3;
		}
	}
	return bsl_w(v16, splat64((0i64 as i64) as u64), v25);
}

/// `delta_runs_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc6363c003a08add(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v6: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v28: u64;
	let mut v24: u8;
	let mut v29: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v62: u64;
	let mut v66: u64;
	let mut v51: u64;
	let mut v52: bool;
	let mut v63: u64;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: u64;
	let mut v54: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v86: bool;
	let mut v99: u64;
	let mut v102: u64;
	let mut v103: bool;
	let mut v105: u32;
	'b4: {
		v6 = k;
		v16 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v17 = (0u32 < a1);
		if v17 {
			(v19, v20) = (v16, 0u32);
			'l3: loop {
				'b9: {
					v24 = (((a0.wrapping_add(((376u32.wrapping_add(v20) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) == 1u32)) {
						v45 = 8u32;
						break 'b9;
					} else {
						v45 = 4u32;
						break 'b9;
					}
				}
				v51 = v19.wrapping_add((((v45 as u64)).wrapping_mul(a2))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v52 = any(&v6);
				if v52 {
					v54 = v20.wrapping_add(1u32);
					if v52 {
						if ((v54 < a1)) {
							(v19, v20) = (v51, v54);
							continue 'l3;
						} else {
							v28 = v51;
							break 'b4;
						}
					} else {
						v28 = v51;
						break 'b4;
					}
				} else {
					v28 = v51;
					break 'b4;
				}
			}
		} else {
			v28 = v16;
			break 'b4;
		}
	}
	'b11: {
		v29 = 4u64.wrapping_mul(a2);
		v37 = v28.wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v38 = 2u64.wrapping_mul(a2);
		if ((16u64 < v38)) {
			v62 = 16u64;
			'l10: loop {
				v63 = v62.wrapping_mul(2u64);
				v64 = any(&v6);
				if v64 {
					if ((v63 < v38)) {
						v62 = v63;
						continue 'l10;
					} else {
						v66 = v63;
						break 'b11;
					}
				} else {
					v66 = v63;
					break 'b11;
				}
			}
		} else {
			v66 = 16u64;
			break 'b11;
		}
	}
	'b23: {
		v67 = 4u64.wrapping_mul(v66);
		v75 = v37.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		if v17 {
			(v84, v85) = (0u32, v75);
			'l22: loop {
				'b28: {
					v86 = iea93dcaa6c8203cf(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0, v84);
					if v86 {
						v99 = v85.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
						v102 = v99;
						break 'b28;
					} else {
						v102 = v85;
						break 'b28;
					}
				}
				v103 = any(&v6);
				if v103 {
					v105 = v84.wrapping_add(1u32);
					if v103 {
						if ((v105 < a1)) {
							(v84, v85) = (v105, v102);
							continue 'l22;
						} else {
							v88 = v102;
							break 'b23;
						}
					} else {
						v88 = v102;
						break 'b23;
					}
				} else {
					v88 = v102;
					break 'b23;
				}
			}
		} else {
			v88 = v75;
			break 'b23;
		}
	}
	return v88;
}

