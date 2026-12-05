//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe fn i95161c281f6c0a2d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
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
	let mut v122: R<2>;
	let mut v127: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v150: R<2>;
	let mut v146: u32;
	let mut v148: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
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
	let mut v181: R<2>;
	let mut v182: u32;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v256: R<2>;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v193: u32;
	let mut v196: u32;
	let mut v200: u32;
	let mut v204: u32;
	let mut v205: bool;
	let mut v260: bool;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v316: R<2>;
	let mut v317: u32;
	let mut v318: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v269: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v275: bool;
	let mut v319: bool;
	let mut v221: u32;
	let mut v225: u32;
	let mut v226: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v280: u32;
	let mut v285: u32;
	let mut v289: u32;
	let mut v290: R<2>;
	let mut v291: u32;
	let mut v292: bool;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v369: R<2>;
	let mut v370: u32;
	let mut v246: bool;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v235: u64;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v241: u32;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v328: u32;
	let mut v332: u32;
	let mut v333: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v339: u32;
	let mut v341: bool;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v371: bool;
	let mut v251: R<2>;
	let mut v253: u32;
	let mut v305: u32;
	let mut v346: bool;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v404: R<2>;
	let mut v405: u32;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v380: u32;
	let mut v384: u32;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v414: bool;
	let mut v313: u32;
	let mut v357: u64;
	let mut v358: u32;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v429: u32;
	let mut v432: u32;
	let mut v436: u32;
	let mut v440: u32;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v366: u32;
	let mut v401: u32;
	let mut v449: bool;
	let mut v463: R<2>;
	let mut v464: u32;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v590: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v597: R<2>;
	let mut v598: u32;
	let mut v599: R<2>;
	let mut v600: R<4>;
	let mut v601: R<4>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v473: bool;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v616: bool;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v586: u32;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v486: u32;
	let mut v490: u32;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v505: u32;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: u32;
	let mut v633: u32;
	let mut v636: u32;
	let mut v640: u32;
	let mut v644: u32;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v652: R<2>;
	let mut v653: u64;
	let mut v654: u32;
	let mut v655: u64;
	let mut v657: u32;
	let mut v658: u64;
	let mut v660: u64;
	let mut v662: i64;
	let mut v663: R<4>;
	let mut v665: i32;
	let mut v666: u32;
	let mut v668: u32;
	let mut v671: i64;
	let mut v672: R<4>;
	let mut v674: u32;
	let mut v675: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<4>;
	let mut v692: R<4>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1051: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v700: bool;
	let mut v717: R<2>;
	let mut v718: u32;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v1062: u64;
	let mut v1064: u32;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1070: bool;
	let mut v583: u32;
	let mut v535: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v730: bool;
	let mut v714: R<2>;
	let mut v715: bool;
	let mut v1072: u64;
	let mut v546: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: bool;
	let mut v1020: u32;
	let mut v560: u32;
	let mut v564: u32;
	let mut v565: bool;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: bool;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v738: u32;
	let mut v743: u32;
	let mut v747: u32;
	let mut v748: u32;
	let mut v752: u32;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v767: u32;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: u32;
	let mut v571: bool;
	let mut v572: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v580: R<2>;
	let mut v793: R<2>;
	let mut v794: bool;
	let mut v798: u64;
	let mut v799: u32;
	let mut v802: R<2>;
	let mut v803: u32;
	let mut v804: R<2>;
	let mut v1017: u32;
	let mut v805: bool;
	let mut v830: bool;
	let mut v807: R<2>;
	let mut v834: R<2>;
	let mut v837: R<2>;
	let mut v808: R<2>;
	let mut v813: R<2>;
	let mut v814: bool;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v819: R<2>;
	let mut v822: u64;
	let mut v823: u32;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: u32;
	let mut v828: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: bool;
	let mut v866: R<2>;
	let mut v868: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v842: bool;
	let mut v938: R<2>;
	let mut v939: u32;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v883: R<2>;
	let mut v885: R<2>;
	let mut v890: bool;
	let mut v850: u32;
	let mut v852: R<2>;
	let mut v855: R<2>;
	let mut v942: bool;
	let mut v897: u32;
	let mut v898: u32;
	let mut v899: bool;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: bool;
	let mut v892: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: bool;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: bool;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v905: bool;
	let mut v906: R<2>;
	let mut v909: R<2>;
	let mut v862: u32;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v974: R<2>;
	let mut v977: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: bool;
	let mut v910: R<2>;
	let mut v911: bool;
	let mut v923: R<2>;
	let mut v925: R<2>;
	let mut v931: R<2>;
	let mut v933: R<2>;
	let mut v986: R<2>;
	let mut v987: u32;
	let mut v988: u32;
	let mut v989: bool;
	let mut v990: R<2>;
	let mut v993: R<2>;
	let mut v1009: R<2>;
	let mut v1011: R<4>;
	let mut v1012: R<2>;
	let mut v914: R<2>;
	let mut v916: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v997: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: bool;
	let mut v1006: u32;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 2]);
	v71 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64).wrapping_add(7936);
	v95 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v122 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(8u32) as u32), a28);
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
				ib62032ab51178294(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v164 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v164 as u64) as *const u8, (v162 as u64) as *mut u8, 208);
				core::ptr::copy((v162 as u64) as *const u8, (v161 as u64) as *mut u8, 208);
				v168 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v168);
				v170 = i3219c070ebf3cab8(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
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
												v246 = ia300525d37735e87(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v228, v169, v221);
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
								v241 = (words2(v240)[first(&v188) & 7] as u32);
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
											v292 = i6a927ada613c5842(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v264, v169, v170, v176, v291, v291);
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
												v346 = i372c01bbb4c02327(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v323, v169, v170, v176, v317);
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
														v449 = i86776bff44285cd2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v445, v169, v170, v176, v405);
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
																			v513 = (words2(v512)[first(&v477) & 7] as u32);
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
																						v571 = i6a927ada613c5842(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v567, v169, v170, v176, v560, v564);
																						v572 = bsl_r(v567, splat(if v571 { u32::MAX } else { 0 }), splat(if v565 { u32::MAX } else { 0 }));
																						v575 = v572;
																						break 'b132;
																					} else {
																						v575 = splat(if v565 { u32::MAX } else { 0 });
																						break 'b132;
																					}
																				}
																				v576 = bsl_r(v477, v575, v471);
																				v577 = (words2(v576)[first(&v477) & 7] != 0);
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
																v657 = ib006978c119f801b(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v647, v655, v654, v598);
																v658 = (cx.fp as u64).wrapping_add(51968);
																ia6d1b9b8945733ef(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v647, v655, v657);
																v660 = (cx.fp as u64).wrapping_add(64000);
																core::ptr::copy((v660 as u64) as *const u8, (v658 as u64) as *mut u8, 80);
																v662 = ic6243a023465a9f7(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v647, v658, v598, 0u32);
																v663 = bsl_w(v647, splat64(v662 as u64), v600);
																v665 = (words2((lo::<2, 4>(v663)))[first(&v647) & 7] as i32);
																v666 = (((v653 as u64)) as *const u32).read_unaligned();
																core::ptr::copy((v94 as u64) as *const u8, (v655 as u64) as *mut u8, 176);
																v668 = ib006978c119f801b(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v647, v655, v666, v598);
																ia6d1b9b8945733ef(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v647, v655, v668);
																core::ptr::copy((v660 as u64) as *const u8, (v658 as u64) as *mut u8, 80);
																v671 = ic6243a023465a9f7(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v647, v658, v598, 1u32);
																v672 = bsl_w(v647, splat64(v671 as u64), v601);
																v674 = (words2((lo::<2, 4>(v672)))[first(&v647) & 7] as u32);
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
																v700 = i86776bff44285cd2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v697, v169, v170, v176, v598);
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
																					v775 = (words2(v774)[first(&v734) & 7] as u32);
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
																							if any(&v808) { (((v169.wrapping_add(((v743.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v807)[last(&v808)] as u32)); }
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
																								{ let i = words2(v868); stj_u32(v808, splat(v738 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v875, v876, v877, v878, v879, v880) = (v866, v724, v725, v726, v727, v728);
																								break 'b154;
																							} else {
																								if ((v775 == 1u32)) {
																									v883 = bsl_r(v808, add_r(v724, splat(1u32 as u32)), v724);
																									v885 = add_r(v590, mul_r(splat(4u32 as u32), v724));
																									{ let i = words2(v885); stj_u32(v808, splat(v738 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																													v905 = i6a927ada613c5842(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v901, v169, v170, v176, v897, v898);
																													v906 = bsl_r(v901, splat(if v905 { u32::MAX } else { 0 }), splat(if v899 { u32::MAX } else { 0 }));
																													v909 = v906;
																													break 'b173;
																												} else {
																													v909 = splat(if v899 { u32::MAX } else { 0 });
																													break 'b173;
																												}
																											}
																											v910 = bsl_r(v808, v909, v725);
																											v911 = (words2(v910)[first(&v808) & 7] != 0);
																											if v911 {
																												v914 = bsl_r(v808, add_r(v726, splat(1u32 as u32)), v726);
																												v916 = add_r(v592, mul_r(splat(4u32 as u32), v726));
																												{ let i = words2(v916); stj_u32(v808, splat(v738 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																										{ let i = words2(v925); stj_u32(v808, splat(v738 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v875, v876, v877, v878, v879, v880) = (v723, v724, v892, v726, v923, v728);
																										break 'b154;
																									} else {
																										v931 = bsl_r(v808, add_r(v728, splat(1u32 as u32)), v728);
																										v933 = add_r(v594, mul_r(splat(4u32 as u32), v728));
																										{ let i = words2(v933); stj_u32(v808, splat(v738 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																												v987 = (words2(v959)[first(&v981) & 7] as u32);
																												v988 = (words2(v986)[first(&v981) & 7] as u32);
																												v989 = if6a999c265662f2d(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v981, v169, v172, v174, v987, v988);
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
																								v1011 = add64(splat64(v169 as u64), cat_w(v1009, R([vdupq_n_u32(0); 2])));
																								v1012 = ld_u32(base_on(&v808, 0u64.wrapping_add((v169 as u64))), ix_on(v808, v1009), 1);
																								{ let i = words2(v1009); stj_u32(v808, orr_r(v1012, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													(((v169.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v618)[last(&v157)] as u32));
													(((v169.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v619)[last(&v157)] as u32));
													(((v169.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v620)[last(&v157)] as u32));
													(((v169.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v416)[last(&v157)] as u32));
													(((v177 as u64)) as *mut u32).write_unaligned(v178);
													(((v169.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v417)[last(&v157)] as u32));
													(((v169.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v590)[last(&v157)] as u32));
													(((v169.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v157)] as u32));
													(((v169.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v592)[last(&v157)] as u32));
													(((v169.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v157)] as u32));
													(((v169.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v594)[last(&v157)] as u32));
													(((v169.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v621)[last(&v157)] as u32));
													(((v169.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v419)[last(&v157)] as u32));
													v1049 = cne_r(v622, splat(0u32 as u32));
													v1050 = and_r(v157, v1049);
													v1051 = any(&v1050);
													if v1051 {
														(((v169.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v622)[last(&v1050)] as u32));
														(((v169.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v623)[last(&v1050)] as i32));
														(((v169.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v624)[last(&v1050)] as u32));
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
													(((v1072 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v622))[last(&v1069)] as u32));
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

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn i951695fbf460dc20(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	v8 = (a2 ^ a3);
	v9 = (v8 as u32);
	v11 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = v11.wrapping_shl(16u32 as u32);
	v14 = (v12 | v11.wrapping_shr(16u32 as u32));
	v15 = v9.wrapping_shl(16u32 as u32);
	v17 = (v15 | v9.wrapping_shr(16u32 as u32));
	v18 = (v9 ^ v14);
	v20 = v18.wrapping_mul(((18446744072069020081u64 as u32)));
	v21 = (v11 ^ v17);
	v23 = v21.wrapping_mul(((18446744071661406839u64 as u32)));
	v25 = (v20 ^ v20.wrapping_shr(15u32 as u32));
	v27 = (v23 ^ v23.wrapping_shr(13u32 as u32));
	v29 = (v25 ^ v27.wrapping_shr(16u32 as u32));
	v31 = (v27 ^ v25.wrapping_shr(16u32 as u32));
	v32 = (v29 as u64);
	return (((((v31 as u64)).wrapping_shl(32u64 as u32)) | v32));
}

/// `house_hash_items_inner`, called.
pub(super) unsafe fn i95219479497fe504(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = i4708ef3adaf0928f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_count_items`'s chunk of every lane.
pub(super) unsafe fn i9526374ea5e2f19d(cx: Cx) {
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
	ia3c44f6283aa69cb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_write_items_inner`, called.
pub(super) unsafe fn i9592c0254e124b20(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: R<4>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v158: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 7] as u64);
				v67 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v75, v76, v77, v78) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v58, v118, v76);
								v120 = (words2(v119)[first(&v58) & 7] != 0);
								v122 = bsl_r(v58, splat(if ((!v120)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v122, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v76);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v127 = v85.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v108);
							if v110 {
								v138 = a1.wrapping_add((((v75.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v109, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = (l64(v139)[first(&v109) & 7] as u64);
								v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v143, v142);
								v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v109, splat(v146 as u32), v77);
								v148 = v146;
								v149 = bsl_r(v109, splat(v148 as u32), v78);
								(v152, v153) = (v149, v147);
								break 'b25;
							} else {
								(v152, v153) = (v78, v77);
								break 'b25;
							}
						}
						v154 = bsl_r(v133, splat(0u32 as u32), v152);
						v155 = (words2(v154)[first(&v58) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v85, a3, v155);
						if v59 {
							v158 = v75.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									(v75, v76, v77, v78) = (v158, v107, v153, v154);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_rhead`, called.
pub(super) unsafe fn i95bfbdf75a93cfd7(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v16 = add64(a0, splat64(184u64 as u64));
		v17 = lda_u64(v16, v0);
		v18 = mul_r(splat(8u32 as u32), a1);
		v24 = lda_u32(add64(v17, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(v16, v27);
			v36 = lda_u32(add64(v30, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v27);
			(v39, v40) = (v27, v36);
			break 'b3;
		} else {
			(v39, v40) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b9: {
				v44 = add64(a0, splat64(208u64 as u64));
				v45 = fla((cx.fp as u64).wrapping_add(9728), 48);
				cpy(at((cx.fp as u64).wrapping_add(9728), iota(0), 48), l64(v44), &v41, 48);
				v47 = fla((cx.fp as u64).wrapping_add(9760), 48);
				v48 = ld_u32(((cx.fp as u64).wrapping_add(9760)) as *const u8, iota(0), 48);
				v49 = cle_r(v48, splat(1u32 as u32));
				v50 = v49;
				v51 = bic_r(v41, v50);
				v52 = fla((cx.fp as u64).wrapping_add(9764), 48);
				v53 = ld_u32(((cx.fp as u64).wrapping_add(9764)) as *const u8, iota(0), 48);
				v57 = ceq_r(orr_r(v49, ceq_r(v53, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
				v58 = and_r(v41, v57);
				v59 = any(&v58);
				if v59 {
					v64 = lda_u64(v16, v58);
					v70 = lda_u32(add64(v64, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v58);
					v71 = bsl_r(v58, v70, v40);
					v72 = orr_r(v39, v58);
					(v75, v76) = (v72, v71);
					break 'b9;
				} else {
					(v75, v76) = (v39, v40);
					break 'b9;
				}
			}
			v77 = bic_r(v41, v75);
			v78 = any(&v77);
			if v78 {
				v80 = lda_u64(v16, v77);
				v81 = i1675057d9341a8f1(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v77, v80, a1, a2, a3);
				v82 = bsl_r(v77, v81, v76);
				v62 = v82;
				break 'b8;
			} else {
				v62 = v76;
				break 'b8;
			}
		} else {
			v62 = v40;
			break 'b8;
		}
	}
	return v62;
}

/// `atom_hash`, called.
pub(super) unsafe fn i95d1077fb7232906(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v93: R<4>;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v82: u32;
	let mut v84: R<2>;
	v2 = k;
	v7 = 0u32;
	v13 = fla((cx.fp as u64).wrapping_add(1280), 4);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v15, |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v7 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((cx.fp as u64).wrapping_add(1536), 4);
				v32 = i0fdf96ed9f038692(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, v13, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, 0u32, v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(splat(v45 as u32), v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1536)) as *const u32).add(4 * r))));
									v58 = 8u32.wrapping_mul(v45);
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((v58 as u32) % 32) as i32))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 2]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 2]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v82 = v45.wrapping_add(1u32);
									v84 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v82, v84, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v87 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v88 = bsl_w(v28, v87, v22);
				v91 = v88;
				break 'b12;
			} else {
				v91 = v22;
				break 'b12;
			}
		}
		v93 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v91, cat_w(v20, R([vdupq_n_u32(0); 2])));
		return v93;
	}
}

/// `sk_labels_begin`, called.
pub(super) unsafe fn i963fe1ad0335c370(cx: Cx, k: R<2>, a0: u64) {
	let mut v5: R<2>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

/// `wave_retract_scan_items_inner`, called.
pub(super) unsafe fn i9640c0848c46ec58(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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

/// `semi_change_header`'s chunk of every lane.
pub(super) unsafe fn i967b5e6ecf0386af(cx: Cx) {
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
	ie04f4b9c48938ffa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_first`, called.
pub(super) unsafe fn i9691508bad063aeb(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(32u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = ied46d479c2b36bfb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `merge_header_inner`, called.
pub(super) unsafe fn i96c7b244a972966c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			ibca5d2225b8f8e18(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(8u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `blob_find`, called.
pub(super) unsafe fn i972b85acbd4fe633(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v41: R<2>;
	let mut v56: bool;
	let mut v68: bool;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v96: u32;
	let mut v136: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	v18 = 0i64;
	v19 = fla((cx.fp as u64).wrapping_add(6400), 352);
	v21 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
	v22 = fla((cx.fp as u64).wrapping_add(17664), 352);
	i5dc15f3a55212f5b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, splat(a1 as u32), 0u32, v21);
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v3, 352);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v3, 352);
	v27 = i5013d53410cd66ac(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v19);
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
									v79 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, a1, v30);
									v80 = fla((cx.fp as u64).wrapping_add(36608), 80);
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, v79);
									v82 = fla((cx.fp as u64).wrapping_add(48640), 80);
									cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
									v84 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v80, v30, splat(v53 as u32));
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
							v62 = ceq_r(v58, R([vdupq_n_u32(0); 2]));
							v63 = and_r(v60, v62);
							v64 = bic_r(v60, v63);
							v65 = bic_r(v64, v32);
							v66 = any(&v65);
							if v66 {
								v99 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								v100 = fla((cx.fp as u64).wrapping_add(36608), 80);
								i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v99);
								v102 = fla((cx.fp as u64).wrapping_add(48640), 80);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v104 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(4u32 as u32));
								v105 = bsl_w(v65, v104, v33);
								sta_u32(a3, v65, (lo::<2, 4>(v105)));
								v108 = add64(a3, splat64(4u64 as u64));
								v109 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v109);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v112 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(5u32 as u32));
								v113 = bsl_w(v65, v112, v34);
								sta_u32(v108, v65, (lo::<2, 4>(v113)));
								v116 = add64(a3, splat64(8u64 as u64));
								v117 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v117);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v120 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(6u32 as u32));
								v121 = bsl_w(v65, v120, v35);
								sta_u32(v116, v65, (lo::<2, 4>(v121)));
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
							v136 = i5013d53410cd66ac(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v133, v19);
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

/// `i128_max`, called.
pub(super) unsafe fn i974c0c5897beef13(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v5: i64;
	let mut v7: i64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: bool;
	let mut v15: bool;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: i64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v5 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v7 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (v5 < v7);
		if v10 {
			v15 = v10;
			break 'b3;
		} else {
			v13 = (v5 == v7);
			if v13 {
				v18 = (v8 < v9);
				v15 = v18;
				break 'b3;
			} else {
				v15 = v13;
				break 'b3;
			}
		}
	}
	'b8: {
		v16 = (cx.fp as u64).wrapping_add(3328);
		if v15 {
			v23 = v9;
			break 'b8;
		} else {
			v23 = v8;
			break 'b8;
		}
	}
	'b11: {
		(((v16 as u64)) as *mut u64).write_unaligned(v23);
		v25 = (cx.fp as u64).wrapping_add(3336);
		if v15 {
			v29 = v7;
			break 'b11;
		} else {
			v29 = v5;
			break 'b11;
		}
	}
	(((v25 as u64)) as *mut i64).write_unaligned(v29);
	v31 = (cx.fp as u64).wrapping_add(4096);
	core::ptr::copy((v16 as u64) as *const u8, (v31 as u64) as *mut u8, 16);
	v33 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::copy((v31 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `layer_end`, called.
pub(super) unsafe fn i9754e98644a409e8(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v6: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = id59c7ae05c93466d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `merge_passes_more`, called.
pub(super) unsafe fn i97c4c2280c25d749(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v44: bool;
	let mut v36: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v42: bool;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		if820f6151bd697bf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v13 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v27);
		v29 = (((v16 as u64)) as *const u64).read_unaligned();
		v30 = (((v20 as u64)) as *const u32).read_unaligned();
		v31 = v29.wrapping_add(12u64);
		v32 = (((v31 as u64)) as *const u32).read_unaligned();
		if ((v32 >= v30)) {
			v44 = false;
			break 'b3;
		} else {
			v36 = 16u32.wrapping_mul(v32);
			(((v31 as u64)) as *mut u32).write_unaligned(v36);
			v38 = v29.wrapping_add(16u64);
			v39 = (((v38 as u64)) as *const u32).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v39 ^ 1u32)));
			v42 = (v36 < v30);
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `consolidate_rowsout`'s chunk of every lane.
pub(super) unsafe fn i9850e40eadbfd6ff(cx: Cx) {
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
	i6b404fa5cce9eb18(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `chains_names_items`'s chunk of every lane.
pub(super) unsafe fn i9895c7e638d4cb5f(cx: Cx) {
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
	ie3a3b48fb7507240(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

