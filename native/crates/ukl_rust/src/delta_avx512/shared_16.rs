//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cf4fffb0cf7a55e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v25: R<1>;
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
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v194: R<1>;
	let mut v195: u32;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v199: R<1>;
	let mut v215: u32;
	let mut v216: bool;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v219: bool;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v238: u64;
	let mut v239: bool;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v231: u32;
	let mut v251: u32;
	let mut v252: u64;
	let mut v254: u32;
	let mut v255: bool;
	let mut v259: u32;
	let mut v260: bool;
	let mut v263: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v279: u32;
	let mut v281: u32;
	let mut v287: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v303: R<1>;
	let mut v308: u32;
	let mut v309: u64;
	let mut v311: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v336: R<1>;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v788: u32;
	let mut v789: R<2>;
	let mut v791: R<2>;
	let mut v321: u32;
	let mut v323: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v339: bool;
	let mut v795: R<1>;
	let mut v796: u32;
	let mut v797: R<1>;
	let mut v326: u32;
	let mut v347: u32;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v341: R<1>;
	let mut v798: bool;
	let mut v949: R<1>;
	let mut v950: u32;
	let mut v951: R<1>;
	let mut v354: u32;
	let mut v360: u32;
	let mut v361: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v800: R<1>;
	let mut v952: bool;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v814: u32;
	let mut v815: bool;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: bool;
	let mut v954: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v431: bool;
	let mut v818: u32;
	let mut v825: u32;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v852: u32;
	let mut v853: u64;
	let mut v854: u32;
	let mut v855: u32;
	let mut v859: R<2>;
	let mut v962: u32;
	let mut v963: bool;
	let mut v375: u32;
	let mut v381: u32;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v863: R<1>;
	let mut v864: u32;
	let mut v865: R<1>;
	let mut v866: R<2>;
	let mut v971: R<1>;
	let mut v967: bool;
	let mut v969: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v439: u32;
	let mut v441: u32;
	let mut v442: u32;
	let mut v456: R<1>;
	let mut v457: u32;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v836: u32;
	let mut v838: R<1>;
	let mut v841: R<1>;
	let mut v867: bool;
	let mut v939: u32;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v976: bool;
	let mut v1003: u32;
	let mut v1004: R<2>;
	let mut v1006: R<2>;
	let mut v396: u32;
	let mut v397: R<2>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v405: R<1>;
	let mut v460: bool;
	let mut v842: R<1>;
	let mut v843: bool;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v979: u32;
	let mut v985: u64;
	let mut v989: R<1>;
	let mut v992: R<1>;
	let mut v1010: R<1>;
	let mut v1011: u32;
	let mut v1012: R<1>;
	let mut v409: R<2>;
	let mut v410: u64;
	let mut v412: u64;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v845: u32;
	let mut v875: u32;
	let mut v876: bool;
	let mut v993: R<1>;
	let mut v994: bool;
	let mut v1013: bool;
	let mut v1126: u64;
	let mut v1127: u64;
	let mut v422: R<1>;
	let mut v424: u32;
	let mut v472: u32;
	let mut v474: u32;
	let mut v479: u32;
	let mut v483: u32;
	let mut v486: R<1>;
	let mut v487: u32;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v464: bool;
	let mut v892: R<1>;
	let mut v880: u32;
	let mut v887: u32;
	let mut v890: R<1>;
	let mut v996: u32;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: bool;
	let mut v1015: R<1>;
	let mut v490: bool;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v1029: u32;
	let mut v1030: bool;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v574: R<1>;
	let mut v575: u64;
	let mut v578: R<1>;
	let mut v581: R<1>;
	let mut v897: u32;
	let mut v899: R<1>;
	let mut v902: R<1>;
	let mut v1033: bool;
	let mut v1035: R<1>;
	let mut v1038: R<1>;
	let mut v1053: u32;
	let mut v1054: u64;
	let mut v1055: u32;
	let mut v1056: u32;
	let mut v1060: R<2>;
	let mut v503: u32;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: bool;
	let mut v1064: R<1>;
	let mut v1065: u32;
	let mut v1066: R<1>;
	let mut v1067: R<2>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v508: bool;
	let mut v564: u32;
	let mut v586: u64;
	let mut v587: bool;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: bool;
	let mut v922: R<1>;
	let mut v923: R<2>;
	let mut v1046: u32;
	let mut v1068: bool;
	let mut v1118: u32;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v591: R<1>;
	let mut v927: u32;
	let mut v929: R<1>;
	let mut v930: u32;
	let mut v933: R<2>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: bool;
	let mut v561: u32;
	let mut v524: u32;
	let mut v525: u64;
	let mut v527: u32;
	let mut v594: u32;
	let mut v595: u64;
	let mut v598: R<1>;
	let mut v599: u32;
	let mut v936: u32;
	let mut v1076: u32;
	let mut v1077: bool;
	let mut v532: u32;
	let mut v535: u32;
	let mut v600: bool;
	let mut v1084: R<1>;
	let mut v1081: bool;
	let mut v1082: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: bool;
	let mut v539: bool;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v626: R<1>;
	let mut v627: u32;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v1092: u32;
	let mut v1098: u64;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1105: R<1>;
	let mut v1107: R<2>;
	let mut v1110: R<1>;
	let mut v1111: R<2>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v623: u32;
	let mut v630: bool;
	let mut v1112: R<1>;
	let mut v1113: bool;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v547: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: bool;
	let mut v1115: u32;
	let mut v639: u32;
	let mut v641: u32;
	let mut v646: u32;
	let mut v650: u32;
	let mut v653: R<1>;
	let mut v654: u32;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v670: u32;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v675: bool;
	let mut v779: u32;
	let mut v682: R<1>;
	let mut v683: bool;
	let mut v776: u32;
	let mut v685: u32;
	let mut v686: u32;
	let mut v688: R<1>;
	let mut v693: u32;
	let mut v694: u64;
	let mut v696: u32;
	let mut v701: u32;
	let mut v704: u32;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: bool;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v715: R<1>;
	let mut v717: R<2>;
	let mut v720: R<1>;
	let mut v724: R<1>;
	let mut v728: R<1>;
	let mut v730: R<2>;
	let mut v747: R<1>;
	let mut v748: u32;
	let mut v749: bool;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: bool;
	let mut v764: u32;
	let mut v765: R<1>;
	let mut v769: R<1>;
	let mut v770: bool;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v773: u32;
	v25 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(16u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v25, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v25, v132);
		v134 = bic_r(v25, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v182);
				v185 = (((v101.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v185);
				v187 = (cx.fp as u64).wrapping_add(24320);
				idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32, v186);
				v189 = (cx.fp as u64).wrapping_add(35840);
				core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 56);
				core::ptr::copy((v187 as u64) as *const u8, (v177 as u64) as *mut u8, 56);
				(v194, v195, v196) = (v150, 0u32, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v197 = any(&v194);
						if v197 {
							v210 = splat(if ((v195 < v176)) { u32::MAX } else { 0 });
							v211 = and_r(v194, v210);
							v212 = any(&v211);
							if v212 {
								'b23: {
									v215 = iadcad4a70c075e40(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v211, v156, v165, v168, v195, v172, v174);
									v216 = (v215 != 4294967295u32);
									if v216 {
										v219 = i08b67f70a9ab31b0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v211, v156, v165, v168, v195, v172);
										v220 = bsl_r(v211, splat(if v219 { u32::MAX } else { 0 }), splat(if v216 { u32::MAX } else { 0 }));
										v223 = v220;
										break 'b23;
									} else {
										v223 = splat(if v216 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v224 = v223;
								v225 = and_r(v211, v224);
								v227 = bsl_r(v225, add_r(v196, splat(1u32 as u32)), v196);
								v228 = bic_r(v211, v149);
								v229 = any(&v228);
								if v229 {
									v231 = v195.wrapping_add(1u32);
									(v194, v195, v196) = (v228, v231, v227);
									continue 'l13;
								} else {
									v199 = v227;
									break 'b18;
								}
							} else {
								v199 = v196;
								break 'b18;
							}
						} else {
							v199 = v196;
							break 'b18;
						}
					}
					'b24: {
						v200 = (((v178 as u64)) as *const u32).read_unaligned();
						v201 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v200);
						v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v204 = cgt_r(v199, splat(0u32 as u32));
						v205 = v204;
						v206 = and_r(v150, v205);
						v207 = any(&v206);
						if v207 {
							v238 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v203 as u32), v199))), R([vdupq_n_u32(0); 1])))[first(&v206) & 15] as u64);
							v239 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v206, v112, 14u32, v238);
							v241 = bsl_r(v206, splat(if ((!v239)) { u32::MAX } else { 0 }), v204);
							v244 = v241;
							break 'b24;
						} else {
							v244 = v204;
							break 'b24;
						}
					}
					v245 = v244;
					v246 = and_r(v150, v245);
					v247 = orr_r(v149, v246);
					v248 = bic_r(v150, v247);
					v249 = any(&v248);
					if v249 {
						'b31: {
							v251 = (((v178 as u64)) as *const u32).read_unaligned();
							v252 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v248, v87, v251);
							v254 = (((v252.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v255 = (v254 != 0u32);
							if v255 {
								v259 = (((v252.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v260 = (v259 == 0u32);
								v263 = v260;
								break 'b31;
							} else {
								v263 = v255;
								break 'b31;
							}
						}
						'b36: {
							v264 = splat(if v263 { u32::MAX } else { 0 });
							v265 = and_r(v248, v264);
							v266 = any(&v265);
							if v266 {
								'b38: {
									if v266 {
										(v274, v275, v276, v277) = (v265, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l37: loop {
											'b49: {
												v279 = v174.wrapping_mul(8u32).wrapping_add(v275);
												v281 = (((base_on(&v274, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v287 = (((base_on(&v274, (v165.wrapping_add(((v281.wrapping_add(128u32.wrapping_mul(v279)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v290 = splat(if ((!((v287 != 0u32)))) { u32::MAX } else { 0 });
												v291 = and_r(v274, v290);
												v292 = bic_r(v274, v291);
												v293 = bic_r(v292, v247);
												v294 = any(&v293);
												if v294 {
													v303 = bsl_r(v293, splat(if true { u32::MAX } else { 0 }), v276);
													v308 = (((v101.wrapping_add((((5u32.wrapping_add(v275) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v309 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v293, v87, v308);
													v311 = (((v309.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
													if ((v311 == 810440018u32)) {
														v321 = (((v309.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
														v323 = bsl_r(v293, add_r(v277, splat(v321 as u32)), v277);
														(v315, v316) = (v303, v323);
														break 'b49;
													} else {
														(v315, v316) = (v303, v277);
														break 'b49;
													}
												} else {
													(v315, v316) = (v276, v277);
													break 'b49;
												}
											}
											v317 = bic_r(v274, v247);
											v318 = any(&v317);
											if v318 {
												v326 = v275.wrapping_add(1u32);
												if v318 {
													if ((v326 < 8u32)) {
														(v274, v275, v276, v277) = (v317, v326, v315, v316);
														continue 'l37;
													} else {
														(v296, v297) = (v316, v315);
														break 'b38;
													}
												} else {
													(v296, v297) = (v316, v315);
													break 'b38;
												}
											} else {
												(v296, v297) = (v316, v315);
												break 'b38;
											}
										}
									} else {
										(v296, v297) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b38;
									}
								}
								v298 = bic_r(v265, v247);
								v299 = any(&v298);
								if v299 {
									(v336, v337, v338) = (v298, 0u32, v296);
									'l50: loop {
										'b64: {
											v339 = any(&v336);
											if v339 {
												v347 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v349 = splat(if ((v337 < v347)) { u32::MAX } else { 0 });
												v350 = and_r(v336, v349);
												v351 = any(&v350);
												if v351 {
													'b79: {
														v354 = 8u32.wrapping_mul(v337);
														v360 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v354.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v361 = (v360 != 4294967295u32);
														if v361 {
															v366 = bsl_r(v350, splat(if ((v360.checked_div(8u32).unwrap_or(0) == v174)) { u32::MAX } else { 0 }), splat(if v361 { u32::MAX } else { 0 }));
															v369 = v366;
															break 'b79;
														} else {
															v369 = splat(if v361 { u32::MAX } else { 0 });
															break 'b79;
														}
													}
													'b100: {
														v370 = v369;
														v371 = and_r(v350, v370);
														v372 = any(&v371);
														if v372 {
															v375 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v381 = (((v165.wrapping_add(((v375.wrapping_add(128u32.wrapping_mul(v360)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v383 = bsl_r(v371, splat(if ((v381 != 0u32)) { u32::MAX } else { 0 }), v369);
															v386 = v383;
															break 'b100;
														} else {
															v386 = v369;
															break 'b100;
														}
													}
													'b126: {
														v387 = v386;
														v388 = and_r(v350, v387);
														v389 = any(&v388);
														if v389 {
															'b139: {
																v396 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v354.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v397 = fla((cx.fp as u64).wrapping_add(32256), 176);
																cpy(at((cx.fp as u64).wrapping_add(32256), iota(0), 176), [(v87 as u64); 16], &v388, 176);
																v400 = splat(if ((v396 == 4294967295u32)) { u32::MAX } else { 0 });
																v401 = bic_r(v388, v400);
																v402 = any(&v401);
																if v402 {
																	v409 = fla((cx.fp as u64).wrapping_add(38144), 80);
																	v410 = (l64(v397)[first(&v401) & 15] as u64);
																	i73d3ca0a68241ced(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v401, v410, v396);
																	v412 = (cx.fp as u64).wrapping_add(50176);
																	cpy(at((cx.fp as u64).wrapping_add(38144), iota(0), 80), [(v412 as u64); 16], &v401, 80);
																	v415 = ld_u32(((cx.fp as u64).wrapping_add(38144).wrapping_add(48u64)) as *const u8, iota(0), 80);
																	v416 = (((cx.fp as u64).wrapping_add(38144).wrapping_add(48u64).wrapping_add(first(&v401) as u64 * 80)) as *const u32).read_unaligned();
																	v417 = bsl_r(v401, splat(v416 as u32), splat(0u32 as u32));
																	v420 = v417;
																	break 'b139;
																} else {
																	v420 = splat(0u32 as u32);
																	break 'b139;
																}
															}
															v422 = bsl_r(v388, add_r(v338, v420), v338);
															v405 = v422;
															break 'b126;
														} else {
															v405 = v338;
															break 'b126;
														}
													}
													v406 = bic_r(v350, v247);
													v407 = any(&v406);
													if v407 {
														v424 = v337.wrapping_add(1u32);
														(v336, v337, v338) = (v406, v424, v405);
														continue 'l50;
													} else {
														v341 = v405;
														break 'b64;
													}
												} else {
													v341 = v338;
													break 'b64;
												}
											} else {
												v341 = v338;
												break 'b64;
											}
										}
										v342 = v297;
										v343 = and_r(v298, v342);
										v344 = any(&v343);
										if v344 {
											(v429, v430) = (v343, splat(16u32 as u32));
											'l80: loop {
												'b103: {
													v431 = any(&v429);
													if v431 {
														v446 = clt_r(v430, mul_r(splat(2u32 as u32), v341));
														v447 = and_r(v429, v446);
														v448 = any(&v447);
														if v448 {
															v452 = bsl_r(v447, mul_r(v430, splat(2u32 as u32)), v430);
															v453 = bic_r(v447, v247);
															(v429, v430) = (v453, v452);
															continue 'l80;
														} else {
															break 'b103;
														}
													} else {
														break 'b103;
													}
												}
												v433 = bic_r(v343, v247);
												v435 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v430));
												v436 = add_r(v435, splat(4u32 as u32));
												v437 = add_r(v436, splat(160u32 as u32));
												v439 = (((base_on(&v433, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												v441 = (((base_on(&v433, (v156.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
												v442 = v439.wrapping_add(v441);
												(v456, v457, v458, v459) = (v433, 0u32, splat(0u32 as u32), v437);
												'l114: loop {
													'b144: {
														v460 = any(&v456);
														if v460 {
															v467 = splat(if ((v457 < v442)) { u32::MAX } else { 0 });
															v468 = and_r(v456, v467);
															v469 = any(&v468);
															if v469 {
																v472 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v468, v156, v457);
																v474 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v479 = (((v156.wrapping_add(((v474.wrapping_add(4u32.wrapping_mul(v472)) as u64))) as u64)) as *const u32).read_unaligned();
																v483 = (((v156.wrapping_add(((v479.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																(v486, v487, v488, v489) = (v468, 1u32, v458, v459);
																'l151: loop {
																	'b170: {
																		v490 = any(&v486);
																		if v490 {
																			v498 = splat(if ((v487 < v483)) { u32::MAX } else { 0 });
																			v499 = and_r(v486, v498);
																			v500 = any(&v499);
																			if v500 {
																				'b190: {
																					v503 = i27ac92e985202ef3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v156, v165, v174, v457, v487);
																					if ((v503 == 0u32)) {
																						(v513, v514) = (v488, v489);
																						break 'b190;
																					} else {
																						v508 = i6de0f1a2bf71f1d9(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v156, v165, v174, v457, v487, v503);
																						if ((!v508)) {
																							(v513, v514) = (v488, v489);
																							break 'b190;
																						} else {
																							if v500 {
																								'b219: {
																									v524 = (((v101.wrapping_add((((5u32.wrapping_add(((v503.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v525 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v87, v524);
																									v527 = (((v525.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									if ((v527 == 810440018u32)) {
																										v532 = (((v525.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																										v535 = v532;
																										break 'b219;
																									} else {
																										v535 = 0u32;
																										break 'b219;
																									}
																								}
																								(v537, v538) = (v499, splat(16u32 as u32));
																								'l223: loop {
																									'b237: {
																										v539 = any(&v537);
																										if v539 {
																											v551 = clt_r(v538, splat(2u32.wrapping_mul(v535) as u32));
																											v552 = and_r(v537, v551);
																											v553 = any(&v552);
																											if v553 {
																												v557 = bsl_r(v552, mul_r(v538, splat(2u32 as u32)), v538);
																												v558 = bic_r(v552, v247);
																												(v537, v538) = (v558, v557);
																												continue 'l223;
																											} else {
																												break 'b237;
																											}
																										} else {
																											break 'b237;
																										}
																									}
																									v541 = bic_r(v499, v247);
																									v543 = bsl_r(v541, add_r(v488, splat(1u32 as u32)), v488);
																									v547 = bsl_r(v541, add_r(v489, mul_r(splat(4u32 as u32), add_r(v538, splat(v535 as u32)))), v489);
																									(v513, v514) = (v543, v547);
																									break 'b190;
																								}
																							} else {
																								(v513, v514) = (v488, v489);
																								break 'b190;
																							}
																						}
																					}
																				}
																				v515 = bic_r(v499, v247);
																				v516 = any(&v515);
																				if v516 {
																					v561 = v487.wrapping_add(1u32);
																					(v486, v487, v488, v489) = (v515, v561, v513, v514);
																					continue 'l151;
																				} else {
																					(v492, v493) = (v513, v514);
																					break 'b170;
																				}
																			} else {
																				(v492, v493) = (v488, v489);
																				break 'b170;
																			}
																		} else {
																			(v492, v493) = (v488, v489);
																			break 'b170;
																		}
																	}
																	v494 = bic_r(v468, v247);
																	v495 = any(&v494);
																	if v495 {
																		v564 = v457.wrapping_add(1u32);
																		(v456, v457, v458, v459) = (v494, v564, v492, v493);
																		continue 'l114;
																	} else {
																		(v462, v463) = (v492, v493);
																		break 'b144;
																	}
																}
															} else {
																(v462, v463) = (v458, v459);
																break 'b144;
															}
														} else {
															(v462, v463) = (v458, v459);
															break 'b144;
														}
													}
													v464 = any(&v433);
													if v464 {
														'b171: {
															v568 = cgt_r(v462, splat(8u32 as u32));
															v569 = and_r(v433, v568);
															v570 = any(&v569);
															if v570 {
																{ let a = [(v252.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v569); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																v575 = v112.wrapping_add(360u64);
																(((v575 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v578 = orr_r(v247, v569);
																v581 = v578;
																break 'b171;
															} else {
																v581 = v247;
																break 'b171;
															}
														}
														v582 = bic_r(v433, v581);
														v583 = any(&v582);
														if v583 {
															v586 = (l64(cat_w(v463, R([vdupq_n_u32(0); 1])))[first(&v582) & 15] as u64);
															v587 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v582, v112, 15u32, v586);
															if ((!v587)) {
																v591 = orr_r(v581, v582);
																v270 = v591;
																break 'b36;
															} else {
																if v583 {
																	v594 = (((v181 as u64)) as *const u32).read_unaligned();
																	v595 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v582, v87, v594);
																	(v598, v599) = (v582, 0u32);
																	'l216: loop {
																		'b226: {
																			v600 = any(&v598);
																			if v600 {
																				v609 = clt_r(splat(v599 as u32), v430);
																				v610 = and_r(v598, v609);
																				v611 = any(&v610);
																				if v611 {
																					(((v595.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v599)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																					v619 = bic_r(v610, v581);
																					v620 = any(&v619);
																					if v620 {
																						v623 = v599.wrapping_add(1u32);
																						(v598, v599) = (v619, v623);
																						continue 'l216;
																					} else {
																						break 'b226;
																					}
																				} else {
																					break 'b226;
																				}
																			} else {
																				break 'b226;
																			}
																		}
																		(((v595.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v582)] as u32));
																		{ let i = words1(v435); stj_u32(v582, v462, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v626, v627, v628, v629) = (v582, 0u32, splat(0u32 as u32), v437);
																		'l233: loop {
																			'b244: {
																				v630 = any(&v626);
																				if v630 {
																					v634 = splat(if ((v627 < v442)) { u32::MAX } else { 0 });
																					v635 = and_r(v626, v634);
																					v636 = any(&v635);
																					if v636 {
																						v639 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v635, v156, v627);
																						v641 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v646 = (((v156.wrapping_add(((v641.wrapping_add(4u32.wrapping_mul(v639)) as u64))) as u64)) as *const u32).read_unaligned();
																						v650 = (((v156.wrapping_add(((v646.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						(v653, v654, v655, v656) = (v635, 1u32, v628, v629);
																						'l245: loop {
																							'b252: {
																								v657 = any(&v653);
																								if v657 {
																									v665 = splat(if ((v654 < v650)) { u32::MAX } else { 0 });
																									v666 = and_r(v653, v665);
																									v667 = any(&v666);
																									if v667 {
																										'b257: {
																											v670 = i27ac92e985202ef3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v156, v165, v174, v627, v654);
																											if ((v670 == 0u32)) {
																												(v680, v681) = (v655, v656);
																												break 'b257;
																											} else {
																												v675 = i6de0f1a2bf71f1d9(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v156, v165, v174, v627, v654, v670);
																												if ((!v675)) {
																													(v680, v681) = (v655, v656);
																													break 'b257;
																												} else {
																													if v667 {
																														'b266: {
																															v685 = v670.wrapping_sub(1u32);
																															v686 = (v685 & 255u32);
																															v688 = add_r(v436, mul_r(splat(20u32 as u32), v655));
																															v693 = (((v101.wrapping_add((((5u32.wrapping_add(v686) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v694 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v87, v693);
																															v696 = (((v694.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															if ((v696 == 810440018u32)) {
																																v701 = (((v694.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																v704 = v701;
																																break 'b266;
																															} else {
																																v704 = 0u32;
																																break 'b266;
																															}
																														}
																														(v706, v707) = (v666, splat(16u32 as u32));
																														'l267: loop {
																															'b272: {
																																v708 = any(&v706);
																																if v708 {
																																	v737 = clt_r(v707, splat(2u32.wrapping_mul(v704) as u32));
																																	v738 = and_r(v706, v737);
																																	v739 = any(&v738);
																																	if v739 {
																																		v743 = bsl_r(v738, mul_r(v707, splat(2u32 as u32)), v707);
																																		v744 = bic_r(v738, v581);
																																		(v706, v707) = (v744, v743);
																																		continue 'l267;
																																	} else {
																																		break 'b272;
																																	}
																																} else {
																																	break 'b272;
																																}
																															}
																															v710 = bic_r(v666, v581);
																															v711 = add_r(v688, splat(0u32 as u32));
																															{ let i = words1(v711); stj_u32(v710, splat(v686 as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v715 = add_r(v688, splat(4u32 as u32));
																															v717 = add64(splat64(v595 as u64), cat_w(v715, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v715); stj_u32(v710, splat(v685.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v720 = add_r(v688, splat(8u32 as u32));
																															{ let i = words1(v720); stj_u32(v710, v707, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v724 = add_r(v688, splat(12u32 as u32));
																															{ let i = words1(v724); stj_u32(v710, v656, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v728 = add_r(v688, splat(16u32 as u32));
																															v730 = add64(splat64(v595 as u64), cat_w(v728, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v728); stj_u32(v710, add_r(v656, mul_r(splat(4u32 as u32), v707)), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v747, v748) = (v710, 0u32);
																															'l273: loop {
																																'b278: {
																																	v749 = any(&v747);
																																	if v749 {
																																		v759 = clt_r(splat(v748 as u32), v707);
																																		v760 = and_r(v747, v759);
																																		v761 = any(&v760);
																																		if v761 {
																																			v764 = 4u32.wrapping_mul(v748);
																																			v765 = add_r(v656, splat(v764 as u32));
																																			{ let i = words1(v765); stj_u32(v760, splat(0u32 as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v769 = bic_r(v760, v581);
																																			v770 = any(&v769);
																																			if v770 {
																																				v773 = v748.wrapping_add(1u32);
																																				(v747, v748) = (v769, v773);
																																				continue 'l273;
																																			} else {
																																				break 'b278;
																																			}
																																		} else {
																																			break 'b278;
																																		}
																																	} else {
																																		break 'b278;
																																	}
																																}
																																v754 = bsl_r(v710, add_r(v656, mul_r(splat(4u32 as u32), add_r(v707, splat(v704 as u32)))), v656);
																																v756 = bsl_r(v710, add_r(v655, splat(1u32 as u32)), v655);
																																(v680, v681) = (v756, v754);
																																break 'b257;
																															}
																														}
																													} else {
																														(v680, v681) = (v655, v656);
																														break 'b257;
																													}
																												}
																											}
																										}
																										v682 = bic_r(v666, v581);
																										v683 = any(&v682);
																										if v683 {
																											v776 = v654.wrapping_add(1u32);
																											(v653, v654, v655, v656) = (v682, v776, v680, v681);
																											continue 'l245;
																										} else {
																											(v659, v660) = (v680, v681);
																											break 'b252;
																										}
																									} else {
																										(v659, v660) = (v655, v656);
																										break 'b252;
																									}
																								} else {
																									(v659, v660) = (v655, v656);
																									break 'b252;
																								}
																							}
																							v661 = bic_r(v635, v581);
																							v662 = any(&v661);
																							if v662 {
																								v779 = v627.wrapping_add(1u32);
																								(v626, v627, v628, v629) = (v661, v779, v659, v660);
																								continue 'l233;
																							} else {
																								break 'b244;
																							}
																						}
																					} else {
																						break 'b244;
																					}
																				} else {
																					break 'b244;
																				}
																			}
																			if v583 {
																				(((v252.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v582)] as u32));
																				v270 = v581;
																				break 'b36;
																			} else {
																				v270 = v581;
																				break 'b36;
																			}
																		}
																	}
																} else {
																	v270 = v581;
																	break 'b36;
																}
															}
														} else {
															v270 = v581;
															break 'b36;
														}
													} else {
														v270 = v247;
														break 'b36;
													}
												}
											}
										} else {
											v270 = v247;
											break 'b36;
										}
									}
								} else {
									v270 = v247;
									break 'b36;
								}
							} else {
								v270 = v247;
								break 'b36;
							}
						}
						v271 = bic_r(v248, v270);
						v272 = any(&v271);
						if v272 {
							'b52: {
								if v272 {
									(v788, v789) = (0u32, splat64(0u64 as u64));
									'l51: loop {
										(v795, v796, v797) = (v271, 0u32, splat(0u32 as u32));
										'l57: loop {
											'b76: {
												v798 = any(&v795);
												if v798 {
													v809 = splat(if ((v796 < v176)) { u32::MAX } else { 0 });
													v810 = and_r(v795, v809);
													v811 = any(&v810);
													if v811 {
														'b92: {
															v814 = ie402f1944b29ea21(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v810, v87, v156, v159, v162, v165, v177, v168, v171, v796, v172, v174);
															v815 = (v814 != 4294967295u32);
															if v815 {
																v818 = ica6518930628cafe(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v810, v156, v165, v168, v796, v172);
																v825 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v818).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v828 = bsl_r(v810, splat(if ((v825.checked_rem(8u32).unwrap_or(0) == v788)) { u32::MAX } else { 0 }), splat(if v815 { u32::MAX } else { 0 }));
																v831 = v828;
																break 'b92;
															} else {
																v831 = splat(if v815 { u32::MAX } else { 0 });
																break 'b92;
															}
														}
														'b115: {
															v832 = v831;
															v833 = and_r(v810, v832);
															v834 = any(&v833);
															if v834 {
																v836 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v833, v171, v814);
																v838 = bsl_r(v833, add_r(v797, splat(v836 as u32)), v797);
																v841 = v838;
																break 'b115;
															} else {
																v841 = v797;
																break 'b115;
															}
														}
														v842 = bic_r(v810, v270);
														v843 = any(&v842);
														if v843 {
															v845 = v796.wrapping_add(1u32);
															(v795, v796, v797) = (v842, v845, v841);
															continue 'l57;
														} else {
															v800 = v841;
															break 'b76;
														}
													} else {
														v800 = v797;
														break 'b76;
													}
												} else {
													v800 = v797;
													break 'b76;
												}
											}
											'b95: {
												v802 = ceq_r(v800, splat(0u32 as u32));
												v803 = and_r(v271, v802);
												v804 = bic_r(v271, v803);
												v805 = bic_r(v804, v270);
												v806 = any(&v805);
												if v806 {
													'b106: {
														v852 = (((v101.wrapping_add((((5u32.wrapping_add(v788) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v853 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v805, v87, v852);
														v854 = (words1(v800)[first(&v805) & 15] as u32);
														v855 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v805, v853, v854);
														if ((v855 == 4294967295u32)) {
															(v863, v864, v865, v866) = (v805, 0u32, splat(268435455u32 as u32), v789);
															break 'b106;
														} else {
															(v863, v864, v865, v866) = (v805, 0u32, splat(v855 as u32), v789);
															break 'b106;
														}
													}
													'l106: loop {
														v867 = any(&v863);
														if v867 {
															v870 = splat(if ((v864 < v176)) { u32::MAX } else { 0 });
															v871 = and_r(v863, v870);
															v872 = any(&v871);
															if v872 {
																'b154: {
																	v875 = ie402f1944b29ea21(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v871, v87, v156, v159, v162, v165, v177, v168, v171, v864, v172, v174);
																	v876 = (v875 == 4294967295u32);
																	if v876 {
																		v892 = splat(if v876 { u32::MAX } else { 0 });
																		break 'b154;
																	} else {
																		v880 = ica6518930628cafe(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v871, v156, v165, v168, v864, v172);
																		v887 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v880).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		v890 = bsl_r(v871, splat(if ((v887.checked_rem(8u32).unwrap_or(0) != v788)) { u32::MAX } else { 0 }), splat(if v876 { u32::MAX } else { 0 }));
																		v892 = v890;
																		break 'b154;
																	}
																}
																'b172: {
																	v893 = v892;
																	v894 = bic_r(v871, v893);
																	v895 = any(&v894);
																	if v895 {
																		v897 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v894, v171, v875);
																		v899 = bsl_r(v894, splat(if ((v897 == 0u32)) { u32::MAX } else { 0 }), v892);
																		v902 = v899;
																		break 'b172;
																	} else {
																		v902 = v892;
																		break 'b172;
																	}
																}
																'b197: {
																	v903 = v902;
																	v904 = and_r(v871, v903);
																	v905 = bic_r(v871, v904);
																	v906 = bic_r(v905, v270);
																	v907 = any(&v906);
																	if v907 {
																		(((v171.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v875).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v865)[last(&v906)] as u32));
																		v917 = cne_r(v865, splat(268435455u32 as u32));
																		v918 = and_r(v906, v917);
																		v919 = any(&v918);
																		if v919 {
																			v927 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v918, v171, v875);
																			v929 = bsl_r(v918, add_r(v865, splat(v927 as u32)), v865);
																			v930 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v918, v171, v875);
																			v933 = bsl_w(v918, add64(v866, splat64(((v930 as u64)) as u64)), v866);
																			(v922, v923) = (v929, v933);
																			break 'b197;
																		} else {
																			(v922, v923) = (v865, v866);
																			break 'b197;
																		}
																	} else {
																		(v922, v923) = (v865, v866);
																		break 'b197;
																	}
																}
																v924 = bic_r(v871, v270);
																v925 = any(&v924);
																if v925 {
																	v936 = v864.wrapping_add(1u32);
																	(v863, v864, v865, v866) = (v924, v936, v922, v923);
																	continue 'l106;
																} else {
																	v859 = v923;
																	break 'b95;
																}
															} else {
																v859 = v866;
																break 'b95;
															}
														} else {
															v859 = v866;
															break 'b95;
														}
													}
												} else {
													v859 = v789;
													break 'b95;
												}
											}
											if v272 {
												v939 = v788.wrapping_add(1u32);
												if v272 {
													if ((v939 < 8u32)) {
														(v788, v789) = (v939, v859);
														continue 'l51;
													} else {
														v791 = v859;
														break 'b52;
													}
												} else {
													v791 = v859;
													break 'b52;
												}
											} else {
												v791 = v859;
												break 'b52;
											}
										}
									}
								} else {
									v791 = splat64(0u64 as u64);
									break 'b52;
								}
							}
							if v272 {
								(v949, v950, v951) = (v271, 0u32, splat(v203 as u32));
								'l67: loop {
									'b87: {
										v952 = any(&v949);
										if v952 {
											v957 = splat(if ((v950 < v176)) { u32::MAX } else { 0 });
											v958 = and_r(v949, v957);
											v959 = any(&v958);
											if v959 {
												'b109: {
													v962 = iadcad4a70c075e40(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v958, v156, v165, v168, v950, v172, v174);
													v963 = (v962 == 4294967295u32);
													if v963 {
														v971 = splat(if v963 { u32::MAX } else { 0 });
														break 'b109;
													} else {
														v967 = i08b67f70a9ab31b0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v958, v156, v165, v168, v950, v172);
														v969 = bsl_r(v958, splat(if ((!v967)) { u32::MAX } else { 0 }), splat(if v963 { u32::MAX } else { 0 }));
														v971 = v969;
														break 'b109;
													}
												}
												'b135: {
													v972 = v971;
													v973 = and_r(v958, v972);
													v974 = bic_r(v958, v973);
													v975 = bic_r(v974, v270);
													v976 = any(&v975);
													if v976 {
														v979 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v985 = v168.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v979.wrapping_mul(v950).wrapping_add(3u32))) as u64)));
														(((v985 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v951))[last(&v975)] as u32));
														v989 = bsl_r(v975, add_r(v951, splat(1u32 as u32)), v951);
														v992 = v989;
														break 'b135;
													} else {
														v992 = v951;
														break 'b135;
													}
												}
												v993 = bic_r(v958, v270);
												v994 = any(&v993);
												if v994 {
													v996 = v950.wrapping_add(1u32);
													(v949, v950, v951) = (v993, v996, v992);
													continue 'l67;
												} else {
													v954 = v992;
													break 'b87;
												}
											} else {
												v954 = v951;
												break 'b87;
											}
										} else {
											v954 = v951;
											break 'b87;
										}
									}
									if v272 {
										'b123: {
											(((v252.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v954)[last(&v271)] as u32));
											if v272 {
												(v1003, v1004) = (0u32, v791);
												'l122: loop {
													(v1010, v1011, v1012) = (v271, 0u32, splat(0u32 as u32));
													'l136: loop {
														'b157: {
															v1013 = any(&v1010);
															if v1013 {
																v1024 = splat(if ((v1011 < v176)) { u32::MAX } else { 0 });
																v1025 = and_r(v1010, v1024);
																v1026 = any(&v1025);
																if v1026 {
																	'b173: {
																		v1029 = iadcad4a70c075e40(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1025, v156, v165, v168, v1011, v172, v174);
																		v1030 = (v1029 == v1003);
																		if v1030 {
																			v1033 = i08b67f70a9ab31b0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1025, v156, v165, v168, v1011, v172);
																			v1035 = bsl_r(v1025, splat(if ((!v1033)) { u32::MAX } else { 0 }), splat(if v1030 { u32::MAX } else { 0 }));
																			v1038 = v1035;
																			break 'b173;
																		} else {
																			v1038 = splat(if v1030 { u32::MAX } else { 0 });
																			break 'b173;
																		}
																	}
																	v1039 = v1038;
																	v1040 = and_r(v1025, v1039);
																	v1042 = bsl_r(v1040, add_r(v1012, splat(1u32 as u32)), v1012);
																	v1043 = bic_r(v1025, v270);
																	v1044 = any(&v1043);
																	if v1044 {
																		v1046 = v1011.wrapping_add(1u32);
																		(v1010, v1011, v1012) = (v1043, v1046, v1042);
																		continue 'l136;
																	} else {
																		v1015 = v1042;
																		break 'b157;
																	}
																} else {
																	v1015 = v1012;
																	break 'b157;
																}
															} else {
																v1015 = v1012;
																break 'b157;
															}
														}
														'b176: {
															v1017 = ceq_r(v1015, splat(0u32 as u32));
															v1018 = and_r(v271, v1017);
															v1019 = bic_r(v271, v1018);
															v1020 = bic_r(v1019, v270);
															v1021 = any(&v1020);
															if v1021 {
																'b187: {
																	v1053 = (((v101.wrapping_add((((5u32.wrapping_add(v1003) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	v1054 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1020, v87, v1053);
																	v1055 = (words1(v1015)[first(&v1020) & 15] as u32);
																	v1056 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1020, v1054, v1055);
																	if ((v1056 == 4294967295u32)) {
																		(v1064, v1065, v1066, v1067) = (v1020, 0u32, splat(268435455u32 as u32), v1004);
																		break 'b187;
																	} else {
																		(v1064, v1065, v1066, v1067) = (v1020, 0u32, splat(v1056 as u32), v1004);
																		break 'b187;
																	}
																}
																'l187: loop {
																	v1068 = any(&v1064);
																	if v1068 {
																		v1071 = splat(if ((v1065 < v176)) { u32::MAX } else { 0 });
																		v1072 = and_r(v1064, v1071);
																		v1073 = any(&v1072);
																		if v1073 {
																			'b222: {
																				v1076 = iadcad4a70c075e40(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1072, v156, v165, v168, v1065, v172, v174);
																				v1077 = (v1076 != v1003);
																				if v1077 {
																					v1084 = splat(if v1077 { u32::MAX } else { 0 });
																					break 'b222;
																				} else {
																					v1081 = i08b67f70a9ab31b0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1072, v156, v165, v168, v1065, v172);
																					v1082 = bsl_r(v1072, splat(if v1081 { u32::MAX } else { 0 }), splat(if v1077 { u32::MAX } else { 0 }));
																					v1084 = v1082;
																					break 'b222;
																				}
																			}
																			'b234: {
																				v1085 = v1084;
																				v1086 = and_r(v1072, v1085);
																				v1087 = bic_r(v1072, v1086);
																				v1088 = bic_r(v1087, v270);
																				v1089 = any(&v1088);
																				if v1089 {
																					v1092 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1098 = v168.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1092.wrapping_mul(v1065).wrapping_add(3u32))) as u64)));
																					(((v1098 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1066))[last(&v1088)] as u32));
																					v1102 = cne_r(v1066, splat(268435455u32 as u32));
																					v1103 = and_r(v1088, v1102);
																					v1105 = bsl_r(v1103, add_r(v1066, splat(1u32 as u32)), v1066);
																					v1107 = bsl_w(v1103, add64(v1067, splat64(1u64 as u64)), v1067);
																					(v1110, v1111) = (v1105, v1107);
																					break 'b234;
																				} else {
																					(v1110, v1111) = (v1066, v1067);
																					break 'b234;
																				}
																			}
																			v1112 = bic_r(v1072, v270);
																			v1113 = any(&v1112);
																			if v1113 {
																				v1115 = v1065.wrapping_add(1u32);
																				(v1064, v1065, v1066, v1067) = (v1112, v1115, v1110, v1111);
																				continue 'l187;
																			} else {
																				v1060 = v1111;
																				break 'b176;
																			}
																		} else {
																			v1060 = v1067;
																			break 'b176;
																		}
																	} else {
																		v1060 = v1067;
																		break 'b176;
																	}
																}
															} else {
																v1060 = v1004;
																break 'b176;
															}
														}
														if v272 {
															v1118 = v1003.wrapping_add(1u32);
															if v272 {
																if ((v1118 < 8u32)) {
																	(v1003, v1004) = (v1118, v1060);
																	continue 'l122;
																} else {
																	v1006 = v1060;
																	break 'b123;
																}
															} else {
																v1006 = v1060;
																break 'b123;
															}
														} else {
															v1006 = v1060;
															break 'b123;
														}
													}
												}
											} else {
												v1006 = v791;
												break 'b123;
											}
										}
										if v272 {
											v1126 = v252.wrapping_add(344u64);
											v1127 = (((v1126 as u64)) as *const u64).read_unaligned();
											(((v1126 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1127 as u64), v1006))[last(&v271)] as u64));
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

/// `clif_rel_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d129028b4e3d9df(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<2>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	'b3: {
		v3 = k;
		v18 = lo::<1, 2>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 1])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `probe_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d332307b1aa064c(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v11: R<1>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v38: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v151: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v203: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v205: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v206: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v311: bool;
	let mut v250: R<1>;
	let mut v258: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: R<2>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v349: R<1>;
	let mut v362: bool;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<2>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: u32;
	let mut v424: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v385: bool;
	let mut v425: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v427: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v437: R<2>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v451: u32;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v455: R<1>;
	let mut v518: R<2>;
	let mut v522: R<2>;
	let mut v524: R<2>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v531: R<1>;
	let mut v470: R<2>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v477: R<2>;
	let mut v479: u64;
	let mut v484: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: u64;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v566: R<1>;
	let mut v567: u32;
	let mut v568: R<1>;
	let mut v487: u32;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v497: R<1>;
	let mut v552: R<2>;
	let mut v556: R<2>;
	let mut v569: bool;
	let mut v560: R<2>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v579: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: bool;
	let mut v571: R<1>;
	let mut v499: u32;
	let mut v587: R<2>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v600: R<1>;
	let mut v601: u32;
	let mut v602: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v603: bool;
	let mut v612: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v605: R<1>;
	let mut v620: R<2>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v627: R<2>;
	let mut v629: u64;
	let mut v634: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v637: u32;
	let mut v644: R<1>;
	let mut v645: u32;
	let mut v646: R<2>;
	let mut v642: R<1>;
	let mut v647: bool;
	let mut v654: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v649: R<2>;
	let mut v670: u32;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v650: R<2>;
	let mut v652: R<1>;
	let mut v667: u32;
	'b4: {
		v11 = k;
		v32 = 0u32;
		v33 = 0u64;
		v38 = false;
		v43 = 0u64;
		v44 = (l64(a0)[first(&v11) & 15] as u64);
		v46 = eq64(a0, splat64(v44 as u64));
		v47 = bic_r(v11, v46);
		v48 = any(&v47);
		if v48 {
			v51 = lda_u32(add64(a0, splat64(308u64 as u64)), v11);
			(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v11, v51, splat64(v43 as u64), splat64(v43 as u64), splat64(v43 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v38 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v69 = any(&v57);
				if v69 {
					v72 = cne_r(v58, splat(4294967295u32 as u32));
					v73 = and_r(v57, v72);
					v74 = any(&v73);
					if v74 {
						'b11: {
							v77 = fla((cx.fp as u64).wrapping_add(768), 80);
							v78 = fla((cx.fp as u64).wrapping_add(3328), 80);
							v79 = (l64(a0)[first(&v73) & 15] as u64);
							v81 = eq64(a0, splat64(v79 as u64));
							v82 = bic_r(v73, v81);
							v83 = any(&v82);
							if v83 {
								if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v73, a0, v58);
								v87 = fla((cx.fp as u64).wrapping_add(17920), 80);
								cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v73, 80);
								break 'b11;
							} else {
								i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v73, v79, v58);
								v91 = fla((cx.fp as u64).wrapping_add(17920), 80);
								cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v73, 80);
								break 'b11;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v73, 80);
						v96 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v98 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
						v100 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
						v102 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
						v104 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
						v106 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v108 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v110 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
						v112 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v113 = bsl_w(v73, v96, v59);
						v114 = bsl_w(v73, v98, v60);
						v115 = bsl_w(v73, v100, v61);
						v116 = bsl_r(v73, v102, v62);
						v117 = bsl_r(v73, v104, v63);
						v118 = bsl_r(v73, v106, v64);
						v119 = bsl_r(v73, v108, v65);
						v120 = bsl_r(v73, v110, v66);
						v121 = bsl_r(v73, v112, v67);
						v122 = sub_r(v118, v117);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(768), iota(0), 80), &v73, 80);
						v126 = ceq_r(v122, splat(0u32 as u32));
						v127 = and_r(v73, v126);
						v128 = bic_r(v73, v127);
						v129 = any(&v128);
						if v129 {
							'b18: {
								v131 = v121;
								v132 = and_r(v128, v131);
								v133 = any(&v132);
								if v133 {
									'b19: {
										v136 = add64(a0, splat64(304u64 as u64));
										v137 = lda_u32(v136, v132);
										v139 = cne_r(v137, splat(0u32 as u32));
										v140 = and_r(v132, v139);
										v141 = bic_r(v132, v139);
										v142 = any(&v140);
										if v142 {
											v151 = lda_u64(add64(a0, splat64(280u64 as u64)), v140);
											v159 = lda_u64(add64(v113, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v151, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v140);
											v162 = v159;
											break 'b19;
										} else {
											v162 = splat64(v33 as u64);
											break 'b19;
										}
									}
									v163 = bsl_w(v141, splat64(0u64 as u64), v162);
									v165 = eq64(v163, splat64(0u64 as u64));
									v166 = and_r(v132, v165);
									v168 = bsl_r(v166, add_r(v68, v122), v68);
									v169 = orr_r(v127, v166);
									v170 = bic_r(v132, v169);
									v171 = any(&v170);
									if v171 {
										v174 = lda_u32(add64(v113, splat64(632u64 as u64)), v170);
										v176 = v163;
										v183 = mul64(shr64(add64(add64(v176, mul64(splat64(4u64 as u64), add64(cat_w(v174, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
										v184 = i0a775f564e9080ec(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v170, a0, 0u32);
										v197 = lda_u32(add64(v113, add64(v163, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v184, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v174)), R([vdupq_n_u32(0); 1])))), v170);
										(v200, v201, v202) = (v170, v197, v168);
										'l26: loop {
											'b34: {
												v203 = any(&v200);
												if v203 {
													v209 = cne_r(v201, splat(0u32 as u32));
													v210 = and_r(v200, v209);
													v211 = any(&v210);
													if v211 {
														'b43: {
															v215 = sub_r(add_r(v117, v201), splat(1u32 as u32));
															v216 = lda_u32(v136, v210);
															v217 = i9fdbec1cc15c7387(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v210, a0, v77, v215, v216);
															v218 = ceq_r(v217, splat((0i64 as i32) as u32));
															v219 = v218;
															v220 = and_r(v210, v219);
															v221 = any(&v220);
															if v221 {
																'b45: {
																	v224 = fla((cx.fp as u64).wrapping_add(9472), 80);
																	cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(768), &v220, 80);
																	v226 = add64(a0, splat64(352u64 as u64));
																	v227 = lda_u32(v226, v220);
																	v228 = cne_r(v227, splat(4294967295u32 as u32));
																	v229 = v228;
																	v230 = and_r(v220, v229);
																	v231 = any(&v230);
																	if v231 {
																		v240 = lda_u32(v226, v230);
																		v241 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v230, v224, v215, v240);
																		v243 = lda_u64(add64(a0, splat64(360u64 as u64)), v230);
																		v245 = bsl_r(v230, ge64s(v241, v243), v228);
																		v248 = v245;
																		break 'b45;
																	} else {
																		v248 = v228;
																		break 'b45;
																	}
																}
																v250 = bsl_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 1])), v218);
																v234 = v250;
																break 'b43;
															} else {
																v234 = v218;
																break 'b43;
															}
														}
														v235 = v234;
														v236 = and_r(v210, v235);
														v238 = bsl_r(v236, add_r(v202, splat(1u32 as u32)), v202);
														if v211 {
															v258 = lda_u32(add64(v113, add64(v183, cat_w(mul_r(splat(4u32 as u32), sub_r(v201, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v210);
															(v200, v201, v202) = (v210, v258, v238);
															continue 'l26;
														} else {
															v205 = v238;
															break 'b34;
														}
													} else {
														v205 = v202;
														break 'b34;
													}
												} else {
													v205 = v202;
													break 'b34;
												}
											}
											v206 = orr_r(v169, v170);
											(v145, v146) = (v206, v205);
											break 'b18;
										}
									} else {
										(v145, v146) = (v169, v168);
										break 'b18;
									}
								} else {
									(v145, v146) = (v127, v68);
									break 'b18;
								}
							}
							v147 = bic_r(v128, v145);
							v148 = any(&v147);
							if v148 {
								'b27: {
									v261 = add64(a0, splat64(304u64 as u64));
									v262 = lda_u32(v261, v147);
									v263 = cne_r(v262, splat(0u32 as u32));
									v264 = v263;
									v265 = and_r(v147, v264);
									v266 = any(&v265);
									if v266 {
										v269 = ie89d7d597de53ac4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v265, a0, v58);
										v271 = bsl_r(v265, ceq_r(v269, R([vdupq_n_u32(0); 1])), v263);
										v274 = v271;
										break 'b27;
									} else {
										v274 = v263;
										break 'b27;
									}
								}
								v275 = v274;
								v276 = and_r(v147, v275);
								v277 = orr_r(v145, v276);
								v278 = bic_r(v147, v277);
								v279 = any(&v278);
								if v279 {
									v281 = id4e6561ea306c1cb(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v278, a0, v77);
									v282 = v281;
									v283 = and_r(v278, v282);
									v284 = add64(a0, splat64(332u64 as u64));
									v285 = lda_u32(v284, v283);
									v286 = add64(a0, splat64(328u64 as u64));
									v287 = lda_u32(v286, v283);
									v290 = bsl_r(v283, add_r(v146, sub_r(v285, v287)), v146);
									v291 = orr_r(v277, v283);
									v292 = bic_r(v278, v291);
									v293 = any(&v292);
									if v293 {
										v296 = lda_u32(v261, v292);
										v298 = ceq_r(v296, splat(0u32 as u32));
										v299 = and_r(v292, v298);
										v301 = bsl_r(v299, add_r(v290, v122), v290);
										v302 = orr_r(v291, v299);
										v303 = bic_r(v292, v302);
										v304 = any(&v303);
										if v304 {
											(v309, v310) = (v303, splat(0u32 as u32));
											'l44: loop {
												'b52: {
													v311 = any(&v309);
													if v311 {
														'b53: {
															v319 = lda_u32(v261, v309);
															v320 = clt_r(v310, v319);
															v322 = and_r(v320, clt_r(v310, v120));
															v323 = v322;
															v324 = and_r(v309, v323);
															v325 = any(&v324);
															if v325 {
																v330 = lda_u8(add64(v114, cat_w(v310, R([vdupq_n_u32(0); 1]))), v324);
																v331 = v330;
																v333 = lda_u64(add64(a0, splat64(280u64 as u64)), v324);
																v340 = bsl_r(v324, ceq_r(v331, and_r((lo::<1, 2>(shrv64(v333, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v310), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v322);
																v343 = v340;
																break 'b53;
															} else {
																v343 = v322;
																break 'b53;
															}
														}
														v344 = v343;
														v345 = and_r(v309, v344);
														v346 = any(&v345);
														if v346 {
															v349 = bsl_r(v345, add_r(v310, splat(1u32 as u32)), v310);
															(v309, v310) = (v345, v349);
															continue 'l44;
														} else {
															break 'b52;
														}
													} else {
														break 'b52;
													}
												}
												'b59: {
													v313 = lda_u32(v261, v303);
													v315 = ceq_r(v310, v313);
													v316 = and_r(v303, v315);
													v317 = any(&v316);
													if v317 {
														(v359, v360, v361) = (v316, v117, v118);
														'l58: loop {
															'b66: {
																v362 = any(&v359);
																if v362 {
																	v365 = clt_r(v360, v361);
																	v366 = and_r(v359, v365);
																	v367 = any(&v366);
																	if v367 {
																		v371 = R(core::array::from_fn(|r| vshlq_u32(add_r(v360, v361).0[r], vdupq_n_s32(-1))));
																		v372 = i9fdbec1cc15c7387(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v366, a0, v77, v371, v310);
																		v374 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v372.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v375 = and_r(v366, v374);
																		v376 = bic_r(v366, v374);
																		v378 = bsl_r(v375, add_r(v371, splat(1u32 as u32)), v360);
																		v379 = bsl_r(v376, v371, v361);
																		(v359, v360, v361) = (v366, v378, v379);
																		continue 'l58;
																	} else {
																		(v382, v383, v384) = (v316, v360, v118);
																		break 'b66;
																	}
																} else {
																	(v382, v383, v384) = (v316, v360, v118);
																	break 'b66;
																}
															}
															'l66: loop {
																'b74: {
																	v385 = any(&v382);
																	if v385 {
																		v393 = clt_r(v383, v384);
																		v394 = and_r(v382, v393);
																		v395 = any(&v394);
																		if v395 {
																			v399 = R(core::array::from_fn(|r| vshlq_u32(add_r(v383, v384).0[r], vdupq_n_s32(-1))));
																			v400 = i9fdbec1cc15c7387(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v394, a0, v77, v399, v310);
																			v402 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v400.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																			v403 = and_r(v394, v402);
																			v404 = bic_r(v394, v402);
																			v406 = bsl_r(v403, add_r(v399, splat(1u32 as u32)), v383);
																			v407 = bsl_r(v404, v399, v384);
																			(v382, v383, v384) = (v394, v406, v407);
																			continue 'l66;
																		} else {
																			break 'b74;
																		}
																	} else {
																		break 'b74;
																	}
																}
																v389 = bsl_r(v316, add_r(v301, sub_r(v383, v360)), v301);
																v390 = orr_r(v302, v316);
																(v354, v355) = (v390, v389);
																break 'b59;
															}
														}
													} else {
														(v354, v355) = (v302, v301);
														break 'b59;
													}
												}
												v356 = bic_r(v303, v354);
												v357 = any(&v356);
												if v357 {
													v410 = fla((cx.fp as u64).wrapping_add(9216), 80);
													cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v356, 80);
													v412 = fla((cx.fp as u64).wrapping_add(9280), 80);
													v413 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
													v414 = v413;
													v415 = bic_r(v356, v414);
													v416 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
													v418 = lda_u32(add64(v416, splat64(36u64 as u64)), v415);
													v419 = bsl_r(v415, v418, splat(0u32 as u32));
													(v422, v423, v424) = (v356, 0u32, splat(4294967295u32 as u32));
													'l67: loop {
														'b77: {
															v425 = any(&v422);
															if v425 {
																v429 = clt_r(splat(v423 as u32), v419);
																v432 = and_r(v429, ceq_r(v424, splat(4294967295u32 as u32)));
																v433 = and_r(v422, v432);
																v434 = any(&v433);
																if v434 {
																	v437 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v433, v77, v423);
																	v439 = lda_u32(add64(v437, splat64(4u64 as u64)), v433);
																	v440 = ceq_r(v439, splat(2u32 as u32));
																	v441 = v440;
																	v442 = and_r(v433, v441);
																	v444 = lda_u32(add64(v437, splat64(0u64 as u64)), v442);
																	v445 = lda_u32(v261, v442);
																	v447 = and_r(v440, cge_r(v444, v445));
																	(v450, v451, v452) = (v433, 0u32, v447);
																	'l78: loop {
																		'b87: {
																			v453 = any(&v450);
																			if v453 {
																				v462 = lda_u32(v261, v450);
																				v465 = and_r(clt_r(splat(v451 as u32), v462), v452);
																				v466 = and_r(v450, v465);
																				v467 = any(&v466);
																				if v467 {
																					v470 = add64(v437, splat64(8u64 as u64));
																					v474 = lda_u16(add64(v470, splat64(((2u32.wrapping_mul(v451) as u64)) as u64)), v466);
																					v475 = v474;
																					v477 = lda_u64(add64(a0, splat64(280u64 as u64)), v466);
																					v479 = (4u32.wrapping_mul(v451) as u64);
																					v484 = bsl_r(v466, ceq_r(v475, and_r((lo::<1, 2>(shr64(v477, (v479 as u32) % 64))), splat(15u32 as u32))), v452);
																					if v467 {
																						v487 = v451.wrapping_add(1u32);
																						(v450, v451, v452) = (v466, v487, v484);
																						continue 'l78;
																					} else {
																						v455 = v484;
																						break 'b87;
																					}
																				} else {
																					v455 = v452;
																					break 'b87;
																				}
																			} else {
																				v455 = v452;
																				break 'b87;
																			}
																		}
																		'b98: {
																			v457 = ceq_r(v455, R([vdupq_n_u32(0); 1]));
																			v458 = and_r(v433, v457);
																			v459 = bic_r(v433, v458);
																			v460 = any(&v459);
																			if v460 {
																				i06d7a8ff9b15b1b2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v459, a0, v437);
																				v491 = lda_u32(v284, v459);
																				v492 = lda_u32(v286, v459);
																				v494 = bsl_r(v459, sub_r(v491, v492), v424);
																				v497 = v494;
																				break 'b98;
																			} else {
																				v497 = v424;
																				break 'b98;
																			}
																		}
																		if v434 {
																			v499 = v423.wrapping_add(1u32);
																			(v422, v423, v424) = (v433, v499, v497);
																			continue 'l67;
																		} else {
																			v427 = v497;
																			break 'b77;
																		}
																	}
																} else {
																	v427 = v424;
																	break 'b77;
																}
															} else {
																v427 = v424;
																break 'b77;
															}
														}
														if v357 {
															'b90: {
																v502 = ceq_r(v427, splat(4294967295u32 as u32));
																v503 = v502;
																v504 = and_r(v356, v503);
																v505 = lda_u32(v261, v504);
																v507 = and_r(v502, ceq_r(v505, splat(1u32 as u32)));
																v509 = and_r(v507, ne64(v115, splat64(0u64 as u64)));
																v512 = and_r(v509, cne_r(v116, splat(2u32 as u32)));
																v513 = and_r(v356, v512);
																v514 = any(&v513);
																if v514 {
																	v518 = lda_u64(add64(a0, splat64(280u64 as u64)), v513);
																	v522 = ia0a74b207867a644(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v513, v115, and_r((lo::<1, 2>(shr64(v518, (0u64 as u32) % 64))), splat(15u32 as u32)));
																	v524 = v522;
																	v526 = ne64(v524, splat64(0u64 as u64));
																	v527 = and_r(v513, v526);
																	v528 = any(&v527);
																	if v528 {
																		'b99: {
																			v541 = fla((cx.fp as u64).wrapping_add(7168), 8);
																			v542 = i0a775f564e9080ec(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v527, a0, 0u32);
																			v543 = fla((cx.fp as u64).wrapping_add(7424), 8);
																			v544 = (l64(v524)[first(&v527) & 15] as u64);
																			v546 = eq64(v524, splat64(v544 as u64));
																			v547 = bic_r(v527, v546);
																			v548 = any(&v547);
																			if v548 {
																				ie564ac4fb69f97a8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v527, v524, v542);
																				v552 = fla((cx.fp as u64).wrapping_add(10752), 8);
																				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v527, 8);
																				break 'b99;
																			} else {
																				i71d29fda31e20fed(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v527, v544, v542);
																				v556 = fla((cx.fp as u64).wrapping_add(10752), 8);
																				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v527, 8);
																				break 'b99;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v527, 8);
																		v560 = fla((cx.fp as u64).wrapping_add(7172), 8);
																		v561 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																		v562 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																		v564 = bsl_r(v527, sub_r(v561, v562), v427);
																		v531 = v564;
																		break 'b90;
																	} else {
																		v531 = v427;
																		break 'b90;
																	}
																} else {
																	v531 = v427;
																	break 'b90;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v356, 80);
															v533 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
															v534 = v533;
															v535 = bic_r(v356, v534);
															v536 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
															v538 = lda_u32(add64(v536, splat64(36u64 as u64)), v535);
															v539 = bsl_r(v535, v538, splat(0u32 as u32));
															(v566, v567, v568) = (v356, 0u32, v531);
															'l97: loop {
																'b106: {
																	v569 = any(&v566);
																	if v569 {
																		v579 = clt_r(splat(v567 as u32), v539);
																		v582 = and_r(v579, ceq_r(v568, splat(4294967295u32 as u32)));
																		v583 = and_r(v566, v582);
																		v584 = any(&v583);
																		if v584 {
																			v587 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v583, v77, v567);
																			v589 = lda_u32(add64(v587, splat64(4u64 as u64)), v583);
																			v590 = ceq_r(v589, splat(0u32 as u32));
																			v591 = v590;
																			v592 = and_r(v583, v591);
																			v594 = lda_u32(add64(v587, splat64(0u64 as u64)), v592);
																			v595 = lda_u32(v261, v592);
																			v597 = and_r(v590, ceq_r(v594, v595));
																			(v600, v601, v602) = (v583, 0u32, v597);
																			'l107: loop {
																				'b112: {
																					v603 = any(&v600);
																					if v603 {
																						v612 = lda_u32(v261, v600);
																						v615 = and_r(clt_r(splat(v601 as u32), v612), v602);
																						v616 = and_r(v600, v615);
																						v617 = any(&v616);
																						if v617 {
																							v620 = add64(v587, splat64(8u64 as u64));
																							v624 = lda_u16(add64(v620, splat64(((2u32.wrapping_mul(v601) as u64)) as u64)), v616);
																							v625 = v624;
																							v627 = lda_u64(add64(a0, splat64(280u64 as u64)), v616);
																							v629 = (4u32.wrapping_mul(v601) as u64);
																							v634 = bsl_r(v616, ceq_r(v625, and_r((lo::<1, 2>(shr64(v627, (v629 as u32) % 64))), splat(15u32 as u32))), v602);
																							if v617 {
																								v637 = v601.wrapping_add(1u32);
																								(v600, v601, v602) = (v616, v637, v634);
																								continue 'l107;
																							} else {
																								v605 = v634;
																								break 'b112;
																							}
																						} else {
																							v605 = v602;
																							break 'b112;
																						}
																					} else {
																						v605 = v602;
																						break 'b112;
																					}
																				}
																				'b118: {
																					v607 = ceq_r(v605, R([vdupq_n_u32(0); 1]));
																					v608 = and_r(v583, v607);
																					v609 = bic_r(v583, v608);
																					v610 = any(&v609);
																					if v610 {
																						(v644, v645, v646) = (v609, 0u32, splat64(2611923443488327891u64 as u64));
																						'l117: loop {
																							'b125: {
																								v647 = any(&v644);
																								if v647 {
																									v654 = lda_u32(v261, v644);
																									v656 = clt_r(splat(v645 as u32), v654);
																									v657 = and_r(v644, v656);
																									v658 = any(&v657);
																									if v658 {
																										v661 = i0a775f564e9080ec(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v657, a0, v645);
																										v663 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v657, v113, 0u32, v646, v661);
																										v664 = bsl_w(v657, v663, v646);
																										if v658 {
																											v667 = v645.wrapping_add(1u32);
																											(v644, v645, v646) = (v657, v667, v664);
																											continue 'l117;
																										} else {
																											v649 = v664;
																											break 'b125;
																										}
																									} else {
																										v649 = v646;
																										break 'b125;
																									}
																								} else {
																									v649 = v646;
																									break 'b125;
																								}
																							}
																							v650 = i7d51b1de771b419d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v609, v113, 0u32, v567, v649);
																							v652 = bsl_r(v609, (lo::<1, 2>(v650)), v568);
																							v642 = v652;
																							break 'b118;
																						}
																					} else {
																						v642 = v568;
																						break 'b118;
																					}
																				}
																				if v584 {
																					v670 = v567.wrapping_add(1u32);
																					(v566, v567, v568) = (v583, v670, v642);
																					continue 'l97;
																				} else {
																					v571 = v642;
																					break 'b106;
																				}
																			}
																		} else {
																			v571 = v568;
																			break 'b106;
																		}
																	} else {
																		v571 = v568;
																		break 'b106;
																	}
																}
																v573 = ceq_r(v571, splat(4294967295u32 as u32));
																v574 = bic_r(v356, v573);
																v577 = bsl_r(v356, add_r(v355, bsl_r(v574, v571, v122)), v355);
																(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v577);
																continue 'l3;
															}
														} else {
															(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v355);
															continue 'l3;
														}
													}
												} else {
													(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v355);
													continue 'l3;
												}
											}
										} else {
											(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v301);
											continue 'l3;
										}
									} else {
										(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v290);
										continue 'l3;
									}
								} else {
									(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v146);
									continue 'l3;
								}
							} else {
								(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v146);
								continue 'l3;
							}
						} else {
							(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v68);
							continue 'l3;
						}
					} else {
						v55 = v68;
						break 'b4;
					}
				} else {
					v55 = v68;
					break 'b4;
				}
			}
		} else {
			v53 = if5b4343c8bcd9c94(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, v44);
			v55 = v53;
			break 'b4;
		}
	}
	return v55;
}

/// `consolidate_stats_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d3be6a44f20202c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v60: u32;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14336);
		iad23a0119a22a972(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, a1, a2, true);
		v12 = (cx.fp as u64).wrapping_add(55296);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 216);
		v16 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = (cx.fp as u64).wrapping_add(21248);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v19);
		v21 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v20, v16);
		v23 = (cx.fp as u64).wrapping_add(38400);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		v26 = (((v18 as u64)) as *const u32).read_unaligned();
		v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v17 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			v36 = (cx.fp as u64).wrapping_add(25600);
			ia3846e6f765de46f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v9, v27);
			v38 = (cx.fp as u64).wrapping_add(60416);
			core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 288);
			v40 = (cx.fp as u64).wrapping_add(35328);
			core::ptr::copy((v36 as u64) as *const u8, (v40 as u64) as *mut u8, 288);
			v42 = (cx.fp as u64).wrapping_add(35340);
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (cx.fp as u64).wrapping_add(35352);
			v45 = (((v44 as u64)) as *const u32).read_unaligned();
			v46 = v43.wrapping_mul(v45);
			v47 = (cx.fp as u64).wrapping_add(35344);
			v48 = (((v47 as u64)) as *const u32).read_unaligned();
			v49 = (cx.fp as u64).wrapping_add(35356);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v52 = v46.wrapping_add(v48.wrapping_mul(v50));
			v53 = (cx.fp as u64).wrapping_add(35348);
			v54 = (((v53 as u64)) as *const u32).read_unaligned();
			v55 = (cx.fp as u64).wrapping_add(35360);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			v58 = v52.wrapping_add(v54.wrapping_mul(v56));
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d7afbaf05f78c79(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = i6ec97c1c724de101(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d892dedeb3fd8b3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v53: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v72: u32;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a10), splat(0u32 as u32))));
		v28 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = i390a73179e845c56(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, v28, a11);
		v30 = iab79d63128ad4b9e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v31 = ceq_r(v30, a9);
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = add_r(v29, splat(8u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v36), 1);
			v40 = add_r(a8, splat(8u32 as u32));
			v43 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v40), 1);
			v45 = bsl_r(v33, ceq_r(v39, v43), v31);
			(v48, v49, v50) = (v1, 0u32, v45);
			break 'b3;
		} else {
			(v48, v49, v50) = (v1, 0u32, v31);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v51 = any(&v48);
			if v51 {
				v55 = add_r(a8, splat(8u32 as u32));
				v58 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v48, v55), 1);
				v61 = and_r(clt_r(splat(v49 as u32), v58), v50);
				v62 = and_r(v48, v61);
				v63 = any(&v62);
				if v63 {
					v66 = ie12166a566d55ce4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v62, a0, a1, a2, a3, a4, a5, a6, a7, a8, v49);
					v67 = ie12166a566d55ce4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v62, a0, a1, a2, a3, a4, a5, a6, a10, v29, v49);
					v69 = bsl_r(v62, eq64(v66, v67), v50);
					if v63 {
						v72 = v49.wrapping_add(1u32);
						(v48, v49, v50) = (v62, v72, v69);
						continue 'l3;
					} else {
						v53 = v69;
						break 'b8;
					}
				} else {
					v53 = v50;
					break 'b8;
				}
			} else {
				v53 = v50;
				break 'b8;
			}
		}
		return v53;
	}
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2da61068a61c9da8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 15] as u64);
				v66 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 15] as u64);
								v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2da948343f087363(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v17: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v36: R<1>;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v0 = k;
		v14 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 17u32)) {
			v17 = i018fe0c4a292ffd2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			v22 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v24 = clt_r(v17, splat(v22 as u32));
			v25 = bic_r(v0, v24);
			v26 = bsl_r(v25, splat(v22 as u32), v17);
			v36 = v26;
			break 'b3;
		} else {
			v28 = i15f836eccb39a3f1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			v33 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v28 < v33)) {
				v36 = splat(v28 as u32);
				break 'b3;
			} else {
				v36 = splat(v33 as u32);
				break 'b3;
			}
		}
	}
	return v36;
}

