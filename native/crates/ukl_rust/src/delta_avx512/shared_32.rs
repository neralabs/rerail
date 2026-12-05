//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i858d6ccc848f5b5d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v87: i64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<1>;
	let mut v127: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v162: u64;
	let mut v164: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v181: R<1>;
	let mut v182: u32;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v256: R<1>;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v193: u32;
	let mut v196: u32;
	let mut v200: u32;
	let mut v204: u32;
	let mut v205: bool;
	let mut v260: bool;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v316: R<1>;
	let mut v317: u32;
	let mut v318: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v269: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v275: bool;
	let mut v319: bool;
	let mut v221: u32;
	let mut v225: u32;
	let mut v226: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v232: R<1>;
	let mut v280: u32;
	let mut v285: u32;
	let mut v289: u32;
	let mut v290: R<1>;
	let mut v291: u32;
	let mut v292: bool;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v369: R<1>;
	let mut v370: u32;
	let mut v246: bool;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v235: u64;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: u32;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v328: u32;
	let mut v332: u32;
	let mut v333: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v339: u32;
	let mut v341: bool;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v371: bool;
	let mut v251: R<1>;
	let mut v253: u32;
	let mut v305: u32;
	let mut v346: bool;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v404: R<1>;
	let mut v405: u32;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v380: u32;
	let mut v384: u32;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v414: bool;
	let mut v313: u32;
	let mut v357: u64;
	let mut v358: u32;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v429: u32;
	let mut v432: u32;
	let mut v436: u32;
	let mut v440: u32;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v366: u32;
	let mut v401: u32;
	let mut v449: bool;
	let mut v463: R<1>;
	let mut v464: u32;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v590: R<1>;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v598: u32;
	let mut v599: R<1>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v473: bool;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v616: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v586: u32;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v486: u32;
	let mut v490: u32;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v505: u32;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: u32;
	let mut v633: u32;
	let mut v636: u32;
	let mut v640: u32;
	let mut v644: u32;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v652: R<1>;
	let mut v653: u64;
	let mut v654: u32;
	let mut v655: u64;
	let mut v657: u32;
	let mut v658: u64;
	let mut v660: u64;
	let mut v662: i64;
	let mut v663: R<2>;
	let mut v665: i32;
	let mut v666: u32;
	let mut v668: u32;
	let mut v671: i64;
	let mut v672: R<2>;
	let mut v674: u32;
	let mut v675: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1051: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v700: bool;
	let mut v717: R<1>;
	let mut v718: u32;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v1062: u64;
	let mut v1064: u32;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1070: bool;
	let mut v583: u32;
	let mut v535: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v730: bool;
	let mut v714: R<1>;
	let mut v715: bool;
	let mut v1072: u64;
	let mut v546: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v1020: u32;
	let mut v560: u32;
	let mut v564: u32;
	let mut v565: bool;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: bool;
	let mut v551: R<1>;
	let mut v554: R<1>;
	let mut v738: u32;
	let mut v743: u32;
	let mut v747: u32;
	let mut v748: u32;
	let mut v752: u32;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v767: u32;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: u32;
	let mut v571: bool;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v580: R<1>;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v798: u64;
	let mut v799: u32;
	let mut v802: R<1>;
	let mut v803: u32;
	let mut v804: R<1>;
	let mut v1017: u32;
	let mut v805: bool;
	let mut v830: bool;
	let mut v807: R<1>;
	let mut v834: R<1>;
	let mut v837: R<1>;
	let mut v808: R<1>;
	let mut v813: R<1>;
	let mut v814: bool;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v819: R<1>;
	let mut v822: u64;
	let mut v823: u32;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: u32;
	let mut v828: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: bool;
	let mut v866: R<1>;
	let mut v868: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v842: bool;
	let mut v938: R<1>;
	let mut v939: u32;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v883: R<1>;
	let mut v885: R<1>;
	let mut v890: bool;
	let mut v850: u32;
	let mut v852: R<1>;
	let mut v855: R<1>;
	let mut v942: bool;
	let mut v897: u32;
	let mut v898: u32;
	let mut v899: bool;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v892: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: bool;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: bool;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v905: bool;
	let mut v906: R<1>;
	let mut v909: R<1>;
	let mut v862: u32;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v974: R<1>;
	let mut v977: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: bool;
	let mut v910: R<1>;
	let mut v911: bool;
	let mut v923: R<1>;
	let mut v925: R<1>;
	let mut v931: R<1>;
	let mut v933: R<1>;
	let mut v986: R<1>;
	let mut v987: u32;
	let mut v988: u32;
	let mut v989: bool;
	let mut v990: R<1>;
	let mut v993: R<1>;
	let mut v1009: R<1>;
	let mut v1011: R<2>;
	let mut v1012: R<1>;
	let mut v914: R<1>;
	let mut v916: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v997: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: bool;
	let mut v1006: u32;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64).wrapping_add(7936);
	v95 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v122 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(16u32) as u32), a28);
			v127 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v122, splat(v127 as u32));
			v129 = v128;
			v130 = bic_r(v28, v129);
			v131 = any(&v130);
			if v131 {
				'b8: {
					v134 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v135 = (v134 != 0u32);
					if v135 {
						v150 = splat(if v135 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v146 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v148 = bsl_r(v130, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v150 = v148;
						break 'b8;
					}
				}
				v151 = bsl_r(v130, v150, v128);
				v138 = v151;
				break 'b7;
			} else {
				v138 = v128;
				break 'b7;
			}
		}
		v139 = v138;
		v140 = and_r(v28, v139);
		v141 = bic_r(v28, v140);
		v142 = any(&v141);
		if v142 {
			v154 = cne_r(v122, splat(0u32 as u32));
			v155 = and_r(v141, v154);
			v156 = orr_r(v140, v155);
			v157 = bic_r(v141, v156);
			v158 = any(&v157);
			if v158 {
				v161 = (cx.fp as u64).wrapping_add(19968);
				v162 = (cx.fp as u64).wrapping_add(26624);
				ie33d8259c906257b(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v164 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v164 as u64) as *const u8, (v162 as u64) as *mut u8, 208);
				core::ptr::copy((v162 as u64) as *const u8, (v161 as u64) as *mut u8, 208);
				v168 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v168);
				v170 = i73ca0a171a65f9be(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v172 = (((v169.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v174 = (((v169.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v169.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v177 = v169.wrapping_add(504u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				(v181, v182, v183) = (v157, 0u32, splat(v58 as u32));
				'l13: loop {
					'b18: {
						v184 = any(&v181);
						if v184 {
							v187 = splat(if ((v182 < v170)) { u32::MAX } else { 0 });
							v188 = and_r(v181, v187);
							v189 = any(&v188);
							if v189 {
								'b23: {
									v193 = 1200u32.wrapping_add(16u32.wrapping_mul(v182));
									v196 = (((v169.wrapping_add(((v193 as u64))) as u64)) as *const u32).read_unaligned();
									v200 = (((v169.wrapping_add(((v193.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v204 = (((v169.wrapping_add(((v193.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v205 = (v204 == 0u32);
									if v205 {
										v209 = bsl_r(v188, splat(if ((v200 > 0u32)) { u32::MAX } else { 0 }), splat(if v205 { u32::MAX } else { 0 }));
										v212 = v209;
										break 'b23;
									} else {
										v212 = splat(if v205 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								'b35: {
									v213 = v212;
									v214 = and_r(v188, v213);
									v215 = any(&v214);
									if v215 {
										'b40: {
											v221 = (((v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v196)) as u64))) as u64)) as *const u32).read_unaligned();
											v225 = (((v169.wrapping_add(((v221.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v226 = (v225 != 0u32);
											v227 = splat(if v226 { u32::MAX } else { 0 });
											v228 = and_r(v214, v227);
											v229 = any(&v228);
											if v229 {
												v246 = i685a4db45d455737(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v228, v169, v221);
												v247 = bsl_r(v228, splat(if v246 { u32::MAX } else { 0 }), splat(if v226 { u32::MAX } else { 0 }));
												v250 = v247;
												break 'b40;
											} else {
												v250 = splat(if v226 { u32::MAX } else { 0 });
												break 'b40;
											}
										}
										v251 = bsl_r(v214, v250, splat(if false { u32::MAX } else { 0 }));
										v232 = v251;
										break 'b35;
									} else {
										v232 = splat(if false { u32::MAX } else { 0 });
										break 'b35;
									}
								}
								v235 = v169.wrapping_add(((v193.wrapping_add(8u32) as u64)));
								v236 = v232;
								v237 = and_r(v188, v236);
								v238 = bic_r(v188, v236);
								v240 = bsl_r(v238, splat(0u32 as u32), bsl_r(v237, splat(1u32 as u32), v183));
								v241 = (words1(v240)[first(&v188) & 15] as u32);
								(((v235 as u64)) as *mut u32).write_unaligned(v241);
								v243 = bic_r(v188, v156);
								v244 = any(&v243);
								if v244 {
									v253 = v182.wrapping_add(1u32);
									(v181, v182, v183) = (v243, v253, v240);
									continue 'l13;
								} else {
									(v256, v257, v258, v259) = (v157, 0u32, splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b18;
								}
							} else {
								(v256, v257, v258, v259) = (v157, 0u32, splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b18;
							}
						} else {
							(v256, v257, v258, v259) = (v157, 0u32, splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
							break 'b18;
						}
					}
					'l18: loop {
						'b26: {
							v260 = any(&v256);
							if v260 {
								v263 = splat(if ((v257 < v170)) { u32::MAX } else { 0 });
								v264 = and_r(v256, v263);
								v265 = any(&v264);
								if v265 {
									'b36: {
										v269 = 1200u32.wrapping_add(16u32.wrapping_mul(v257));
										v272 = v169.wrapping_add(((v269.wrapping_add(8u32) as u64)));
										v273 = (((v272 as u64)) as *const u32).read_unaligned();
										v275 = (((v273 & 1u32)) != 0u32);
										if v275 {
											v280 = (((v169.wrapping_add(((v269 as u64))) as u64)) as *const u32).read_unaligned();
											v285 = (((v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v280)) as u64))) as u64)) as *const u32).read_unaligned();
											v289 = (((v169.wrapping_add(((v285.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v290 = bsl_r(v264, splat(v289 as u32), v258);
											v291 = v289;
											v292 = i9c71bf1a184c7a09(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v264, v169, v170, v176, v291, v291);
											v293 = bsl_r(v264, splat(if v292 { u32::MAX } else { 0 }), v259);
											v294 = v292;
											v295 = bsl_r(v264, splat(if v294 { u32::MAX } else { 0 }), splat(if v275 { u32::MAX } else { 0 }));
											(v298, v299, v300) = (v295, v290, v293);
											break 'b36;
										} else {
											(v298, v299, v300) = (splat(if v275 { u32::MAX } else { 0 }), v258, v259);
											break 'b36;
										}
									}
									'b49: {
										v301 = v298;
										v302 = and_r(v264, v301);
										v303 = any(&v302);
										if v303 {
											v305 = (((v272 as u64)) as *const u32).read_unaligned();
											(((v272 as u64)) as *mut u32).write_unaligned(((v305 | 2u32)));
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v310 = bic_r(v264, v156);
									v311 = any(&v310);
									if v311 {
										v313 = v257.wrapping_add(1u32);
										(v256, v257, v258, v259) = (v310, v313, v299, v300);
										continue 'l18;
									} else {
										(v316, v317, v318) = (v157, 0u32, splat(if v71 { u32::MAX } else { 0 }));
										break 'b26;
									}
								} else {
									(v316, v317, v318) = (v157, 0u32, splat(if v71 { u32::MAX } else { 0 }));
									break 'b26;
								}
							} else {
								(v316, v317, v318) = (v157, 0u32, splat(if v71 { u32::MAX } else { 0 }));
								break 'b26;
							}
						}
						'l26: loop {
							'b39: {
								v319 = any(&v316);
								if v319 {
									v322 = splat(if ((v317 < v170)) { u32::MAX } else { 0 });
									v323 = and_r(v316, v322);
									v324 = any(&v323);
									if v324 {
										'b50: {
											v328 = 1200u32.wrapping_add(16u32.wrapping_mul(v317));
											v332 = (((v169.wrapping_add(((v328.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v333 = (v332 == 0u32);
											v334 = splat(if v333 { u32::MAX } else { 0 });
											v335 = and_r(v323, v334);
											v339 = (((base_on(&v335, (v169.wrapping_add(((v328.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v341 = (v333 & ((v339 > 0u32)));
											v342 = bsl_r(v323, splat(if v341 { u32::MAX } else { 0 }), v318);
											v343 = v341;
											if v343 {
												v346 = i0afe3f5d275ffc84(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v323, v169, v170, v176, v317);
												v347 = bsl_r(v323, splat(if v346 { u32::MAX } else { 0 }), splat(if v343 { u32::MAX } else { 0 }));
												v350 = v347;
												break 'b50;
											} else {
												v350 = splat(if v343 { u32::MAX } else { 0 });
												break 'b50;
											}
										}
										'b62: {
											v351 = v350;
											v352 = and_r(v323, v351);
											v353 = any(&v352);
											if v353 {
												v357 = v169.wrapping_add(((v328.wrapping_add(8u32) as u64)));
												v358 = (((v357 as u64)) as *const u32).read_unaligned();
												(((v357 as u64)) as *mut u32).write_unaligned(((v358 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v363 = bic_r(v323, v156);
										v364 = any(&v363);
										if v364 {
											v366 = v317.wrapping_add(1u32);
											(v316, v317, v318) = (v363, v366, v342);
											continue 'l26;
										} else {
											(v369, v370) = (v157, 0u32);
											break 'b39;
										}
									} else {
										(v369, v370) = (v157, 0u32);
										break 'b39;
									}
								} else {
									(v369, v370) = (v157, 0u32);
									break 'b39;
								}
							}
							'l39: loop {
								'b53: {
									v371 = any(&v369);
									if v371 {
										v374 = splat(if ((v370 < v170)) { u32::MAX } else { 0 });
										v375 = and_r(v369, v374);
										v376 = any(&v375);
										if v376 {
											'b63: {
												v380 = 1200u32.wrapping_add(16u32.wrapping_mul(v370));
												v384 = (((v169.wrapping_add(((v380.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v387 = splat(if ((((v384 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v388 = and_r(v375, v387);
												v389 = any(&v388);
												if v389 {
													(((v169.wrapping_add(((v380.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v398 = bic_r(v375, v156);
											v399 = any(&v398);
											if v399 {
												v401 = v370.wrapping_add(1u32);
												(v369, v370) = (v398, v401);
												continue 'l39;
											} else {
												(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v157, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v157, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v157, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v414 = any(&v404);
										if v414 {
											v423 = splat(if ((v405 < v170)) { u32::MAX } else { 0 });
											v424 = and_r(v404, v423);
											v425 = any(&v424);
											if v425 {
												'b76: {
													v429 = 1200u32.wrapping_add(16u32.wrapping_mul(v405));
													v432 = (((v169.wrapping_add(((v429 as u64))) as u64)) as *const u32).read_unaligned();
													v436 = (((v169.wrapping_add(((v429.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v440 = (((v169.wrapping_add(((v429.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v442 = splat(if ((v440 != 0u32)) { u32::MAX } else { 0 });
													v443 = and_r(v424, v442);
													v444 = bic_r(v424, v443);
													v445 = bic_r(v444, v156);
													v446 = any(&v445);
													if v446 {
														v449 = i64360e489692eebb(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v445, v169, v170, v176, v405);
														(v463, v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v445, 0u32, v406, v407, v408, v409, v410, v411, v412, v413);
														'l75: loop {
															v473 = any(&v463);
															if v473 {
																v476 = splat(if ((v464 < v436)) { u32::MAX } else { 0 });
																v477 = and_r(v463, v476);
																v478 = any(&v477);
																if v478 {
																	'b101: {
																		'b97: {
																			v486 = (((v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v432.wrapping_add(v464))) as u64))) as u64)) as *const u32).read_unaligned();
																			v490 = (((v169.wrapping_add(((v486.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v492 = splat(if ((v490 == 0u32)) { u32::MAX } else { 0 });
																			v493 = and_r(v477, v492);
																			v494 = bsl_r(v493, splat(0u32 as u32), v465);
																			v495 = bic_r(v477, v493);
																			v497 = splat(if ((v490 == 2u32)) { u32::MAX } else { 0 });
																			v498 = and_r(v495, v497);
																			v499 = bsl_r(v498, splat(3u32 as u32), v494);
																			v500 = orr_r(v493, v498);
																			v501 = bic_r(v495, v500);
																			v505 = (((base_on(&v501, (v169.wrapping_add(((v486.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v507 = splat(if ((v505 == 4294967295u32)) { u32::MAX } else { 0 });
																			v508 = and_r(v501, v507);
																			v509 = bic_r(v501, v507);
																			v511 = bsl_r(v509, splat(2u32 as u32), bsl_r(v508, splat(1u32 as u32), v466));
																			v512 = bsl_r(v501, v511, v499);
																			v513 = (words1(v512)[first(&v477) & 15] as u32);
																			if v449 {
																				if ((v513 == 3u32)) {
																					(v522, v523, v524, v525, v526, v527) = (v467, v468, v469, v470, v471, v472);
																					break 'b101;
																				} else {
																					break 'b97;
																				}
																			} else {
																				break 'b97;
																			}
																		}
																		if v478 {
																			'b115: {
																				if ((v513 == 0u32)) {
																					v535 = bsl_r(v477, add_r(v467, splat(1u32 as u32)), v467);
																					(v539, v540, v541, v542) = (v535, v468, v469, v470);
																					break 'b115;
																				} else {
																					if ((v513 == 1u32)) {
																						v546 = bsl_r(v477, add_r(v468, splat(1u32 as u32)), v468);
																						(v539, v540, v541, v542) = (v467, v546, v469, v470);
																						break 'b115;
																					} else {
																						if ((v513 == 2u32)) {
																							v551 = bsl_r(v477, add_r(v469, splat(1u32 as u32)), v469);
																							(v539, v540, v541, v542) = (v467, v468, v551, v470);
																							break 'b115;
																						} else {
																							v554 = bsl_r(v477, add_r(v470, splat(1u32 as u32)), v470);
																							(v539, v540, v541, v542) = (v467, v468, v469, v554);
																							break 'b115;
																						}
																					}
																				}
																			}
																			if ((v513 == 2u32)) {
																				'b132: {
																					v560 = (((v169.wrapping_add(((v486.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v564 = (((v169.wrapping_add(((v486.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v565 = (v560 == v564);
																					v566 = splat(if v565 { u32::MAX } else { 0 });
																					v567 = bic_r(v477, v566);
																					v568 = any(&v567);
																					if v568 {
																						v571 = i9c71bf1a184c7a09(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v567, v169, v170, v176, v560, v564);
																						v572 = bsl_r(v567, splat(if v571 { u32::MAX } else { 0 }), splat(if v565 { u32::MAX } else { 0 }));
																						v575 = v572;
																						break 'b132;
																					} else {
																						v575 = splat(if v565 { u32::MAX } else { 0 });
																						break 'b132;
																					}
																				}
																				v576 = bsl_r(v477, v575, v471);
																				v577 = (words1(v576)[first(&v477) & 15] != 0);
																				if v577 {
																					v580 = bsl_r(v477, add_r(v472, splat(1u32 as u32)), v472);
																					(v522, v523, v524, v525, v526, v527) = (v539, v540, v541, v542, v576, v580);
																					break 'b101;
																				} else {
																					(v522, v523, v524, v525, v526, v527) = (v539, v540, v541, v542, v576, v472);
																					break 'b101;
																				}
																			} else {
																				(v522, v523, v524, v525, v526, v527) = (v539, v540, v541, v542, v471, v472);
																				break 'b101;
																			}
																		} else {
																			(v522, v523, v524, v525, v526, v527) = (v467, v468, v469, v470, v471, v472);
																			break 'b101;
																		}
																	}
																	v528 = bic_r(v477, v156);
																	v529 = any(&v528);
																	if v529 {
																		v583 = v464.wrapping_add(1u32);
																		(v463, v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v528, v583, v512, v511, v522, v523, v524, v525, v526, v527);
																		continue 'l75;
																	} else {
																		(v452, v453, v454, v455, v456, v457, v458, v459) = (v512, v511, v522, v523, v524, v525, v526, v527);
																		break 'b76;
																	}
																} else {
																	(v452, v453, v454, v455, v456, v457, v458, v459) = (v465, v466, v467, v468, v469, v470, v471, v472);
																	break 'b76;
																}
															} else {
																(v452, v453, v454, v455, v456, v457, v458, v459) = (v465, v466, v467, v468, v469, v470, v471, v472);
																break 'b76;
															}
														}
													} else {
														(v452, v453, v454, v455, v456, v457, v458, v459) = (v406, v407, v408, v409, v410, v411, v412, v413);
														break 'b76;
													}
												}
												v460 = bic_r(v424, v156);
												v461 = any(&v460);
												if v461 {
													v586 = v405.wrapping_add(1u32);
													(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v460, v586, v452, v453, v454, v455, v456, v457, v458, v459);
													continue 'l53;
												} else {
													(v416, v417, v418, v419, v420) = (v454, v455, v456, v459, v457);
													break 'b66;
												}
											} else {
												(v416, v417, v418, v419, v420) = (v408, v409, v410, v413, v411);
												break 'b66;
											}
										} else {
											(v416, v417, v418, v419, v420) = (v408, v409, v410, v413, v411);
											break 'b66;
										}
									}
									if v158 {
										v590 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v416));
										v592 = add_r(v590, mul_r(splat(4u32 as u32), v417));
										v594 = add_r(v592, mul_r(splat(4u32 as u32), v418));
										(v597, v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615) = (v157, 0u32, splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32), v419, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v616 = any(&v597);
												if v616 {
													v627 = splat(if ((v598 < v170)) { u32::MAX } else { 0 });
													v628 = and_r(v597, v627);
													v629 = any(&v628);
													if v629 {
														'b98: {
															v633 = 1200u32.wrapping_add(16u32.wrapping_mul(v598));
															v636 = (((v169.wrapping_add(((v633 as u64))) as u64)) as *const u32).read_unaligned();
															v640 = (((v169.wrapping_add(((v633.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v644 = (((v169.wrapping_add(((v633.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v646 = splat(if ((v644 != 0u32)) { u32::MAX } else { 0 });
															v647 = and_r(v628, v646);
															v648 = any(&v647);
															if v648 {
																v652 = bsl_r(v647, add_r(v599, splat(1u32 as u32)), v599);
																v653 = (cx.fp as u64).wrapping_add(20144);
																v654 = (((v653 as u64)) as *const u32).read_unaligned();
																v655 = (cx.fp as u64).wrapping_add(45568);
																core::ptr::copy((v94 as u64) as *const u8, (v655 as u64) as *mut u8, 176);
																v657 = i1951a32bf1e2bc0d(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v647, v655, v654, v598);
																v658 = (cx.fp as u64).wrapping_add(51968);
																i3a0883320ef46667(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v647, v655, v657);
																v660 = (cx.fp as u64).wrapping_add(64000);
																core::ptr::copy((v660 as u64) as *const u8, (v658 as u64) as *mut u8, 80);
																v662 = id8c0fff25ff25d86(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v647, v658, v598, 0u32);
																v663 = bsl_w(v647, splat64(v662 as u64), v600);
																v665 = (words1((lo::<1, 2>(v663)))[first(&v647) & 15] as i32);
																v666 = (((v653 as u64)) as *const u32).read_unaligned();
																core::ptr::copy((v94 as u64) as *const u8, (v655 as u64) as *mut u8, 176);
																v668 = i1951a32bf1e2bc0d(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v647, v655, v666, v598);
																i3a0883320ef46667(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v647, v655, v668);
																core::ptr::copy((v660 as u64) as *const u8, (v658 as u64) as *mut u8, 80);
																v671 = id8c0fff25ff25d86(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v647, v658, v598, 1u32);
																v672 = bsl_w(v647, splat64(v671 as u64), v601);
																v674 = (words1((lo::<1, 2>(v672)))[first(&v647) & 15] as u32);
																v675 = ceq_r(v602, splat(0u32 as u32));
																v677 = orr_r(v675, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v665 as u32).0[r]), vreinterpretq_s32_u32(v603.0[r])))));
																v678 = ceq_r(splat(v665 as u32), v603);
																v682 = orr_r(v677, and_r(v678, clt_r(splat(v674 as u32), v604)));
																v683 = and_r(v647, v682);
																v684 = bsl_r(v683, splat(v665 as u32), v603);
																v685 = bsl_r(v683, splat(v674 as u32), v604);
																v686 = bsl_r(v683, splat(v644 as u32), v602);
																(v689, v690, v691, v692, v693, v694, v695) = (v647, v652, v663, v672, v686, v684, v685);
																break 'b98;
															} else {
																(v689, v690, v691, v692, v693, v694, v695) = (v60, v599, v600, v601, v602, v603, v604);
																break 'b98;
															}
														}
														'b112: {
															v696 = bic_r(v628, v689);
															v697 = bic_r(v696, v156);
															v698 = any(&v697);
															if v698 {
																v700 = i64360e489692eebb(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v697, v169, v170, v176, v598);
																(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729) = (v697, 0u32, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615);
																'l111: loop {
																	v730 = any(&v717);
																	if v730 {
																		v733 = splat(if ((v718 < v640)) { u32::MAX } else { 0 });
																		v734 = and_r(v717, v733);
																		v735 = any(&v734);
																		if v735 {
																			'b138: {
																				'b135: {
																					v738 = v636.wrapping_add(v718);
																					v743 = (((v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v738)) as u64))) as u64)) as *const u32).read_unaligned();
																					v747 = (((v169.wrapping_add(((v743.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v748 = v743.wrapping_add(48u32);
																					v752 = (((v169.wrapping_add(((v743.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v754 = splat(if ((v752 == 0u32)) { u32::MAX } else { 0 });
																					v755 = and_r(v734, v754);
																					v756 = bsl_r(v755, splat(0u32 as u32), v719);
																					v757 = bic_r(v734, v755);
																					v759 = splat(if ((v752 == 2u32)) { u32::MAX } else { 0 });
																					v760 = and_r(v757, v759);
																					v761 = bsl_r(v760, splat(3u32 as u32), v756);
																					v762 = orr_r(v755, v760);
																					v763 = bic_r(v757, v762);
																					v767 = (((base_on(&v763, (v169.wrapping_add(((v743.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v769 = splat(if ((v767 == 4294967295u32)) { u32::MAX } else { 0 });
																					v770 = and_r(v763, v769);
																					v771 = bic_r(v763, v769);
																					v773 = bsl_r(v771, splat(2u32 as u32), bsl_r(v770, splat(1u32 as u32), v720));
																					v774 = bsl_r(v763, v773, v761);
																					v775 = (words1(v774)[first(&v734) & 15] as u32);
																					if v700 {
																						if ((v775 == 3u32)) {
																							(v784, v785, v786, v787, v788, v789, v790, v791, v792) = (v721, v722, v723, v724, v725, v726, v727, v728, v729);
																							break 'b138;
																						} else {
																							break 'b135;
																						}
																					} else {
																						break 'b135;
																					}
																				}
																				if v735 {
																					v798 = v169.wrapping_add(((v743.wrapping_add(8u32) as u64)));
																					v799 = (((v798 as u64)) as *const u32).read_unaligned();
																					(v802, v803, v804) = (v734, 0u32, splat(4294967295u32 as u32));
																					'l143: loop {
																						'b148: {
																							v805 = any(&v802);
																							if v805 {
																								'b149: {
																									v830 = (v803 < 8u32);
																									if v830 {
																										v834 = bsl_r(v802, ceq_r(v804, splat(4294967295u32 as u32)), splat(if v830 { u32::MAX } else { 0 }));
																										v837 = v834;
																										break 'b149;
																									} else {
																										v837 = splat(if v830 { u32::MAX } else { 0 });
																										break 'b149;
																									}
																								}
																								v838 = v837;
																								v839 = and_r(v802, v838);
																								v840 = any(&v839);
																								if v840 {
																									'b162: {
																										v842 = (v799 != 0u32);
																										if v842 {
																											v850 = (((v169.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v803))) as u64))) as u64)) as *const u32).read_unaligned();
																											v852 = bsl_r(v839, splat(if ((v850 == v799)) { u32::MAX } else { 0 }), splat(if v842 { u32::MAX } else { 0 }));
																											v855 = v852;
																											break 'b162;
																										} else {
																											v855 = splat(if v842 { u32::MAX } else { 0 });
																											break 'b162;
																										}
																									}
																									v856 = v855;
																									v857 = and_r(v839, v856);
																									v858 = bsl_r(v857, splat(v803 as u32), v804);
																									v859 = bic_r(v839, v156);
																									v860 = any(&v859);
																									if v860 {
																										v862 = v803.wrapping_add(1u32);
																										(v802, v803, v804) = (v859, v862, v858);
																										continue 'l143;
																									} else {
																										v807 = v858;
																										break 'b148;
																									}
																								} else {
																									v807 = v804;
																									break 'b148;
																								}
																							} else {
																								v807 = v804;
																								break 'b148;
																							}
																						}
																						'b154: {
																							v808 = bic_r(v734, v156);
																							if any(&v808) { (((v169.wrapping_add(((v743.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v807)[last(&v808)] as u32)); }
																							v813 = ceq_r(v807, splat(4294967295u32 as u32));
																							v814 = (v775 == 0u32);
																							v816 = and_r(v813, splat(if v814 { u32::MAX } else { 0 }));
																							v817 = and_r(v808, v816);
																							v819 = bsl_r(v817, add_r(v721, splat(1u32 as u32)), v721);
																							v822 = v169.wrapping_add(((v743.wrapping_add(28u32) as u64)));
																							v823 = (((base_on(&v808, (v822 as u64)) as u64)) as *const u32).read_unaligned();
																							v825 = cgt_r(splat(v823 as u32), v722);
																							v826 = and_r(v808, v825);
																							v827 = (((base_on(&v826, (v822 as u64)) as u64)) as *const u32).read_unaligned();
																							v828 = bsl_r(v826, splat(v827 as u32), v722);
																							if v814 {
																								v866 = bsl_r(v808, add_r(v723, splat(1u32 as u32)), v723);
																								v868 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v723));
																								{ let i = words1(v868); stj_u32(v808, splat(v738 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v875, v876, v877, v878, v879, v880) = (v866, v724, v725, v726, v727, v728);
																								break 'b154;
																							} else {
																								if ((v775 == 1u32)) {
																									v883 = bsl_r(v808, add_r(v724, splat(1u32 as u32)), v724);
																									v885 = add_r(v590, mul_r(splat(4u32 as u32), v724));
																									{ let i = words1(v885); stj_u32(v808, splat(v738 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v875, v876, v877, v878, v879, v880) = (v723, v883, v725, v726, v727, v728);
																									break 'b154;
																								} else {
																									'b167: {
																										v890 = (v775 == 2u32);
																										if v890 {
																											'b173: {
																												v897 = (((base_on(&v808, (v169.wrapping_add(((v748.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v898 = (((base_on(&v808, (v798 as u64)) as u64)) as *const u32).read_unaligned();
																												v899 = (v897 == v898);
																												v900 = splat(if v899 { u32::MAX } else { 0 });
																												v901 = bic_r(v808, v900);
																												v902 = any(&v901);
																												if v902 {
																													v905 = i9c71bf1a184c7a09(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v901, v169, v170, v176, v897, v898);
																													v906 = bsl_r(v901, splat(if v905 { u32::MAX } else { 0 }), splat(if v899 { u32::MAX } else { 0 }));
																													v909 = v906;
																													break 'b173;
																												} else {
																													v909 = splat(if v899 { u32::MAX } else { 0 });
																													break 'b173;
																												}
																											}
																											v910 = bsl_r(v808, v909, v725);
																											v911 = (words1(v910)[first(&v808) & 15] != 0);
																											if v911 {
																												v914 = bsl_r(v808, add_r(v726, splat(1u32 as u32)), v726);
																												v916 = add_r(v592, mul_r(splat(4u32 as u32), v726));
																												{ let i = words1(v916); stj_u32(v808, splat(v738 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v875, v876, v877, v878, v879, v880) = (v723, v724, v910, v914, v727, v728);
																												break 'b154;
																											} else {
																												v892 = v910;
																												break 'b167;
																											}
																										} else {
																											v892 = v725;
																											break 'b167;
																										}
																									}
																									if v890 {
																										v923 = bsl_r(v808, add_r(v727, splat(1u32 as u32)), v727);
																										v925 = add_r(v592, mul_r(splat(4u32 as u32), v727));
																										{ let i = words1(v925); stj_u32(v808, splat(v738 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v875, v876, v877, v878, v879, v880) = (v723, v724, v892, v726, v923, v728);
																										break 'b154;
																									} else {
																										v931 = bsl_r(v808, add_r(v728, splat(1u32 as u32)), v728);
																										v933 = add_r(v594, mul_r(splat(4u32 as u32), v728));
																										{ let i = words1(v933); stj_u32(v808, splat(v738 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v875, v876, v877, v878, v879, v880) = (v723, v724, v892, v726, v727, v931);
																										break 'b154;
																									}
																								}
																							}
																						}
																						(v938, v939, v940, v941) = (v808, 0u32, splat(v748 as u32), v729);
																						'l159: loop {
																							'b172: {
																								v942 = any(&v938);
																								if v942 {
																									v948 = splat(if ((v939 < v747)) { u32::MAX } else { 0 });
																									v949 = and_r(v938, v948);
																									v950 = any(&v949);
																									if v950 {
																										'b182: {
																											v955 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v949, v940), 1);
																											v956 = add_r(v940, splat(4u32 as u32));
																											v959 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v949, v956), 1);
																											v960 = add_r(v940, splat(8u32 as u32));
																											v963 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v949, v960), 1);
																											v964 = add_r(v940, splat(12u32 as u32));
																											v967 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v949, v964), 1);
																											v968 = add_r(v940, splat(28u32 as u32));
																											v971 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v949, v968), 1);
																											v972 = cne_r(v955, splat(5u32 as u32));
																											v974 = and_r(v972, cne_r(v955, splat(7u32 as u32)));
																											v977 = and_r(v974, ceq_r(and_r(v967, splat(255u32 as u32)), splat(255u32 as u32)));
																											v979 = and_r(v977, cne_r(v971, splat(0u32 as u32)));
																											v980 = v979;
																											v981 = and_r(v949, v980);
																											v982 = any(&v981);
																											if v982 {
																												v986 = orr_r(v963, R(core::array::from_fn(|r| vshlq_u32(v971.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v987 = (words1(v959)[first(&v981) & 15] as u32);
																												v988 = (words1(v986)[first(&v981) & 15] as u32);
																												v989 = i6920af7e99f88e69(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v981, v169, v172, v174, v987, v988);
																												v990 = bsl_r(v981, splat(if v989 { u32::MAX } else { 0 }), v979);
																												v993 = v990;
																												break 'b182;
																											} else {
																												v993 = v979;
																												break 'b182;
																											}
																										}
																										v994 = v993;
																										v995 = and_r(v949, v994);
																										v997 = bsl_r(v995, add_r(v941, splat(1u32 as u32)), v941);
																										v1002 = bsl_r(v949, add_r(v940, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v963)))), v940);
																										v1003 = bic_r(v949, v156);
																										v1004 = any(&v1003);
																										if v1004 {
																											v1006 = v939.wrapping_add(1u32);
																											(v938, v939, v940, v941) = (v1003, v1006, v1002, v997);
																											continue 'l159;
																										} else {
																											(v944, v945) = (v1002, v997);
																											break 'b172;
																										}
																									} else {
																										(v944, v945) = (v940, v941);
																										break 'b172;
																									}
																								} else {
																									(v944, v945) = (v940, v941);
																									break 'b172;
																								}
																							}
																							if v700 {
																								v1009 = add_r(v944, splat(12u32 as u32));
																								v1011 = add64(splat64(v169 as u64), cat_w(v1009, R([vdupq_n_u32(0); 1])));
																								v1012 = ld_u32(base_on(&v808, 0u64.wrapping_add((v169 as u64))), ix_on(v808, v1009), 1);
																								{ let i = words1(v1009); stj_u32(v808, orr_r(v1012, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v784, v785, v786, v787, v788, v789, v790, v791, v792) = (v819, v828, v875, v876, v877, v878, v879, v880, v945);
																								break 'b138;
																							} else {
																								(v784, v785, v786, v787, v788, v789, v790, v791, v792) = (v819, v828, v875, v876, v877, v878, v879, v880, v945);
																								break 'b138;
																							}
																						}
																					}
																				} else {
																					(v784, v785, v786, v787, v788, v789, v790, v791, v792) = (v721, v722, v723, v724, v725, v726, v727, v728, v729);
																					break 'b138;
																				}
																			}
																			v793 = bic_r(v734, v156);
																			v794 = any(&v793);
																			if v794 {
																				v1017 = v718.wrapping_add(1u32);
																				(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729) = (v793, v1017, v774, v773, v784, v785, v786, v787, v788, v789, v790, v791, v792);
																				continue 'l111;
																			} else {
																				(v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713) = (v774, v773, v784, v785, v786, v787, v788, v789, v790, v791, v792);
																				break 'b112;
																			}
																		} else {
																			(v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713) = (v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729);
																			break 'b112;
																		}
																	} else {
																		(v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713) = (v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729);
																		break 'b112;
																	}
																}
															} else {
																(v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713) = (v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615);
																break 'b112;
															}
														}
														v714 = bic_r(v628, v156);
														v715 = any(&v714);
														if v715 {
															v1020 = v598.wrapping_add(1u32);
															(v597, v598, v599, v600, v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615) = (v714, v1020, v690, v691, v692, v693, v694, v695, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713);
															continue 'l77;
														} else {
															(v618, v619, v620, v621, v622, v623, v624) = (v713, v690, v706, v705, v693, v694, v695);
															break 'b88;
														}
													} else {
														(v618, v619, v620, v621, v622, v623, v624) = (v615, v599, v608, v607, v602, v603, v604);
														break 'b88;
													}
												} else {
													(v618, v619, v620, v621, v622, v623, v624) = (v615, v599, v608, v607, v602, v603, v604);
													break 'b88;
												}
											}
											if v158 {
												'b106: {
													(((v169.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v618)[last(&v157)] as u32));
													(((v169.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v619)[last(&v157)] as u32));
													(((v169.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v620)[last(&v157)] as u32));
													(((v169.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v416)[last(&v157)] as u32));
													(((v177 as u64)) as *mut u32).write_unaligned(v178);
													(((v169.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v417)[last(&v157)] as u32));
													(((v169.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v590)[last(&v157)] as u32));
													(((v169.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v418)[last(&v157)] as u32));
													(((v169.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v592)[last(&v157)] as u32));
													(((v169.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v157)] as u32));
													(((v169.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v594)[last(&v157)] as u32));
													(((v169.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v621)[last(&v157)] as u32));
													(((v169.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v419)[last(&v157)] as u32));
													v1049 = cne_r(v622, splat(0u32 as u32));
													v1050 = and_r(v157, v1049);
													v1051 = any(&v1050);
													if v1051 {
														(((v169.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v622)[last(&v1050)] as u32));
														(((v169.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v623)[last(&v1050)] as i32));
														(((v169.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v624)[last(&v1050)] as u32));
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v1062 = v119.wrapping_add(408u64);
												v1064 = (((v169.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1062 as u64)) as *mut u32).write_unaligned(v1064.wrapping_sub(320u32));
												v1068 = cne_r(v619, splat(0u32 as u32));
												v1069 = and_r(v157, v1068);
												v1070 = any(&v1069);
												if v1070 {
													v1072 = v119.wrapping_add(360u64);
													(((v1072 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v622))[last(&v1069)] as u32));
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
								}
							}
						}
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

/// `wv_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85f85f09ec7e2935(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a5), 1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v22 = add_r(a5, splat(4u32 as u32));
			v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v22), 1);
			v26 = i34d99c158cb7bd65(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1, a2, a3, a4, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v32 = add_r(a5, splat(8u32 as u32));
			v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v32), 1);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 1]));
			v37 = add_r(a5, splat(12u32 as u32));
			v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v37), 1);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85fae82afd91bfb6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	v1 = k;
	v10 = i39ef7115ff9a428c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<1, 2>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<1, 2>(v10);
	v14 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, splat(0u32 as u32), 4u32);
	v15 = lo::<1, 2>(v14);
	(v17, v18, v19) = (v1, 1u32, v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(splat(v18 as u32), v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = if1b54a2276343759(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, v12, splat(v18 as u32), 1u32, 2u32, add_r(sub_r(a3, v13), splat(v18 as u32)));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v37 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v26, v37, v34);
						continue 'l1;
					} else {
						v22 = v34;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86b0d2cdfa8ed658(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i0539233a941ede9b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_source_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i870783bb37a1e0d8(cx: Cx) {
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
	i9ac81209931d7b18(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i872216a27d00f737(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i875291720d28cdab(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v41: R<1>;
	let mut v56: bool;
	let mut v68: bool;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v96: u32;
	let mut v136: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v18 = 0i64;
	v19 = fla((cx.fp as u64).wrapping_add(6400), 352);
	v21 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
	v22 = fla((cx.fp as u64).wrapping_add(17664), 352);
	i7e2da3e234ea327c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, splat(a1 as u32), 0u32, v21);
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v3, 352);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v3, 352);
	v27 = icda24d8a36cc37a9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v19);
	(v29, v30, v31, v32, v33, v34, v35, v36) = (v3, v27, splat64(v18 as u64), v10, splat64(v18 as u64), splat64(v18 as u64), splat64(v18 as u64), splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v37 = any(&v29);
			if v37 {
				v45 = cne_r(v30, splat(4294967295u32 as u32));
				v46 = and_r(v29, v45);
				v47 = any(&v46);
				if v47 {
					(v52, v53, v54, v55) = (v46, 1u32, splat(if true { u32::MAX } else { 0 }), v31);
					'l7: loop {
						'b12: {
							v56 = any(&v52);
							if v56 {
								'b13: {
									v68 = (v53 < 4u32);
									if v68 {
										v71 = bsl_r(v52, v54, splat(if v68 { u32::MAX } else { 0 }));
										v74 = v71;
										break 'b13;
									} else {
										v74 = splat(if v68 { u32::MAX } else { 0 });
										break 'b13;
									}
								}
								v75 = v74;
								v76 = and_r(v52, v75);
								v77 = any(&v76);
								if v77 {
									v79 = i80f9e98e0e8fe780(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, a1, v30);
									v80 = fla((cx.fp as u64).wrapping_add(36608), 80);
									i31a1352caa5d387b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, v79);
									v82 = fla((cx.fp as u64).wrapping_add(48640), 80);
									cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
									v84 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v80, v30, splat(v53 as u32));
									v85 = bsl_w(v76, v84, v55);
									v89 = lda_u64(add64(a2, splat64((((v53 as u64)).wrapping_mul(8u64)) as u64)), v76);
									v91 = bsl_r(v76, eq64(v85, v89), v54);
									v92 = bic_r(v76, v32);
									v93 = any(&v92);
									if v93 {
										v96 = v53.wrapping_add(1u32);
										(v52, v53, v54, v55) = (v92, v96, v91, v85);
										continue 'l7;
									} else {
										(v58, v59) = (v91, v85);
										break 'b12;
									}
								} else {
									(v58, v59) = (v54, v55);
									break 'b12;
								}
							} else {
								(v58, v59) = (v54, v55);
								break 'b12;
							}
						}
						'b18: {
							v60 = bic_r(v46, v32);
							v62 = ceq_r(v58, R([vdupq_n_u32(0); 1]));
							v63 = and_r(v60, v62);
							v64 = bic_r(v60, v63);
							v65 = bic_r(v64, v32);
							v66 = any(&v65);
							if v66 {
								v99 = i80f9e98e0e8fe780(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								v100 = fla((cx.fp as u64).wrapping_add(36608), 80);
								i31a1352caa5d387b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v99);
								v102 = fla((cx.fp as u64).wrapping_add(48640), 80);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v104 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(4u32 as u32));
								v105 = bsl_w(v65, v104, v33);
								sta_u32(a3, v65, (lo::<1, 2>(v105)));
								v108 = add64(a3, splat64(4u64 as u64));
								v109 = i80f9e98e0e8fe780(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								i31a1352caa5d387b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v109);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v112 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(5u32 as u32));
								v113 = bsl_w(v65, v112, v34);
								sta_u32(v108, v65, (lo::<1, 2>(v113)));
								v116 = add64(a3, splat64(8u64 as u64));
								v117 = i80f9e98e0e8fe780(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								i31a1352caa5d387b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v117);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v120 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(6u32 as u32));
								v121 = bsl_w(v65, v120, v35);
								sta_u32(v116, v65, (lo::<1, 2>(v121)));
								v124 = bsl_r(v65, splat(if true { u32::MAX } else { 0 }), v36);
								v125 = orr_r(v32, v65);
								(v128, v129, v130, v131, v132) = (v125, v105, v113, v121, v124);
								break 'b18;
							} else {
								(v128, v129, v130, v131, v132) = (v32, v33, v34, v35, v36);
								break 'b18;
							}
						}
						v133 = bic_r(v46, v128);
						v134 = any(&v133);
						if v134 {
							v136 = icda24d8a36cc37a9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v133, v19);
							(v29, v30, v31, v32, v33, v34, v35, v36) = (v133, v136, v59, v128, v129, v130, v131, v132);
							continue 'l1;
						} else {
							(v39, v40) = (v128, v132);
							break 'b6;
						}
					}
				} else {
					(v39, v40) = (v32, v36);
					break 'b6;
				}
			} else {
				(v39, v40) = (v32, v36);
				break 'b6;
			}
		}
		v41 = bic_r(v3, v39);
		return bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v40);
	}
}

/// `atom_is`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i878d5461b79c4fa4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: i32;
	let mut v26: i32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: bool;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: bool;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: u32;
	let mut v72: bool;
	let mut v122: bool;
	let mut v125: bool;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v84: u8;
	let mut v85: u32;
	let mut v86: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: bool;
	let mut v78: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v115: bool;
	let mut v118: bool;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: u32;
	let mut v101: u32;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v16 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v20 = v16.wrapping_add(88u32);
		v23 = (((v20 & ((!0u32)))) as i32);
		v26 = (((v17.wrapping_add(((v20 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = (v23.wrapping_add(v26.wrapping_mul((1i64 as i32))) as u32);
		if ((a1 == 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v34 = ida0d9d663afe4310(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1.wrapping_sub(1u32));
			v36 = v34;
			break 'b3;
		}
	}
	'b6: {
		v37 = ida0d9d663afe4310(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
		v38 = (cx.fp as u64).wrapping_add(2304);
		(((v38 as u64)) as *mut u32).write_unaligned(v19);
		v40 = (cx.fp as u64).wrapping_add(2560);
		v41 = i2a740780a5f8552e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a2, v38, v40);
		v42 = (v41 != 0u32);
		if v42 {
			v57 = (v41 != 4294967295u32);
			v60 = v57;
			break 'b6;
		} else {
			v60 = v42;
			break 'b6;
		}
	}
	'b10: {
		if v60 {
			(v44, v45, v46, v47) = (v41, v36, v14, v8);
			'l9: loop {
				'b16: {
					if ((0u32 < v44)) {
						(v64, v65, v66, v67) = (v45, 0u32, v46, v47);
						'l15: loop {
							'b27: {
								'b22: {
									if ((v64 >= v37)) {
										break 'b22;
									} else {
										v84 = (((v17.wrapping_add(((v29.wrapping_add(v64) as u64))) as u64)) as *const u8).read_unaligned();
										v85 = (v84 as u32);
										v86 = (((v40 as u64)) as *const u32).read_unaligned();
										if ((v85 != ((v86.wrapping_shr(8u32.wrapping_mul(v65) as u32) & 255u32)))) {
											break 'b22;
										} else {
											(v94, v95) = (v67, v66);
											break 'b27;
										}
									}
								}
								v78 = orr_r(v67, v2);
								(v94, v95) = (v78, false);
								break 'b27;
							}
							v96 = bic_r(v2, v94);
							v97 = any(&v96);
							if v97 {
								v99 = v65.wrapping_add(1u32);
								v101 = if any(&v96) { v64.wrapping_add(1u32) } else { v64 };
								if v97 {
									if ((v99 < v44)) {
										(v64, v65, v66, v67) = (v101, v99, v95, v94);
										continue 'l15;
									} else {
										(v70, v71, v72) = (v94, v101, v95);
										break 'b16;
									}
								} else {
									(v70, v71, v72) = (v94, v101, v95);
									break 'b16;
								}
							} else {
								(v70, v71, v72) = (v94, v64, v95);
								break 'b16;
							}
						}
					} else {
						(v70, v71, v72) = (v47, v45, v46);
						break 'b16;
					}
				}
				v73 = bic_r(v2, v70);
				v74 = any(&v73);
				if v74 {
					'b28: {
						v109 = i2a740780a5f8552e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v73, a2, v38, v40);
						v110 = if any(&v73) { v109 } else { v44 };
						v111 = (v109 != 0u32);
						if v111 {
							v115 = if any(&v73) { ((v110 != 4294967295u32)) } else { v111 };
							v118 = v115;
							break 'b28;
						} else {
							v118 = v111;
							break 'b28;
						}
					}
					if v118 {
						(v44, v45, v46, v47) = (v110, v71, v72, v70);
						continue 'l9;
					} else {
						(v50, v51, v52, v53) = (v70, v110, v71, v72);
						break 'b10;
					}
				} else {
					(v50, v51, v52, v53) = (v70, v44, v71, v72);
					break 'b10;
				}
			}
		} else {
			(v50, v51, v52, v53) = (v8, v41, v36, v14);
			break 'b10;
		}
	}
	'b17: {
		v54 = bic_r(v2, v50);
		v55 = (v51 == 0u32);
		if v55 {
			v122 = (v52 == v37);
			v125 = v122;
			break 'b17;
		} else {
			v125 = v55;
			break 'b17;
		}
	}
	return (if any(&v54) { v125 } else { v53 });
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88720f9d1a2be716(cx: Cx) {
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
	i970401df4cecbbfc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i890667c3d3ab504e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v29: R<1>;
	'b3: {
		v1 = k;
		v15 = ne64(a4, splat64(0u64 as u64));
		v16 = and_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v20 = lda_u64(add64(a0, splat64(192u64 as u64)), v16);
			v22 = lda_u32(add64(a0, splat64(200u64 as u64)), v16);
			v23 = add_r(a5, a6);
			v25 = lda_u64(add64(a0, splat64(176u64 as u64)), v16);
			v29 = lda_u32(add64(v25, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v16);
			i2dce543c6b7ce72e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v16, v20, v22, a4, v23, a3, v29, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a6, splat(1u32 as u32));
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89298b486663546e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = i980aa7247856ac64(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = i7e04307194b12901(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}

/// `replace_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8958885e6e0521ea(cx: Cx) {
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
	ib3522d3fab24ba65(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8959e1e072dcf390(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v54 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v77 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v100 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v192 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8961f6c098dc817e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v41: R<1>;
	let mut v56: bool;
	let mut v68: bool;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v96: u32;
	let mut v136: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v18 = 0i64;
	v19 = fla((cx.fp as u64).wrapping_add(6400), 352);
	v21 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
	v22 = fla((cx.fp as u64).wrapping_add(17664), 352);
	i84f43b044f1c257b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, splat(a1 as u32), 0u32, v21);
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v3, 352);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v3, 352);
	v27 = icda24d8a36cc37a9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v19);
	(v29, v30, v31, v32, v33, v34, v35, v36) = (v3, v27, splat64(v18 as u64), v10, splat64(v18 as u64), splat64(v18 as u64), splat64(v18 as u64), splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v37 = any(&v29);
			if v37 {
				v45 = cne_r(v30, splat(4294967295u32 as u32));
				v46 = and_r(v29, v45);
				v47 = any(&v46);
				if v47 {
					(v52, v53, v54, v55) = (v46, 1u32, splat(if true { u32::MAX } else { 0 }), v31);
					'l7: loop {
						'b12: {
							v56 = any(&v52);
							if v56 {
								'b13: {
									v68 = (v53 < 4u32);
									if v68 {
										v71 = bsl_r(v52, v54, splat(if v68 { u32::MAX } else { 0 }));
										v74 = v71;
										break 'b13;
									} else {
										v74 = splat(if v68 { u32::MAX } else { 0 });
										break 'b13;
									}
								}
								v75 = v74;
								v76 = and_r(v52, v75);
								v77 = any(&v76);
								if v77 {
									v79 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, a1, v30);
									v80 = fla((cx.fp as u64).wrapping_add(36608), 80);
									idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, v79);
									v82 = fla((cx.fp as u64).wrapping_add(48640), 80);
									cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
									v84 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v80, v30, splat(v53 as u32));
									v85 = bsl_w(v76, v84, v55);
									v89 = lda_u64(add64(a2, splat64((((v53 as u64)).wrapping_mul(8u64)) as u64)), v76);
									v91 = bsl_r(v76, eq64(v85, v89), v54);
									v92 = bic_r(v76, v32);
									v93 = any(&v92);
									if v93 {
										v96 = v53.wrapping_add(1u32);
										(v52, v53, v54, v55) = (v92, v96, v91, v85);
										continue 'l7;
									} else {
										(v58, v59) = (v91, v85);
										break 'b12;
									}
								} else {
									(v58, v59) = (v54, v55);
									break 'b12;
								}
							} else {
								(v58, v59) = (v54, v55);
								break 'b12;
							}
						}
						'b18: {
							v60 = bic_r(v46, v32);
							v62 = ceq_r(v58, R([vdupq_n_u32(0); 1]));
							v63 = and_r(v60, v62);
							v64 = bic_r(v60, v63);
							v65 = bic_r(v64, v32);
							v66 = any(&v65);
							if v66 {
								v99 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								v100 = fla((cx.fp as u64).wrapping_add(36608), 80);
								idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v99);
								v102 = fla((cx.fp as u64).wrapping_add(48640), 80);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v104 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(4u32 as u32));
								v105 = bsl_w(v65, v104, v33);
								sta_u32(a3, v65, (lo::<1, 2>(v105)));
								v108 = add64(a3, splat64(4u64 as u64));
								v109 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v109);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v112 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(5u32 as u32));
								v113 = bsl_w(v65, v112, v34);
								sta_u32(v108, v65, (lo::<1, 2>(v113)));
								v116 = add64(a3, splat64(8u64 as u64));
								v117 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v117);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v120 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(6u32 as u32));
								v121 = bsl_w(v65, v120, v35);
								sta_u32(v116, v65, (lo::<1, 2>(v121)));
								v124 = bsl_r(v65, splat(if true { u32::MAX } else { 0 }), v36);
								v125 = orr_r(v32, v65);
								(v128, v129, v130, v131, v132) = (v125, v105, v113, v121, v124);
								break 'b18;
							} else {
								(v128, v129, v130, v131, v132) = (v32, v33, v34, v35, v36);
								break 'b18;
							}
						}
						v133 = bic_r(v46, v128);
						v134 = any(&v133);
						if v134 {
							v136 = icda24d8a36cc37a9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v133, v19);
							(v29, v30, v31, v32, v33, v34, v35, v36) = (v133, v136, v59, v128, v129, v130, v131, v132);
							continue 'l1;
						} else {
							(v39, v40) = (v128, v132);
							break 'b6;
						}
					}
				} else {
					(v39, v40) = (v32, v36);
					break 'b6;
				}
			} else {
				(v39, v40) = (v32, v36);
				break 'b6;
			}
		}
		v41 = bic_r(v3, v39);
		return bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v40);
	}
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i899f35da24ad11b5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = ife0e2a9c94fe7e8f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a635e7038b9e55b(cx: Cx, k: R<1>, a0: u64, a1: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla((cx.fp as u64).wrapping_add(2816), 8);
		zrob((cx.fp as u64).wrapping_add(2816), &v1, 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v15 as u32), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v27 = fla((cx.fp as u64).wrapping_add(2820), 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v17 as u32), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = ia434f87976fb02a7(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, a1);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v40, v43, |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v45 = fla((cx.fp as u64).wrapping_add(3584), 8);
						cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v40, 8);
						v49 = v40;
						break 'b8;
					} else {
						v49 = v9;
						break 'b8;
					}
				}
				v50 = bic_r(v1, v49);
				v51 = any(&v50);
				if v51 {
					v53 = i31f97a7d68c6d0f3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 4u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(splat(v15 as u32), (lo::<1, 2>(v53))), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v58 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
					v59 = i31f97a7d68c6d0f3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 2u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(v58, (lo::<1, 2>(v59))), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v64 = fla((cx.fp as u64).wrapping_add(3584), 8);
					cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v50, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v31 = fla((cx.fp as u64).wrapping_add(3584), 8);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v1, 8);
	return ;
}

