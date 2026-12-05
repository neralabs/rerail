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
pub(super) unsafe fn i42494d9244ad9946(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
															v839 = ib3b9fdc28cd04893(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v836, v87, v149, v152, v155, v158, v170, v161, v164, v837, v165, v167);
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
																v911 = ib3b9fdc28cd04893(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v907, v87, v149, v152, v155, v158, v170, v161, v164, v908, v165, v167);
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

/// `wave_gate_lowest`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42abf751ecda252b(cx: Cx) {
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
	i009b44bf52cbf1b9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `member_kill`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42c5f03e0c02582b(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v112: bool;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v114: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v141: u32;
	let mut v144: R<1>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v19 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 1]));
		v21 = ceq_r(v19, R([vdupq_n_u32(0); 1]));
		v22 = and_r(v3, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add64(a1, splat64(16u64 as u64));
			v26 = lda_u64(v25, v22);
			v27 = lda_u64(v25, v22);
			v29 = lda_u32(add64(v27, splat64(8u64 as u64)), v22);
			v31 = i550bd95ef1fea039(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v22, v26, 0u32, add_r(v29, a2), splat(1u32 as u32), 0u64);
			v33 = lo::<1, 2>(v31);
			(v36, v37) = (v22, v33);
			break 'b3;
		} else {
			(v36, v37) = (v8, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v3, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = lda_u64(a1, v38);
				v42 = i23898f968db98891(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v38, v41, a2);
				v43 = ceq_r(v42, R([vdupq_n_u32(0); 1]));
				v44 = v43;
				v45 = bic_r(v38, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u64(a1, v45);
					v52 = i84f1cdf56ba5c304(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v45, v51, a2);
					v54 = bsl_r(v45, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v52.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v43);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v43;
					break 'b9;
				}
			}
			v58 = v57;
			v59 = and_r(v38, v58);
			v60 = bsl_r(v59, splat(4294967295u32 as u32), v37);
			v61 = orr_r(v36, v59);
			v62 = bic_r(v38, v61);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = fla((cx.fp as u64).wrapping_add(8448), 352);
					v67 = lda_u32(add64(a1, splat64(52u64 as u64)), v62);
					v68 = lda_u64(a1, v62);
					v69 = add64(a1, splat64(56u64 as u64));
					v70 = lda_u32(v69, v62);
					v71 = fla((cx.fp as u64).wrapping_add(19712), 352);
					v72 = (l64(v68)[first(&v62) & 7] as u64);
					v74 = eq64(v68, splat64(v72 as u64));
					v75 = bic_r(v62, v74);
					v76 = any(&v75);
					if v76 {
						i22c781f917318a2d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, splat64(a0 as u64), v67, v68, a2, v70);
						v80 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b14;
					} else {
						id755563545838a36(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, a0, v67, v72, a2, v70);
						v84 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b14;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(19712), &v62, 352);
				v88 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, v65);
				(v90, v91, v92, v93) = (v62, v88, v61, v60);
				'l15: loop {
					'b20: {
						v94 = any(&v90);
						if v94 {
							v102 = cne_r(v91, splat(4294967295u32 as u32));
							v103 = and_r(v90, v102);
							v104 = any(&v103);
							if v104 {
								(v109, v110, v111) = (v103, 0u32, splat(if true { u32::MAX } else { 0 }));
								'l21: loop {
									'b26: {
										v112 = any(&v109);
										if v112 {
											v123 = lda_u32(v69, v109);
											v126 = and_r(clt_r(splat(v110 as u32), v123), v111);
											v127 = and_r(v109, v126);
											v128 = any(&v127);
											if v128 {
												v132 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v127, add64(v65, splat64(184u64 as u64)), v91, splat(v110 as u32));
												v133 = lda_u64(a1, v127);
												v134 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v127, v133, a2, splat(v110 as u32));
												v136 = bsl_r(v127, eq64(v132, v134), v111);
												v137 = bic_r(v127, v92);
												v138 = any(&v137);
												if v138 {
													v141 = v110.wrapping_add(1u32);
													(v109, v110, v111) = (v137, v141, v136);
													continue 'l21;
												} else {
													v114 = v136;
													break 'b26;
												}
											} else {
												v114 = v111;
												break 'b26;
											}
										} else {
											v114 = v111;
											break 'b26;
										}
									}
									v115 = bic_r(v103, v92);
									v116 = v114;
									v117 = and_r(v115, v116);
									v118 = bsl_r(v117, v91, v93);
									v119 = orr_r(v92, v117);
									v120 = bic_r(v103, v119);
									v121 = any(&v120);
									if v121 {
										v144 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v120, v65);
										(v90, v91, v92, v93) = (v120, v144, v119, v118);
										continue 'l15;
									} else {
										(v96, v97) = (v119, v118);
										break 'b20;
									}
								}
							} else {
								(v96, v97) = (v92, v93);
								break 'b20;
							}
						} else {
							(v96, v97) = (v92, v93);
							break 'b20;
						}
					}
					v98 = bic_r(v62, v96);
					v99 = bsl_r(v98, splat(4294967295u32 as u32), v97);
					v49 = v99;
					break 'b8;
				}
			} else {
				v49 = v60;
				break 'b8;
			}
		} else {
			v49 = v37;
			break 'b8;
		}
	}
	return v49;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42fbd012cc59d9db(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	v1 = k;
	v8 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = i86d6e0d235dea2f1(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<1, 2>(v8)), 0u32, 1u32, a3);
	v14 = clt_r(v12, splat(1u32 as u32));
	v15 = bic_r(v1, v14);
	return bsl_r(v15, v12, splat(1u32 as u32));
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42fc00e0725d1982(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v110: R<1>;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v17 = (l64(a0)[first(&v4) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v23 = clt_r(a1, a2);
			v24 = v23;
			v25 = and_r(v4, v24);
			v28 = lda_u8(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v25);
			v32 = and_r(v23, ceq_r(v28, splat((43i64 as i32) as u32)));
			v33 = and_r(v4, v32);
			v35 = bsl_r(v33, add_r(a1, splat(1u32 as u32)), a1);
			v37 = ceq_r(v35, a2);
			v38 = and_r(v4, v37);
			v39 = bic_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v48, v49, v50, v51, v52, v53, v54) = (v39, v35, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v38, splat64(0u64 as u64));
				'l6: loop {
					'b11: {
						v55 = any(&v48);
						if v55 {
							v65 = clt_r(v49, a2);
							v66 = and_r(v48, v65);
							v67 = any(&v66);
							if v67 {
								v72 = lda_u8(add64(a0, cat_w(v49, R([vdupq_n_u32(0); 1]))), v66);
								v73 = v72;
								v74 = sub_r(v73, splat(48u32 as u32));
								v76 = clt_r(v74, splat(10u32 as u32));
								v77 = and_r(v66, v76);
								v78 = bic_r(v66, v76);
								v79 = bsl_r(v77, v74, v50);
								v81 = sub_r(orr_r(v73, splat(32u32 as u32)), splat(97u32 as u32));
								v83 = clt_r(v81, splat(6u32 as u32));
								v84 = and_r(v78, v83);
								v85 = bic_r(v78, v83);
								v88 = bsl_r(v85, splat(16u32 as u32), bsl_r(v84, add_r(v81, splat(10u32 as u32)), v51));
								v89 = bsl_r(v78, v88, v79);
								v91 = ceq_r(v89, splat(16u32 as u32));
								v92 = and_r(v66, v91);
								v93 = bsl_r(v92, splat(4294967295u32 as u32), v52);
								v94 = orr_r(v53, v92);
								v95 = bic_r(v66, v94);
								v96 = mul64(v54, splat64(16u64 as u64));
								v99 = bsl_w(v95, add64(v96, cat_w(v89, R([vdupq_n_u32(0); 1]))), v54);
								v101 = lt64(splat64(4294967295u64 as u64), v99);
								v102 = and_r(v95, v101);
								v103 = bsl_r(v102, splat(4294967295u32 as u32), v93);
								v104 = orr_r(v94, v102);
								v105 = bic_r(v66, v104);
								v106 = any(&v105);
								if v106 {
									v110 = bsl_r(v105, add_r(v49, splat(1u32 as u32)), v49);
									(v48, v49, v50, v51, v52, v53, v54) = (v105, v110, v89, v88, v103, v104, v99);
									continue 'l6;
								} else {
									(v57, v58, v59) = (v104, v99, v103);
									break 'b11;
								}
							} else {
								(v57, v58, v59) = (v53, v54, v52);
								break 'b11;
							}
						} else {
							(v57, v58, v59) = (v53, v54, v52);
							break 'b11;
						}
					}
					v60 = bic_r(v39, v57);
					v62 = bsl_r(v60, (lo::<1, 2>(v58)), v59);
					v44 = v62;
					break 'b5;
				}
			} else {
				v44 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v42 = i55d14f44ebbc9e35(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, a1, a2);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `perm_span`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4332ecc36af9dcad(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = ia26b99064a011e78(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `consolidate_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i435aee2fa72139eb(cx: Cx) {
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
	i34d1b50c8cdb347c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i436fd30ddf063a33(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: u32;
	v2 = k;
	v12 = lda_u32(add64(a0, splat64(488u64 as u64)), v2);
	v17 = lda_u32(add64(a0, cat_w(add_r(v12, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
	v21 = lda_u32(add64(a0, cat_w(add_r(v17, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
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
					v42 = lda_u32(add64(a0, cat_w(add_r(v26, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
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

/// `anti_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43ad1967d3bca6fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `k0_args`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43b25ee90622f914(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v51: i64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(32u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = i3b13a440ccf36fb0(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v11 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = if11e1822f176a64a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, splat64(a0 as u64), v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v52 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							if03742c3025cd392(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, splat64(v51 as u64), v52, v53, v54, v57, cat_w(v24, R([vdupq_n_u32(0); 1])));
							v60 = ie8fa7c8dcff905a9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, splat64(a0 as u64), splat64(a1 as u64), v24, splat64(a5 as u64));
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = ic82071cbf6fe386e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, a0, a4, v24);
						(v23, v24, v25, v26, v27) = (v71, v74, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43def261913ab84d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v26 = and_r(v23, splat(((!a3.wrapping_sub(1u32))) as u32));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, splat64(((a2 as u64)) as u64)));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v26, splat(a2 as u32))); let b = bits(&v36); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i440a965f15109a5e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v38 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, a1);
		v39 = i2931834f6d7fb064(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = i0ed17aff988e012c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((cx.fp as u64).wrapping_add(8704), 80);
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v76, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v62, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v71, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v61, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v73, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v75, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v39, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = i5ac5ada1e3c7014d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((cx.fp as u64).wrapping_add(8704), 80);
		{ let i = words1(iota(0)); stj_u64(v107, v113, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v117, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v121, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v155, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v139, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v125, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v123, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v140, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v150, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v152, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v154, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v39, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i442b33796f93746d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i64e8626e16e952d8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_filter_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i442d461a90ae3854(cx: Cx) {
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
	i937afd4353a3ff01(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

