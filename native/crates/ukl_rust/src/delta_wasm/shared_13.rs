//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2422dd683dd2429a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v25: R<2>;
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
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v143: R<2>;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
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
	let mut v194: R<2>;
	let mut v195: u32;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v199: R<2>;
	let mut v215: u32;
	let mut v216: bool;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v219: bool;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v238: u64;
	let mut v239: bool;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v231: u32;
	let mut v251: u32;
	let mut v252: u64;
	let mut v254: u32;
	let mut v255: bool;
	let mut v259: u32;
	let mut v260: bool;
	let mut v263: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v270: R<2>;
	let mut v274: R<2>;
	let mut v275: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v279: u32;
	let mut v281: u32;
	let mut v287: u32;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v303: R<2>;
	let mut v308: u32;
	let mut v309: u64;
	let mut v311: u32;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v336: R<2>;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v788: u32;
	let mut v789: R<4>;
	let mut v791: R<4>;
	let mut v321: u32;
	let mut v323: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v339: bool;
	let mut v795: R<2>;
	let mut v796: u32;
	let mut v797: R<2>;
	let mut v326: u32;
	let mut v347: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v341: R<2>;
	let mut v798: bool;
	let mut v949: R<2>;
	let mut v950: u32;
	let mut v951: R<2>;
	let mut v354: u32;
	let mut v360: u32;
	let mut v361: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: bool;
	let mut v800: R<2>;
	let mut v952: bool;
	let mut v366: R<2>;
	let mut v369: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v814: u32;
	let mut v815: bool;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: bool;
	let mut v954: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v431: bool;
	let mut v818: u32;
	let mut v825: u32;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v852: u32;
	let mut v853: u64;
	let mut v854: u32;
	let mut v855: u32;
	let mut v859: R<4>;
	let mut v962: u32;
	let mut v963: bool;
	let mut v375: u32;
	let mut v381: u32;
	let mut v383: R<2>;
	let mut v386: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: bool;
	let mut v863: R<2>;
	let mut v864: u32;
	let mut v865: R<2>;
	let mut v866: R<4>;
	let mut v971: R<2>;
	let mut v967: bool;
	let mut v969: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v439: u32;
	let mut v441: u32;
	let mut v442: u32;
	let mut v456: R<2>;
	let mut v457: u32;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v836: u32;
	let mut v838: R<2>;
	let mut v841: R<2>;
	let mut v867: bool;
	let mut v939: u32;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: R<2>;
	let mut v976: bool;
	let mut v1003: u32;
	let mut v1004: R<4>;
	let mut v1006: R<4>;
	let mut v396: u32;
	let mut v397: R<4>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v405: R<2>;
	let mut v460: bool;
	let mut v842: R<2>;
	let mut v843: bool;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v979: u32;
	let mut v985: u64;
	let mut v989: R<2>;
	let mut v992: R<2>;
	let mut v1010: R<2>;
	let mut v1011: u32;
	let mut v1012: R<2>;
	let mut v409: R<4>;
	let mut v410: u64;
	let mut v412: u64;
	let mut v415: R<2>;
	let mut v416: u32;
	let mut v417: R<2>;
	let mut v420: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v845: u32;
	let mut v875: u32;
	let mut v876: bool;
	let mut v993: R<2>;
	let mut v994: bool;
	let mut v1013: bool;
	let mut v1126: u64;
	let mut v1127: u64;
	let mut v422: R<2>;
	let mut v424: u32;
	let mut v472: u32;
	let mut v474: u32;
	let mut v479: u32;
	let mut v483: u32;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v464: bool;
	let mut v892: R<2>;
	let mut v880: u32;
	let mut v887: u32;
	let mut v890: R<2>;
	let mut v996: u32;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: bool;
	let mut v1015: R<2>;
	let mut v490: bool;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: bool;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: bool;
	let mut v1029: u32;
	let mut v1030: bool;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1021: bool;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v574: R<2>;
	let mut v575: u64;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v897: u32;
	let mut v899: R<2>;
	let mut v902: R<2>;
	let mut v1033: bool;
	let mut v1035: R<2>;
	let mut v1038: R<2>;
	let mut v1053: u32;
	let mut v1054: u64;
	let mut v1055: u32;
	let mut v1056: u32;
	let mut v1060: R<4>;
	let mut v503: u32;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: bool;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1044: bool;
	let mut v1064: R<2>;
	let mut v1065: u32;
	let mut v1066: R<2>;
	let mut v1067: R<4>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v508: bool;
	let mut v564: u32;
	let mut v586: u64;
	let mut v587: bool;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: bool;
	let mut v922: R<2>;
	let mut v923: R<4>;
	let mut v1046: u32;
	let mut v1068: bool;
	let mut v1118: u32;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v591: R<2>;
	let mut v927: u32;
	let mut v929: R<2>;
	let mut v930: u32;
	let mut v933: R<4>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1073: bool;
	let mut v561: u32;
	let mut v524: u32;
	let mut v525: u64;
	let mut v527: u32;
	let mut v594: u32;
	let mut v595: u64;
	let mut v598: R<2>;
	let mut v599: u32;
	let mut v936: u32;
	let mut v1076: u32;
	let mut v1077: bool;
	let mut v532: u32;
	let mut v535: u32;
	let mut v600: bool;
	let mut v1084: R<2>;
	let mut v1081: bool;
	let mut v1082: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v1085: R<2>;
	let mut v1086: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<2>;
	let mut v1089: bool;
	let mut v539: bool;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v626: R<2>;
	let mut v627: u32;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v1092: u32;
	let mut v1098: u64;
	let mut v1102: R<2>;
	let mut v1103: R<2>;
	let mut v1105: R<2>;
	let mut v1107: R<4>;
	let mut v1110: R<2>;
	let mut v1111: R<4>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v623: u32;
	let mut v630: bool;
	let mut v1112: R<2>;
	let mut v1113: bool;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v547: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: bool;
	let mut v1115: u32;
	let mut v639: u32;
	let mut v641: u32;
	let mut v646: u32;
	let mut v650: u32;
	let mut v653: R<2>;
	let mut v654: u32;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v670: u32;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v675: bool;
	let mut v779: u32;
	let mut v682: R<2>;
	let mut v683: bool;
	let mut v776: u32;
	let mut v685: u32;
	let mut v686: u32;
	let mut v688: R<2>;
	let mut v693: u32;
	let mut v694: u64;
	let mut v696: u32;
	let mut v701: u32;
	let mut v704: u32;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v715: R<2>;
	let mut v717: R<4>;
	let mut v720: R<2>;
	let mut v724: R<2>;
	let mut v728: R<2>;
	let mut v730: R<4>;
	let mut v747: R<2>;
	let mut v748: u32;
	let mut v749: bool;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: bool;
	let mut v764: u32;
	let mut v765: R<2>;
	let mut v769: R<2>;
	let mut v770: bool;
	let mut v754: R<2>;
	let mut v756: R<2>;
	let mut v773: u32;
	v25 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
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
				v156 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v182);
				v185 = (((v101.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v186 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v185);
				v187 = (cx.fp as u64).wrapping_add(24320);
				i25af0ca7ff695dab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32, v186);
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
									v215 = i759c6d8f90e77a44(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v211, v156, v165, v168, v195, v172, v174);
									v216 = (v215 != 4294967295u32);
									if v216 {
										v219 = i0384471d8f08616e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v211, v156, v165, v168, v195, v172);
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
						v201 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v200);
						v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v204 = cgt_r(v199, splat(0u32 as u32));
						v205 = v204;
						v206 = and_r(v150, v205);
						v207 = any(&v206);
						if v207 {
							v238 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v203 as u32), v199))), R([vdupq_n_u32(0); 2])))[first(&v206) & 7] as u64);
							v239 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v206, v112, 14u32, v238);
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
							v252 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v248, v87, v251);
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
													v309 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v293, v87, v308);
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
																cpy(at((cx.fp as u64).wrapping_add(32256), iota(0), 176), [(v87 as u64); 8], &v388, 176);
																v400 = splat(if ((v396 == 4294967295u32)) { u32::MAX } else { 0 });
																v401 = bic_r(v388, v400);
																v402 = any(&v401);
																if v402 {
																	v409 = fla((cx.fp as u64).wrapping_add(38144), 80);
																	v410 = (l64(v397)[first(&v401) & 7] as u64);
																	i1fd3e81df688698b(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v401, v410, v396);
																	v412 = (cx.fp as u64).wrapping_add(50176);
																	cpy(at((cx.fp as u64).wrapping_add(38144), iota(0), 80), [(v412 as u64); 8], &v401, 80);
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
																v472 = ib17655f8dc0064e3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v468, v156, v457);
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
																					v503 = i3645fc697d1d827d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v156, v165, v174, v457, v487);
																					if ((v503 == 0u32)) {
																						(v513, v514) = (v488, v489);
																						break 'b190;
																					} else {
																						v508 = i38a1585d86fc7c34(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v156, v165, v174, v457, v487, v503);
																						if ((!v508)) {
																							(v513, v514) = (v488, v489);
																							break 'b190;
																						} else {
																							if v500 {
																								'b219: {
																									v524 = (((v101.wrapping_add((((5u32.wrapping_add(((v503.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v525 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v87, v524);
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
																{ let a = [(v252.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v569); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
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
															v586 = (l64(cat_w(v463, R([vdupq_n_u32(0); 2])))[first(&v582) & 7] as u64);
															v587 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v582, v112, 15u32, v586);
															if ((!v587)) {
																v591 = orr_r(v581, v582);
																v270 = v591;
																break 'b36;
															} else {
																if v583 {
																	v594 = (((v181 as u64)) as *const u32).read_unaligned();
																	v595 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v582, v87, v594);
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
																		(((v595.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v430)[last(&v582)] as u32));
																		{ let i = words2(v435); stj_u32(v582, v462, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v626, v627, v628, v629) = (v582, 0u32, splat(0u32 as u32), v437);
																		'l233: loop {
																			'b244: {
																				v630 = any(&v626);
																				if v630 {
																					v634 = splat(if ((v627 < v442)) { u32::MAX } else { 0 });
																					v635 = and_r(v626, v634);
																					v636 = any(&v635);
																					if v636 {
																						v639 = ib17655f8dc0064e3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v635, v156, v627);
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
																											v670 = i3645fc697d1d827d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v156, v165, v174, v627, v654);
																											if ((v670 == 0u32)) {
																												(v680, v681) = (v655, v656);
																												break 'b257;
																											} else {
																												v675 = i38a1585d86fc7c34(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v156, v165, v174, v627, v654, v670);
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
																															v694 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v87, v693);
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
																															{ let i = words2(v711); stj_u32(v710, splat(v686 as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v715 = add_r(v688, splat(4u32 as u32));
																															v717 = add64(splat64(v595 as u64), cat_w(v715, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v715); stj_u32(v710, splat(v685.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v720 = add_r(v688, splat(8u32 as u32));
																															{ let i = words2(v720); stj_u32(v710, v707, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v724 = add_r(v688, splat(12u32 as u32));
																															{ let i = words2(v724); stj_u32(v710, v656, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v728 = add_r(v688, splat(16u32 as u32));
																															v730 = add64(splat64(v595 as u64), cat_w(v728, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v728); stj_u32(v710, add_r(v656, mul_r(splat(4u32 as u32), v707)), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																																			{ let i = words2(v765); stj_u32(v760, splat(0u32 as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																				(((v252.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v430)[last(&v582)] as u32));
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
															v814 = i27f28bfeb4851599(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v810, v87, v156, v159, v162, v165, v177, v168, v171, v796, v172, v174);
															v815 = (v814 != 4294967295u32);
															if v815 {
																v818 = i8a0523236757e367(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v810, v156, v165, v168, v796, v172);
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
																v836 = i256210bab0728879(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v833, v171, v814);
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
														v853 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v805, v87, v852);
														v854 = (words2(v800)[first(&v805) & 7] as u32);
														v855 = ibbe556a4768894cb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v805, v853, v854);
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
																	v875 = i27f28bfeb4851599(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v871, v87, v156, v159, v162, v165, v177, v168, v171, v864, v172, v174);
																	v876 = (v875 == 4294967295u32);
																	if v876 {
																		v892 = splat(if v876 { u32::MAX } else { 0 });
																		break 'b154;
																	} else {
																		v880 = i8a0523236757e367(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v871, v156, v165, v168, v864, v172);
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
																		v897 = i256210bab0728879(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v894, v171, v875);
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
																		(((v171.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v875).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v865)[last(&v906)] as u32));
																		v917 = cne_r(v865, splat(268435455u32 as u32));
																		v918 = and_r(v906, v917);
																		v919 = any(&v918);
																		if v919 {
																			v927 = i256210bab0728879(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v918, v171, v875);
																			v929 = bsl_r(v918, add_r(v865, splat(v927 as u32)), v865);
																			v930 = i256210bab0728879(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v918, v171, v875);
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
													v962 = i759c6d8f90e77a44(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v958, v156, v165, v168, v950, v172, v174);
													v963 = (v962 == 4294967295u32);
													if v963 {
														v971 = splat(if v963 { u32::MAX } else { 0 });
														break 'b109;
													} else {
														v967 = i0384471d8f08616e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v958, v156, v165, v168, v950, v172);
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
														(((v985 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v951))[last(&v975)] as u32));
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
											(((v252.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v954)[last(&v271)] as u32));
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
																		v1029 = i759c6d8f90e77a44(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1025, v156, v165, v168, v1011, v172, v174);
																		v1030 = (v1029 == v1003);
																		if v1030 {
																			v1033 = i0384471d8f08616e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1025, v156, v165, v168, v1011, v172);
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
																	v1054 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1020, v87, v1053);
																	v1055 = (words2(v1015)[first(&v1020) & 7] as u32);
																	v1056 = ibbe556a4768894cb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1020, v1054, v1055);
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
																				v1076 = i759c6d8f90e77a44(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1072, v156, v165, v168, v1065, v172, v174);
																				v1077 = (v1076 != v1003);
																				if v1077 {
																					v1084 = splat(if v1077 { u32::MAX } else { 0 });
																					break 'b222;
																				} else {
																					v1081 = i0384471d8f08616e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1072, v156, v165, v168, v1065, v172);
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
																					(((v1098 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1066))[last(&v1088)] as u32));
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

/// `fx_rounds_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i243083acee3fa0e3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: u32;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v36: bool;
	let mut v40: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = i5c54c8c1e928bde0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = (v15 != 4294967295u32);
		if v16 {
			v18 = (v12 != 0u32);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	'b6: {
		if v21 {
			v24 = v14.wrapping_mul(8u32).wrapping_add(v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v32 = (((a0.wrapping_add(((v26.wrapping_add(128u32.wrapping_mul(v24)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (v32 != 0u32);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v21;
			break 'b6;
		}
	}
	'b9: {
		if v36 {
			v40 = v15;
			break 'b9;
		} else {
			v40 = 4294967295u32;
			break 'b9;
		}
	}
	return v40;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i248bfa58eec4f1f7(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v13: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = false;
		v16 = add64(a0, splat64(8u64 as u64));
		v17 = lda_u64(v16, v0);
		v18 = mul_r(splat(8u32 as u32), a1);
		v24 = lda_u32(add64(v17, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v25 = add64(a0, splat64(52u64 as u64));
		v26 = lda_u32(v25, v0);
		v27 = ceq_r(v26, splat(4u32 as u32));
		v28 = v27;
		v29 = and_r(v0, v28);
		v31 = lda_u32(add64(a0, splat64(44u64 as u64)), v29);
		v34 = and_r(v27, ceq_r(v31, splat(1u32 as u32)));
		v35 = and_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			v38 = ceq_r(v24, splat(1u32 as u32));
			v39 = v38;
			v40 = and_r(v35, v39);
			v41 = lda_u64(v16, v40);
			v47 = lda_u32(add64(v41, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v40);
			v49 = lda_u32(add64(a0, splat64(48u64 as u64)), v40);
			v51 = and_r(v38, ceq_r(v47, v49));
			(v54, v55) = (v35, v51);
			break 'b3;
		} else {
			(v54, v55) = (v9, splat(if v13 { u32::MAX } else { 0 }));
			break 'b3;
		}
	}
	v56 = bic_r(v0, v54);
	v57 = lda_u32(v25, v56);
	v59 = ceq_r(v57, splat(4u32 as u32));
	v60 = and_r(v56, v59);
	v62 = bsl_r(v60, ceq_r(v24, splat(3u32 as u32)), v55);
	v63 = orr_r(v54, v60);
	v64 = bic_r(v56, v63);
	return bsl_r(v64, ceq_r(v24, splat(0u32 as u32)), v62);
}

/// `wave_seed_open_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2495a2565d70fa1e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_match_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i24a6342bd40caa72(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v59: R<2>;
	let mut v65: bool;
	let mut v60: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	'b5: {
		v1 = k;
		v16 = ic71d3ebd32cff3d5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = lo::<2, 4>(v16);
		v19 = lo::<2, 4>(shr64(v16, (32u64 as u32) % 64));
		v21 = ceq_r(v19, splat(1u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = ceq_r(v19, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v36 = lda_u32(add64(add64(a1, splat64(40u64 as u64)), splat64(4u64 as u64)), v28);
					v37 = bsl_r(v28, v36, splat(1u32 as u32));
					v38 = orr_r(v22, v28);
					(v41, v42) = (v38, v37);
					break 'b6;
				} else {
					(v41, v42) = (v22, splat(1u32 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v23, v41);
			v44 = any(&v43);
			if v44 {
				'b12: {
					v47 = ceq_r(v19, splat(2u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v52 = add64(a1, splat64(8u64 as u64));
						v53 = lda_u64(v52, v48);
						v54 = add64(a1, splat64(40u64 as u64));
						v55 = lda_u64(v52, v48);
						v56 = i2313f3cc6a26cdaf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v48, v53, v54, v55, v17);
						(v62, v63, v64) = (v48, v56, splat(0u32 as u32));
						'l11: loop {
							v65 = any(&v62);
							if v65 {
								v68 = cne_r(v63, splat(4294967295u32 as u32));
								v69 = and_r(v62, v68);
								v70 = any(&v69);
								if v70 {
									v74 = bsl_r(v69, add_r(v64, splat(1u32 as u32)), v64);
									v75 = bic_r(v69, v41);
									v76 = any(&v75);
									if v76 {
										v79 = lda_u64(v52, v75);
										v80 = lda_u64(v52, v75);
										v81 = i491980d904e1cfd7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v75, v79, v54, v80, v63);
										v82 = lda_u64(v52, v75);
										v83 = lda_u64(v52, v75);
										v84 = i491980d904e1cfd7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v75, v82, v54, v83, v17);
										v86 = clt_r(v81, v84);
										v87 = bic_r(v75, v86);
										v88 = bsl_r(v87, splat(4294967295u32 as u32), v81);
										(v62, v63, v64) = (v75, v88, v74);
										continue 'l11;
									} else {
										v59 = v74;
										break 'b12;
									}
								} else {
									v59 = v64;
									break 'b12;
								}
							} else {
								v59 = v64;
								break 'b12;
							}
						}
					} else {
						v59 = splat(0u32 as u32);
						break 'b12;
					}
				}
				v60 = bsl_r(v43, v59, v42);
				v32 = v60;
				break 'b5;
			} else {
				v32 = v42;
				break 'b5;
			}
		} else {
			v32 = splat(1u32 as u32);
			break 'b5;
		}
	}
	return v32;
}

/// `i128_min`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i24d9531a6fb28db0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v5 = add64(a1, splat64(8u64 as u64));
	v6 = lda_u64(v5, v0);
	v7 = add64(a0, splat64(8u64 as u64));
	v8 = lda_u64(v7, v0);
	v9 = lt64s(v6, v8);
	v10 = v9;
	v11 = bic_r(v0, v10);
	v12 = lda_u64(v5, v11);
	v13 = lda_u64(v7, v11);
	v14 = eq64(v12, v13);
	v15 = v14;
	v16 = and_r(v11, v15);
	v17 = lda_u64(a1, v16);
	v18 = lda_u64(a0, v16);
	v22 = orr_r(v9, and_r(v14, lt64(v17, v18)));
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	v27 = bsl_w(v24, v26, v25);
	v28 = lda_u64(v5, v23);
	v29 = lda_u64(v7, v24);
	v30 = bsl_w(v24, v29, v28);
	v31 = fla((cx.fp as u64).wrapping_add(4096), 16);
	{ let i = words2(iota(0)); stj_u64(v0, v27, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v0, v30, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(1024), 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `rl_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i24d97a396c04279d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v63: u32;
	'b5: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a1, splat(0u32 as u32));
			v18 = and_r(v1, v17);
			v19 = bic_r(v1, v18);
			v20 = any(&v19);
			if v20 {
				(v28, v29, v30, v31) = (v19, 0u32, splat(4294967295u32 as u32), v18);
				'l6: loop {
					'b11: {
						v32 = any(&v28);
						if v32 {
							v40 = lda_u32(add64(a0, splat64(320u64 as u64)), v28);
							v42 = clt_r(splat(v29 as u32), v40);
							v43 = and_r(v28, v42);
							v44 = any(&v43);
							if v44 {
								v53 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v29).wrapping_add(0u32))) as u64)) as u64)), v43);
								v55 = ceq_r(v53, a1);
								v56 = and_r(v43, v55);
								v57 = bsl_r(v56, splat(v29 as u32), v30);
								v58 = orr_r(v31, v56);
								v59 = bic_r(v43, v58);
								v60 = any(&v59);
								if v60 {
									v63 = v29.wrapping_add(1u32);
									(v28, v29, v30, v31) = (v59, v63, v57, v58);
									continue 'l6;
								} else {
									(v34, v35) = (v58, v57);
									break 'b11;
								}
							} else {
								(v34, v35) = (v31, v30);
								break 'b11;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b11;
						}
					}
					v36 = bic_r(v19, v34);
					v37 = bsl_r(v36, splat(4294967295u32 as u32), v35);
					v24 = v37;
					break 'b5;
				}
			} else {
				v24 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v22 = ia3a41aa1ee65f989(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `own_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i24e42d6327232cc6(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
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
			v27 = i0eeefd0491f3a3f9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i6107bf1be1bcb259(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i25019b17afcf3a81(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v7 = add_r(a3, a4);
	v8 = add_r(a3, splat(1u32 as u32));
	v10 = clt_r(v7, v8);
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, v8);
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, v8);
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, v8);
}

/// `probe_open_below`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i250ac19a3b299f79(cx: Cx, k: R<2>, a0: u64, a1: u64) -> bool {
	let mut v10: R<2>;
	let mut v16: R<2>;
	let mut v37: bool;
	let mut v39: u32;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v50: u32;
	let mut v58: bool;
	let mut v55: u32;
	let mut v56: bool;
	let mut v67: bool;
	let mut v70: bool;
	let mut v73: u8;
	let mut v74: u32;
	let mut v76: u64;
	let mut v80: bool;
	let mut v83: bool;
	let mut v60: u32;
	let mut v64: u32;
	let mut v61: u32;
	let mut v62: bool;
	let mut v87: bool;
	let mut v90: bool;
	let mut v93: bool;
	let mut v118: u8;
	let mut v119: u32;
	let mut v120: u32;
	let mut v214: u32;
	let mut v212: u32;
	let mut v97: u8;
	let mut v98: u32;
	let mut v100: u64;
	let mut v106: bool;
	let mut v109: bool;
	let mut v128: u32;
	let mut v129: u32;
	let mut v135: u32;
	let mut v131: u32;
	let mut v132: i32;
	let mut v217: u32;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v140: u32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v159: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: bool;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v145: bool;
	let mut v155: u32;
	let mut v156: i32;
	let mut v233: u32;
	let mut v234: bool;
	let mut v237: bool;
	let mut v164: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v176: u32;
	let mut v177: u32;
	let mut v186: u32;
	let mut v169: bool;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: i64;
	let mut v183: i64;
	let mut v239: u64;
	let mut v243: u16;
	let mut v244: u32;
	let mut v245: u32;
	let mut v246: bool;
	let mut v249: bool;
	let mut v198: u32;
	let mut v201: u32;
	let mut v202: u32;
	let mut v203: bool;
	let mut v275: bool;
	let mut v251: u32;
	let mut v269: bool;
	let mut v252: u64;
	let mut v256: u16;
	let mut v257: u32;
	let mut v259: u64;
	let mut v265: bool;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v270: R<2>;
	let mut v279: u32;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v293: bool;
	let mut v282: bool;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v285: bool;
	let mut v288: bool;
	let mut v379: u32;
	let mut v307: i64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v316: i64;
	let mut v319: i32;
	let mut v327: u64;
	let mut v331: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v337: u32;
	let mut v358: u32;
	let mut v339: u32;
	let mut v340: u32;
	let mut v360: bool;
	let mut v361: R<2>;
	let mut v342: u32;
	let mut v344: u64;
	let mut v346: u32;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: i64;
	let mut v355: i64;
	let mut v368: u32;
	let mut v371: u32;
	let mut v372: u32;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v37 = false;
		v39 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v43 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v47 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v48 = (((a1 as u64)) as *const u64).read_unaligned();
		v49 = a0.wrapping_add(352u64);
		v50 = (((v49 as u64)) as *const u32).read_unaligned();
		if ((v50 == 4294967295u32)) {
			v58 = false;
			break 'b3;
		} else {
			'b6: {
				v55 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v56 = (0u32 < v55);
				if v56 {
					v67 = (0u32 < v39);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			'b9: {
				if v70 {
					v73 = (((v41.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v74 = (v73 as u32);
					v76 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v80 = (v74 == ((((v76.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v83 = v80;
					break 'b9;
				} else {
					v83 = v70;
					break 'b9;
				}
			}
			'b13: {
				if v83 {
					v60 = 0u32;
					'l12: loop {
						v61 = v60.wrapping_add(1u32);
						v62 = any(&v10);
						if v62 {
							'b23: {
								v87 = (v61 < v55);
								if v87 {
									v90 = (v61 < v39);
									v93 = v90;
									break 'b23;
								} else {
									v93 = v87;
									break 'b23;
								}
							}
							'b33: {
								if v93 {
									v97 = (((v41.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
									v98 = (v97 as u32);
									v100 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = (v98 == ((((v100.wrapping_shr(((4u32.wrapping_mul(v61) as u64)) as u32) as u32)) & 15u32)));
									v109 = v106;
									break 'b33;
								} else {
									v109 = v93;
									break 'b33;
								}
							}
							if v109 {
								v60 = v61;
								continue 'l12;
							} else {
								v64 = v61;
								break 'b13;
							}
						} else {
							v64 = v61;
							break 'b13;
						}
					}
				} else {
					v64 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v64 == v55)) {
					if ((v55 < v39)) {
						v118 = (((v41.wrapping_add(((v55 as u64))) as u64)) as *const u8).read_unaligned();
						v119 = (v118 as u32);
						v120 = (((v49 as u64)) as *const u32).read_unaligned();
						if ((v119 == v120)) {
							'b35: {
								if ((v43 < v45)) {
									(v128, v129) = (v43, v45);
									'l34: loop {
										'b46: {
											v131 = v128.wrapping_add(v129).checked_div(2u32).unwrap_or(0);
											v132 = id1e68ead916645fb(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v10, a0, a1, v131, v55);
											if ((v132 < (0i64 as i32))) {
												v140 = v131.wrapping_add(1u32);
												(v143, v144) = (v140, v129);
												break 'b46;
											} else {
												(v143, v144) = (v128, v131);
												break 'b46;
											}
										}
										v145 = any(&v10);
										if v145 {
											if ((v143 < v144)) {
												(v128, v129) = (v143, v144);
												continue 'l34;
											} else {
												v135 = v143;
												break 'b35;
											}
										} else {
											v135 = v143;
											break 'b35;
										}
									}
								} else {
									v135 = v43;
									break 'b35;
								}
							}
							'b48: {
								if ((v135 < v45)) {
									(v152, v153) = (v135, v45);
									'l47: loop {
										'b60: {
											v155 = v152.wrapping_add(v153).checked_div(2u32).unwrap_or(0);
											v156 = id1e68ead916645fb(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v10, a0, a1, v155, v55);
											if ((v156 <= (0i64 as i32))) {
												v164 = v155.wrapping_add(1u32);
												(v167, v168) = (v164, v153);
												break 'b60;
											} else {
												(v167, v168) = (v152, v155);
												break 'b60;
											}
										}
										v169 = any(&v10);
										if v169 {
											if ((v167 < v168)) {
												(v152, v153) = (v167, v168);
												continue 'l47;
											} else {
												v159 = v167;
												break 'b48;
											}
										} else {
											v159 = v167;
											break 'b48;
										}
									}
								} else {
									v159 = v135;
									break 'b48;
								}
							}
							'b62: {
								if ((v135 < v159)) {
									(v176, v177) = (v135, v159);
									'l61: loop {
										'b72: {
											v179 = v176.wrapping_add(v177).checked_div(2u32).unwrap_or(0);
											v180 = (((v49 as u64)) as *const u32).read_unaligned();
											v181 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v10, a1, v179, v180);
											v183 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
											if ((v181 < v183)) {
												v198 = v179.wrapping_add(1u32);
												(v201, v202) = (v198, v177);
												break 'b72;
											} else {
												(v201, v202) = (v176, v179);
												break 'b72;
											}
										}
										v203 = any(&v10);
										if v203 {
											if ((v201 < v202)) {
												(v176, v177) = (v201, v202);
												continue 'l61;
											} else {
												v186 = v201;
												break 'b62;
											}
										} else {
											v186 = v201;
											break 'b62;
										}
									}
								} else {
									v186 = v135;
									break 'b62;
								}
							}
							(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v55);
							(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v135);
							(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v186);
							v58 = true;
							break 'b3;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b32: {
				if v47 {
					v214 = 0u32;
					break 'b32;
				} else {
					v212 = (((v48.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v214 = v212;
					break 'b32;
				}
			}
			'b45: {
				if ((0u32 < v214)) {
					(v217, v218, v219) = (0u32, v16, v37);
					'l44: loop {
						'b57: {
							v220 = i269a756a8da60cd0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v10, a1, v217);
							v222 = (((v220.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v223 = (v222 == 2u32);
							if v223 {
								v233 = (((v220.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v234 = (v233 > v55);
								v237 = v234;
								break 'b57;
							} else {
								v237 = v223;
								break 'b57;
							}
						}
						'b69: {
							if v237 {
								v239 = v220.wrapping_add(8u64);
								v243 = (((v239.wrapping_add(((2u32.wrapping_mul(v55) as u64))) as u64)) as *const u16).read_unaligned();
								v244 = (v243 as u32);
								v245 = (((v49 as u64)) as *const u32).read_unaligned();
								v246 = (v244 == v245);
								v249 = v246;
								break 'b69;
							} else {
								v249 = v237;
								break 'b69;
							}
						}
						'b77: {
							if v56 {
								v275 = v249;
								break 'b77;
							} else {
								v275 = v56;
								break 'b77;
							}
						}
						'b83: {
							if v275 {
								v251 = 0u32;
								'l82: loop {
									v252 = v220.wrapping_add(8u64);
									v256 = (((v252.wrapping_add(((2u32.wrapping_mul(v251) as u64))) as u64)) as *const u16).read_unaligned();
									v257 = (v256 as u32);
									v259 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v265 = (v257 == ((((v259.wrapping_shr(((4u32.wrapping_mul(v251) as u64)) as u32) as u32)) & 15u32)));
									v266 = bic_r(v10, v218);
									v267 = any(&v266);
									if v267 {
										v279 = v251.wrapping_add(1u32);
										if v267 {
											'b99: {
												v282 = (v279 < v55);
												if v282 {
													v285 = if any(&v266) { v265 } else { v282 };
													v288 = v285;
													break 'b99;
												} else {
													v288 = v282;
													break 'b99;
												}
											}
											if v288 {
												v251 = v279;
												continue 'l82;
											} else {
												v269 = v265;
												break 'b83;
											}
										} else {
											v269 = v265;
											break 'b83;
										}
									} else {
										v269 = v265;
										break 'b83;
									}
								}
							} else {
								v269 = v249;
								break 'b83;
							}
						}
						'b90: {
							v270 = bic_r(v10, v218);
							if ((!v269)) {
								(v295, v296) = (v218, v219);
								break 'b90;
							} else {
								v293 = any(&v270);
								if v293 {
									'b102: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v55 != 0u32)) {
											ie6adab6d12d9bc9f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v270, a0, v220);
											break 'b102;
										} else {
											v307 = (v220 as i64);
											v311 = (v307.wrapping_sub(((v48 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v312 = a0.wrapping_add(340u64);
											v313 = v311.wrapping_add(40u32);
											v316 = (((v313 & ((!3u32)))) as i64);
											v319 = (((v48.wrapping_add(((v313 as u64))) as u64)) as *const i32).read_unaligned();
											(((v312 as u64)) as *mut u32).write_unaligned(((v316.wrapping_add((((v319 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v327 = a0.wrapping_add(332u64);
											v331 = (((v48.wrapping_add(((v313.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v327 as u64)) as *mut u32).write_unaligned(v331);
											break 'b102;
										}
									}
									'b111: {
										v335 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v336 = a0.wrapping_add(332u64);
										v337 = (((v336 as u64)) as *const u32).read_unaligned();
										if v293 {
											if ((v335 < v337)) {
												(v339, v340) = (v335, v337);
												'l112: loop {
													'b115: {
														v342 = v339.wrapping_add(v340).checked_div(2u32).unwrap_or(0);
														v344 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
														v346 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
														v351 = (((v344.wrapping_add(((v346.wrapping_add(4u32.wrapping_mul(v342)) as u64))) as u64)) as *const u32).read_unaligned();
														v352 = (((v49 as u64)) as *const u32).read_unaligned();
														v353 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v270, a1, v351, v352);
														v355 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
														if ((v353 < v355)) {
															v368 = v342.wrapping_add(1u32);
															(v371, v372) = (v368, v340);
															break 'b115;
														} else {
															(v371, v372) = (v339, v342);
															break 'b115;
														}
													}
													if v293 {
														if ((v371 < v372)) {
															(v339, v340) = (v371, v372);
															continue 'l112;
														} else {
															v358 = v371;
															break 'b111;
														}
													} else {
														v358 = v371;
														break 'b111;
													}
												}
											} else {
												v358 = v335;
												break 'b111;
											}
										} else {
											v358 = v335;
											break 'b111;
										}
									}
									(((v336 as u64)) as *mut u32).write_unaligned(v358);
									v360 = if any(&v270) { true } else { v219 };
									v361 = orr_r(v218, v270);
									(v295, v296) = (v361, v360);
									break 'b90;
								} else {
									(v295, v296) = (v218, v219);
									break 'b90;
								}
							}
						}
						v297 = bic_r(v10, v295);
						v298 = any(&v297);
						if v298 {
							v379 = v217.wrapping_add(1u32);
							if v298 {
								if ((v379 < v214)) {
									(v217, v218, v219) = (v379, v295, v296);
									continue 'l44;
								} else {
									(v225, v226) = (v295, v296);
									break 'b45;
								}
							} else {
								(v225, v226) = (v295, v296);
								break 'b45;
							}
						} else {
							(v225, v226) = (v295, v296);
							break 'b45;
						}
					}
				} else {
					(v225, v226) = (v16, v37);
					break 'b45;
				}
			}
			v227 = bic_r(v10, v225);
			v228 = if any(&v227) { false } else { v226 };
			v58 = v228;
			break 'b3;
		}
	}
	return v58;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i25179db753a6860f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = ib9a7520307c2cc58(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(40u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(36u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = ia82504eb3846cd3f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `key_cols`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i25394bc484386bd4(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: u64;
	let mut v39: R<4>;
	let mut v42: u32;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			(v19, v20, v21) = (v1, 0u32, splat64(0u64 as u64));
			'l3: loop {
				v22 = any(&v19);
				if v22 {
					v25 = clt_r(splat(v20 as u32), a1);
					v26 = and_r(v19, v25);
					v27 = any(&v26);
					if v27 {
						v33 = lda_u8(add64(a0, splat64(((48u32.wrapping_add(v20) as u64)) as u64)), v26);
						v34 = cat_w(v33, R([vdupq_n_u32(0); 2]));
						v36 = (4u32.wrapping_mul(v20) as u64);
						v39 = bsl_w(v26, orr_r(v21, shl64(v34, (v36 as u32) % 64)), v21);
						if v27 {
							v42 = v20.wrapping_add(1u32);
							(v19, v20, v21) = (v26, v42, v39);
							continue 'l3;
						} else {
							v17 = v39;
							break 'b4;
						}
					} else {
						v17 = v21;
						break 'b4;
					}
				} else {
					v17 = v21;
					break 'b4;
				}
			}
		} else {
			v15 = i90a6be6954a14978(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1);
			v17 = v15;
			break 'b4;
		}
	}
	return v17;
}

/// `probe_of_words`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2543eb5aa399a59a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<4>;
	let mut v39: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: u64;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v41: R<4>;
	let mut v60: u32;
	'b3: {
		v0 = k;
		v10 = fla((cx.fp as u64).wrapping_add(6656), 368);
		v11 = fla((cx.fp as u64).wrapping_add(18432), 368);
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
			v19 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		} else {
			i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, v12, a1);
			v23 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v0, 368);
	v28 = ld_u64(((cx.fp as u64).wrapping_add(18432).wrapping_add(280u64)) as *const u8, iota(0), 368);
	v29 = fla((cx.fp as u64).wrapping_add(6960), 368);
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(6960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6832), 368);
	{ let i = words2(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(6832)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6956), 368);
	{ let i = words2(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(6956)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	(v36, v37, v38) = (v0, 0u32, v28);
	'l4: loop {
		'b9: {
			v39 = any(&v36);
			if v39 {
				v45 = clt_r(splat(v37 as u32), a4);
				v46 = and_r(v36, v45);
				v47 = any(&v46);
				if v47 {
					v50 = fla((cx.fp as u64).wrapping_add(6936), 368);
					v51 = (v37 as u64);
					v55 = orr_r(v38, splat64(v51.wrapping_shl(((4u32.wrapping_mul(v37) as u64)) as u32) as u64));
					{ let i = words2(iota(0)); stj_u64(v46, v55, |j| (((cx.fp as u64).wrapping_add(6936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v57 = bsl_w(v46, v55, v38);
					if v47 {
						v60 = v37.wrapping_add(1u32);
						(v36, v37, v38) = (v46, v60, v57);
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v41 = fla((cx.fp as u64).wrapping_add(30720), 368);
		cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6656), &v0, 368);
		return ;
	}
}

/// `wv_crows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i256210bab0728879(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `fx_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i25af0ca7ff695dab(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u64) {
	let mut v3: R<2>;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u64;
	v3 = k;
	v22 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	v27 = (cx.fp as u64).wrapping_add(3584);
	(((v27.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v27.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v27.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v27.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v27.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(a3);
	(((v27.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(a4);
	(((v27.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v22);
	(((v27.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v24);
	(((v27.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v26);
	(((v27.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(a5);
	return ;
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i25da2fac4372cbb7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	v1 = k;
	v9 = i0fa77283a09b995e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
	v11 = (v9.wrapping_shr(32u64 as u32) as u32);
	v13 = i0b9201c704cdb154(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, v11, ((v9 as u32)), 0u32, 1u32, a3);
	v15 = clt_r(v13, splat(1u32 as u32));
	v16 = bic_r(v1, v15);
	v19 = cgt_r(bsl_r(v16, v13, splat(1u32 as u32)), splat(1u32 as u32));
	v20 = bic_r(v1, v19);
	return bsl_r(v20, splat(4294967295u32 as u32), splat(a3.wrapping_add(1u32) as u32));
}

/// `sk_page_add`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i25fe7fdad699a34d(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: i64;
	let mut v19: R<4>;
	let mut v20: i64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u64;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: u64;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v68: R<2>;
	'b5: {
		v6 = k;
		v17 = a0.wrapping_add(24u64);
		v18 = (((v17 as u64)) as *const i64).read_unaligned();
		v19 = sub64(a1, splat64(v18 as u64));
		v20 = (((v17 as u64)) as *const i64).read_unaligned();
		v21 = ge64s(a1, splat64(v20 as u64));
		v23 = and_r(v21, ge64s(v19, splat64((0i64 as i64) as u64)));
		v26 = and_r(v23, lt64s(v19, splat64((4096i64 as i64) as u64)));
		v27 = bic_r(v6, v26);
		v29 = bsl_r(v27, splat(4294967295u32 as u32), (lo::<2, 4>(v19)));
		v31 = ceq_r(v29, splat(4294967295u32 as u32));
		v32 = and_r(v6, v31);
		v33 = bic_r(v6, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = a0.wrapping_add(2384u64);
				v39 = add64(splat64(v36 as u64), mul64(cat_w(v29, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v40 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
				v41 = cat_w(v40, R([vdupq_n_u32(0); 2]));
				v43 = eq64(v41, splat64(0u64 as u64));
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					v50 = a0.wrapping_add(32u64);
					v51 = (((v50 as u64)) as *const u64).read_unaligned();
					(((v50 as u64)) as *mut u64).write_unaligned(v51.wrapping_add(1u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v56 = a0.wrapping_add(40u64);
			v58 = mul64(mul64(splat64(2u64 as u64), v41), splat64(a2 as u64));
			v60 = add64(v58, splat64(a2.wrapping_mul(a2) as u64));
			v61 = (((v56 as u64)) as *const u64).read_unaligned();
			(((v56 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v61 as u64), v60))[last(&v33)] as u64));
			v64 = (a2 as u32);
			v65 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
			{ let i = words2(v29); stj_u32(v33, add_r(v65, splat(v64 as u32)), |j| ((0u64.wrapping_add((v36 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v68 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v68;
			break 'b5;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v48;
}

/// `atoms_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i25fe8454d7812719(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v17 = 0u32;
	v18 = lda_u64(a0, v3);
	v19 = add64(a0, splat64(8u64 as u64));
	v20 = lda_u32(v19, v3);
	v24 = lda_u32(add64(v18, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v25 = lda_u64(a0, v3);
	v26 = lda_u32(v19, v3);
	v30 = lda_u32(add64(v25, cat_w(add_r(v26, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v31 = add_r(v24, v30);
	v32 = lda_u64(a0, v3);
	v33 = lda_u32(v19, v3);
	v37 = lda_u32(add64(v32, cat_w(add_r(v33, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v38 = lda_u32(v19, v3);
	v39 = add_r(v38, splat(80u32 as u32));
	v42 = and_r(v39, splat(((!7u32)) as u32));
	v43 = lda_u64(a0, v3);
	v46 = lda_u32(add64(v43, cat_w(v39, R([vdupq_n_u32(0); 2]))), v3);
	v49 = add_r(v42, mul_r(v46, splat((8i64 as i32) as u32)));
	v51 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v53 = and_r((lo::<2, 4>(a2)), v37);
	(v55, v56, v57, v58) = (v3, v53, splat(v17 as u32), v8);
	'l1: loop {
		'b6: {
			v59 = lda_u64(a0, v55);
			v61 = add_r(v49, mul_r(splat(8u32 as u32), v56));
			v64 = lda_u32(add64(v59, cat_w(v61, R([vdupq_n_u32(0); 2]))), v55);
			v66 = ceq_r(v64, splat(0u32 as u32));
			v67 = and_r(v55, v66);
			v68 = bsl_r(v67, splat(4294967295u32 as u32), v57);
			v69 = orr_r(v58, v67);
			v70 = bic_r(v55, v69);
			v71 = any(&v70);
			if v71 {
				'b7: {
					v73 = sub_r(v64, splat(1u32 as u32));
					v74 = lda_u64(a0, v70);
					v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
					v79 = ceq_r(v78, v51);
					v81 = and_r(v79, cge_r(v73, v24));
					v83 = and_r(v81, clt_r(v73, v31));
					v84 = v83;
					v85 = and_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						v95 = i06c87d684b44f3a6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v85, a0, sub_r(v73, v24), a1);
						v96 = bsl_r(v85, v95, v83);
						v99 = v96;
						break 'b7;
					} else {
						v99 = v83;
						break 'b7;
					}
				}
				v100 = v99;
				v101 = and_r(v70, v100);
				v102 = bsl_r(v101, v73, v68);
				v103 = orr_r(v69, v101);
				(v89, v90) = (v103, v102);
				break 'b6;
			} else {
				(v89, v90) = (v69, v68);
				break 'b6;
			}
		}
		v91 = bic_r(v55, v89);
		v92 = any(&v91);
		if v92 {
			v106 = and_r(add_r(v56, splat(1u32 as u32)), v37);
			if v92 {
				(v55, v56, v57, v58) = (v91, v106, v90, v89);
				continue 'l1;
			} else {
				return v90;
			}
		} else {
			return v90;
		}
	}
}

/// `house_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i26014650a2024e11(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ibf07f127e3770930(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

