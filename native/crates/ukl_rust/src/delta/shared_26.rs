//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe fn i6fd470aabb4017d9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: u32;
	let mut v70: bool;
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
	let mut v163: u64;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v181: u32;
	let mut v182: R<2>;
	let mut v184: u32;
	let mut v187: u32;
	let mut v191: u32;
	let mut v195: u32;
	let mut v219: R<2>;
	let mut v243: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v211: u32;
	let mut v215: u32;
	let mut v216: bool;
	let mut v222: u64;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v247: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v231: bool;
	let mut v232: R<2>;
	let mut v235: u32;
	let mut v263: u32;
	let mut v268: u32;
	let mut v272: u32;
	let mut v273: R<2>;
	let mut v274: u32;
	let mut v275: bool;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v296: u32;
	let mut v297: R<2>;
	let mut v280: u32;
	let mut v299: u32;
	let mut v303: u32;
	let mut v304: bool;
	let mut v288: u32;
	let mut v316: u32;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v344: u32;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v346: u32;
	let mut v350: u32;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v325: bool;
	let mut v375: R<2>;
	let mut v376: u32;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v330: u64;
	let mut v331: u32;
	let mut v386: u32;
	let mut v389: u32;
	let mut v393: u32;
	let mut v397: u32;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v336: u32;
	let mut v367: u32;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v425: bool;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v427: bool;
	let mut v575: R<2>;
	let mut v576: u32;
	let mut v577: R<2>;
	let mut v578: R<4>;
	let mut v579: R<4>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v559: u32;
	let mut v595: u32;
	let mut v598: u32;
	let mut v602: u32;
	let mut v606: u32;
	let mut v1064: R<2>;
	let mut v1065: R<2>;
	let mut v1066: bool;
	let mut v430: R<2>;
	let mut v431: u32;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v645: R<2>;
	let mut v646: u64;
	let mut v648: u32;
	let mut v649: u64;
	let mut v651: u64;
	let mut v653: i64;
	let mut v654: R<4>;
	let mut v656: i32;
	let mut v658: u32;
	let mut v661: i64;
	let mut v662: R<4>;
	let mut v664: u32;
	let mut v665: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v624: R<2>;
	let mut v625: R<4>;
	let mut v626: R<4>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v678: bool;
	let mut v445: u32;
	let mut v449: u32;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v680: bool;
	let mut v1077: u64;
	let mut v1079: u32;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: bool;
	let mut v457: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v1030: u32;
	let mut v1087: u64;
	let mut v464: R<2>;
	let mut v469: u32;
	let mut v683: R<2>;
	let mut v684: u32;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v480: R<2>;
	let mut v483: R<2>;
	let mut v472: R<2>;
	let mut v476: R<2>;
	let mut v474: R<2>;
	let mut v696: u32;
	let mut v701: u32;
	let mut v705: u32;
	let mut v706: u32;
	let mut v710: u32;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v477: R<2>;
	let mut v718: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v725: R<2>;
	let mut v730: u32;
	let mut v527: u32;
	let mut v531: u32;
	let mut v532: bool;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v741: R<2>;
	let mut v744: R<2>;
	let mut v733: R<2>;
	let mut v737: R<2>;
	let mut v735: R<2>;
	let mut v546: R<2>;
	let mut v543: bool;
	let mut v544: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v551: u32;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: bool;
	let mut v738: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v549: R<2>;
	let mut v753: u64;
	let mut v754: u32;
	let mut v769: R<2>;
	let mut v770: u32;
	let mut v771: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v772: bool;
	let mut v766: R<2>;
	let mut v767: bool;
	let mut v801: bool;
	let mut v774: R<2>;
	let mut v1022: u32;
	let mut v805: R<2>;
	let mut v808: R<2>;
	let mut v775: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v786: R<2>;
	let mut v789: u64;
	let mut v790: u32;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: u32;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: bool;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: bool;
	let mut v836: R<2>;
	let mut v838: R<2>;
	let mut v844: R<2>;
	let mut v845: bool;
	let mut v821: u32;
	let mut v828: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v825: R<2>;
	let mut v829: R<2>;
	let mut v830: bool;
	let mut v862: R<2>;
	let mut v864: R<2>;
	let mut v870: R<2>;
	let mut v859: bool;
	let mut v832: u32;
	let mut v871: bool;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: u32;
	let mut v978: R<2>;
	let mut v882: u32;
	let mut v883: u32;
	let mut v884: bool;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v966: R<2>;
	let mut v969: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: bool;
	let mut v1014: R<2>;
	let mut v1016: R<4>;
	let mut v1017: R<2>;
	let mut v898: R<2>;
	let mut v895: bool;
	let mut v896: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: bool;
	let mut v986: R<2>;
	let mut v987: u32;
	let mut v988: u32;
	let mut v989: bool;
	let mut v990: R<2>;
	let mut v993: R<2>;
	let mut v899: R<2>;
	let mut v900: bool;
	let mut v901: R<2>;
	let mut v904: R<2>;
	let mut v906: R<2>;
	let mut v912: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v997: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: bool;
	let mut v913: bool;
	let mut v1006: u32;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: bool;
	let mut v921: R<2>;
	let mut v923: R<2>;
	let mut v929: R<2>;
	let mut v930: bool;
	let mut v933: R<2>;
	let mut v935: R<2>;
	v28 = k;
	v58 = 0u32;
	v70 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64).wrapping_add(7936);
	v95 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				'b17: {
					v161 = (cx.fp as u64).wrapping_add(26624);
					ia7541537e6d8d2b8(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
					v163 = (cx.fp as u64).wrapping_add(59904);
					core::ptr::copy((v163 as u64) as *const u8, (v161 as u64) as *mut u8, 208);
					v166 = (((v161.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v168 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v168);
					v170 = i06ff92b2f59647ec(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
					v172 = (((v169.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
					v174 = (((v169.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
					v176 = (((v169.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v177 = v169.wrapping_add(504u64);
					v178 = (((v177 as u64)) as *const u32).read_unaligned();
					if v158 {
						if ((0u32 < v170)) {
							(v181, v182) = (0u32, splat(v58 as u32));
							'l18: loop {
								'b28: {
									v184 = 1200u32.wrapping_add(16u32.wrapping_mul(v181));
									v187 = (((v169.wrapping_add(((v184 as u64))) as u64)) as *const u32).read_unaligned();
									v191 = (((v169.wrapping_add(((v184.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v195 = (((v169.wrapping_add(((v184.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v195 == 0u32)) {
										if ((v191 > 0u32)) {
											v211 = (((v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v187)) as u64))) as u64)) as *const u32).read_unaligned();
											v215 = (((v169.wrapping_add(((v211.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v216 = (v215 != 0u32);
											if v216 {
												v231 = ia300525d37735e87(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v169, v211);
												v232 = bsl_r(v157, splat(if v231 { u32::MAX } else { 0 }), splat(if v216 { u32::MAX } else { 0 }));
												v219 = v232;
												break 'b28;
											} else {
												v219 = splat(if v216 { u32::MAX } else { 0 });
												break 'b28;
											}
										} else {
											v219 = splat(if false { u32::MAX } else { 0 });
											break 'b28;
										}
									} else {
										v219 = splat(if false { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v222 = v169.wrapping_add(((v184.wrapping_add(8u32) as u64)));
								v223 = v219;
								v224 = and_r(v157, v223);
								v225 = bic_r(v157, v223);
								v227 = bsl_r(v225, splat(0u32 as u32), bsl_r(v224, splat(1u32 as u32), v182));
								v228 = (words2(v227)[first(&v157) & 7] as u32);
								(((v222 as u64)) as *mut u32).write_unaligned(v228);
								if v158 {
									v235 = v181.wrapping_add(1u32);
									if v158 {
										if ((v235 < v170)) {
											(v181, v182) = (v235, v227);
											continue 'l18;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				'b25: {
					if v158 {
						if ((0u32 < v170)) {
							(v243, v244, v245) = (0u32, splat(v58 as u32), splat(if v70 { u32::MAX } else { 0 }));
							'l29: loop {
								'b45: {
									v247 = 1200u32.wrapping_add(16u32.wrapping_mul(v243));
									v250 = v169.wrapping_add(((v247.wrapping_add(8u32) as u64)));
									v251 = (((v250 as u64)) as *const u32).read_unaligned();
									if ((((v251 & 1u32)) != 0u32)) {
										v263 = (((v169.wrapping_add(((v247 as u64))) as u64)) as *const u32).read_unaligned();
										v268 = (((v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v263)) as u64))) as u64)) as *const u32).read_unaligned();
										v272 = (((v169.wrapping_add(((v268.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v273 = bsl_r(v157, splat(v272 as u32), v244);
										v274 = v272;
										v275 = i6a927ada613c5842(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v157, v169, v170, v176, v274, v274);
										v276 = bsl_r(v157, splat(if v275 { u32::MAX } else { 0 }), v245);
										v277 = v275;
										if v277 {
											v280 = (((v250 as u64)) as *const u32).read_unaligned();
											(((v250 as u64)) as *mut u32).write_unaligned(((v280 | 2u32)));
											(v285, v286) = (v273, v276);
											break 'b45;
										} else {
											(v285, v286) = (v273, v276);
											break 'b45;
										}
									} else {
										(v285, v286) = (v244, v245);
										break 'b45;
									}
								}
								if v158 {
									v288 = v243.wrapping_add(1u32);
									if v158 {
										if ((v288 < v170)) {
											(v243, v244, v245) = (v288, v285, v286);
											continue 'l29;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
						} else {
							break 'b25;
						}
					} else {
						break 'b25;
					}
				}
				'b40: {
					if v158 {
						if ((0u32 < v170)) {
							(v296, v297) = (0u32, splat(if v70 { u32::MAX } else { 0 }));
							'l46: loop {
								'b60: {
									v299 = 1200u32.wrapping_add(16u32.wrapping_mul(v296));
									v303 = (((v169.wrapping_add(((v299.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v304 = (v303 == 0u32);
									if v304 {
										v316 = (((v169.wrapping_add(((v299.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v318 = bsl_r(v157, splat(if ((v316 > 0u32)) { u32::MAX } else { 0 }), splat(if v304 { u32::MAX } else { 0 }));
										v321 = v318;
										break 'b60;
									} else {
										v321 = splat(if v304 { u32::MAX } else { 0 });
										break 'b60;
									}
								}
								'b75: {
									v322 = bsl_r(v157, v321, v297);
									v323 = (words2(v322)[first(&v157) & 7] != 0);
									if v323 {
										v325 = i372c01bbb4c02327(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v169, v170, v176, v296);
										if v325 {
											v330 = v169.wrapping_add(((v299.wrapping_add(8u32) as u64)));
											v331 = (((v330 as u64)) as *const u32).read_unaligned();
											(((v330 as u64)) as *mut u32).write_unaligned(((v331 | 8u32)));
											break 'b75;
										} else {
											break 'b75;
										}
									} else {
										break 'b75;
									}
								}
								if v158 {
									v336 = v296.wrapping_add(1u32);
									if v158 {
										if ((v336 < v170)) {
											(v296, v297) = (v336, v322);
											continue 'l46;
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
					} else {
						break 'b40;
					}
				}
				'b57: {
					if v158 {
						if ((0u32 < v170)) {
							v344 = 0u32;
							'l61: loop {
								'b76: {
									v346 = 1200u32.wrapping_add(16u32.wrapping_mul(v344));
									v350 = (((v169.wrapping_add(((v346.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((((v350 & 8u32)) != 0u32)) {
										(((v169.wrapping_add(((v346.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b76;
									} else {
										break 'b76;
									}
								}
								if v158 {
									v367 = v344.wrapping_add(1u32);
									if v158 {
										if ((v367 < v170)) {
											v344 = v367;
											continue 'l61;
										} else {
											break 'b57;
										}
									} else {
										break 'b57;
									}
								} else {
									break 'b57;
								}
							}
						} else {
							break 'b57;
						}
					} else {
						break 'b57;
					}
				}
				'b72: {
					if v158 {
						if ((0u32 < v170)) {
							(v375, v376, v377, v378, v379, v380, v381, v382, v383, v384) = (v157, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v70 { u32::MAX } else { 0 }), splat(0u32 as u32));
							'l77: loop {
								'b92: {
									v386 = 1200u32.wrapping_add(16u32.wrapping_mul(v376));
									v389 = (((base_on(&v375, (v169.wrapping_add(((v386 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v393 = (((base_on(&v375, (v169.wrapping_add(((v386.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v397 = (((base_on(&v375, (v169.wrapping_add(((v386.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v397 != 0u32)) {
										(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
										break 'b92;
									} else {
										v425 = any(&v375);
										if v425 {
											v427 = i86776bff44285cd2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v375, v169, v170, v176, v376);
											if v425 {
												if ((0u32 < v393)) {
													(v430, v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v375, 0u32, v377, v378, v379, v380, v381, v382, v383, v384);
													'l119: loop {
														'b132: {
															v445 = (((base_on(&v430, (v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v389.wrapping_add(v431))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v449 = (((base_on(&v430, (v169.wrapping_add(((v445.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((v449 == 0u32)) {
																v457 = bsl_r(v430, splat(0u32 as u32), v432);
																(v461, v462) = (v457, v433);
																break 'b132;
															} else {
																if ((v449 == 2u32)) {
																	v464 = bsl_r(v430, splat(3u32 as u32), v432);
																	(v461, v462) = (v464, v433);
																	break 'b132;
																} else {
																	'b147: {
																		v469 = (((base_on(&v430, (v169.wrapping_add(((v445.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		if ((v469 == 4294967295u32)) {
																			v472 = bsl_r(v430, splat(1u32 as u32), v433);
																			v476 = v472;
																			break 'b147;
																		} else {
																			v474 = bsl_r(v430, splat(2u32 as u32), v433);
																			v476 = v474;
																			break 'b147;
																		}
																	}
																	v477 = bsl_r(v430, v476, v432);
																	(v461, v462) = (v477, v476);
																	break 'b132;
																}
															}
														}
														'b146: {
															if v427 {
																v480 = bsl_r(v430, ceq_r(v461, splat(3u32 as u32)), splat(if v427 { u32::MAX } else { 0 }));
																v483 = v480;
																break 'b146;
															} else {
																v483 = splat(if v427 { u32::MAX } else { 0 });
																break 'b146;
															}
														}
														'b157: {
															v484 = v483;
															v485 = and_r(v430, v484);
															v486 = bic_r(v430, v485);
															v487 = bic_r(v486, v156);
															v488 = any(&v487);
															if v488 {
																'b164: {
																	v491 = ceq_r(v461, splat(0u32 as u32));
																	v492 = and_r(v487, v491);
																	v493 = bic_r(v487, v491);
																	v495 = bsl_r(v492, add_r(v434, splat(1u32 as u32)), v434);
																	v497 = ceq_r(v461, splat(1u32 as u32));
																	v498 = and_r(v493, v497);
																	v499 = bic_r(v493, v497);
																	v501 = bsl_r(v498, add_r(v435, splat(1u32 as u32)), v435);
																	v502 = ceq_r(v461, splat(2u32 as u32));
																	v503 = v502;
																	v504 = and_r(v499, v503);
																	v505 = bic_r(v499, v503);
																	v507 = bsl_r(v504, add_r(v436, splat(1u32 as u32)), v436);
																	v509 = bsl_r(v505, add_r(v437, splat(1u32 as u32)), v437);
																	v510 = and_r(v487, v503);
																	v511 = any(&v510);
																	if v511 {
																		'b169: {
																			v527 = (((v169.wrapping_add(((v445.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v531 = (((v169.wrapping_add(((v445.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v532 = (v527 == v531);
																			if v532 {
																				v546 = splat(if v532 { u32::MAX } else { 0 });
																				break 'b169;
																			} else {
																				v543 = i6a927ada613c5842(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v510, v169, v170, v176, v527, v531);
																				v544 = bsl_r(v510, splat(if v543 { u32::MAX } else { 0 }), splat(if v532 { u32::MAX } else { 0 }));
																				v546 = v544;
																				break 'b169;
																			}
																		}
																		v547 = bsl_r(v510, v546, v438);
																		v548 = (words2(v547)[first(&v510) & 7] != 0);
																		v549 = bsl_r(v510, splat(if v548 { u32::MAX } else { 0 }), v502);
																		(v535, v536) = (v549, v547);
																		break 'b164;
																	} else {
																		(v535, v536) = (v502, v438);
																		break 'b164;
																	}
																}
																v537 = v535;
																v538 = and_r(v487, v537);
																v540 = bsl_r(v538, add_r(v439, splat(1u32 as u32)), v439);
																(v514, v515, v516, v517, v518, v519) = (v495, v501, v507, v509, v536, v540);
																break 'b157;
															} else {
																(v514, v515, v516, v517, v518, v519) = (v434, v435, v436, v437, v438, v439);
																break 'b157;
															}
														}
														v520 = bic_r(v430, v156);
														v521 = any(&v520);
														if v521 {
															v551 = v431.wrapping_add(1u32);
															if v521 {
																if ((v551 < v393)) {
																	(v430, v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v520, v551, v461, v462, v514, v515, v516, v517, v518, v519);
																	continue 'l119;
																} else {
																	(v413, v414, v415, v416, v417, v418, v419, v420) = (v461, v462, v514, v515, v516, v517, v518, v519);
																	break 'b92;
																}
															} else {
																(v413, v414, v415, v416, v417, v418, v419, v420) = (v461, v462, v514, v515, v516, v517, v518, v519);
																break 'b92;
															}
														} else {
															(v413, v414, v415, v416, v417, v418, v419, v420) = (v461, v462, v514, v515, v516, v517, v518, v519);
															break 'b92;
														}
													}
												} else {
													(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
													break 'b92;
												}
											} else {
												(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
												break 'b92;
											}
										} else {
											(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
											break 'b92;
										}
									}
								}
								v421 = bic_r(v375, v156);
								v422 = any(&v421);
								if v422 {
									v559 = v376.wrapping_add(1u32);
									if v422 {
										if ((v559 < v170)) {
											(v375, v376, v377, v378, v379, v380, v381, v382, v383, v384) = (v421, v559, v413, v414, v415, v416, v417, v418, v419, v420);
											continue 'l77;
										} else {
											(v400, v401, v402, v403, v404) = (v415, v416, v417, v420, v418);
											break 'b72;
										}
									} else {
										(v400, v401, v402, v403, v404) = (v415, v416, v417, v420, v418);
										break 'b72;
									}
								} else {
									(v400, v401, v402, v403, v404) = (v415, v416, v417, v420, v418);
									break 'b72;
								}
							}
						} else {
							(v400, v401, v402, v403, v404) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b72;
						}
					} else {
						(v400, v401, v402, v403, v404) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b72;
					}
				}
				v405 = bic_r(v157, v156);
				v406 = any(&v405);
				if v406 {
					'b97: {
						v568 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v400));
						v570 = add_r(v568, mul_r(splat(4u32 as u32), v401));
						v572 = add_r(v570, mul_r(splat(4u32 as u32), v402));
						if v406 {
							if ((0u32 < v170)) {
								(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593) = (v405, 0u32, splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v70 { u32::MAX } else { 0 }), splat(0u32 as u32), v403, splat(0u32 as u32), splat(0u32 as u32));
								'l106: loop {
									'b120: {
										v595 = 1200u32.wrapping_add(16u32.wrapping_mul(v576));
										v598 = (((base_on(&v575, (v169.wrapping_add(((v595 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v602 = (((base_on(&v575, (v169.wrapping_add(((v595.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v606 = (((base_on(&v575, (v169.wrapping_add(((v595.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v606 != 0u32)) {
											v645 = bsl_r(v575, add_r(v577, splat(1u32 as u32)), v577);
											v646 = (cx.fp as u64).wrapping_add(45568);
											if any(&v575) { core::ptr::copy((v94 as u64) as *const u8, (v646 as u64) as *mut u8, 176); }
											v648 = idc8ab3b1850e5a90(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v166, v576);
											v649 = (cx.fp as u64).wrapping_add(51968);
											i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v648);
											v651 = (cx.fp as u64).wrapping_add(64000);
											if any(&v575) { core::ptr::copy((v651 as u64) as *const u8, (v649 as u64) as *mut u8, 80); }
											v653 = ic6243a023465a9f7(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v649, v576, 0u32);
											v654 = bsl_w(v575, splat64(v653 as u64), v578);
											v656 = (words2((lo::<2, 4>(v654)))[first(&v575) & 7] as i32);
											if any(&v575) { core::ptr::copy((v94 as u64) as *const u8, (v646 as u64) as *mut u8, 176); }
											v658 = idc8ab3b1850e5a90(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v166, v576);
											i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v658);
											if any(&v575) { core::ptr::copy((v651 as u64) as *const u8, (v649 as u64) as *mut u8, 80); }
											v661 = ic6243a023465a9f7(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v649, v576, 1u32);
											v662 = bsl_w(v575, splat64(v661 as u64), v579);
											v664 = (words2((lo::<2, 4>(v662)))[first(&v575) & 7] as u32);
											v665 = ceq_r(v580, splat(0u32 as u32));
											v667 = orr_r(v665, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v656 as u32).0[r]), vreinterpretq_s32_u32(v581.0[r])))));
											v668 = ceq_r(splat(v656 as u32), v581);
											v672 = orr_r(v667, and_r(v668, clt_r(splat(v664 as u32), v582)));
											v673 = and_r(v575, v672);
											v674 = bsl_r(v673, splat(v656 as u32), v581);
											v675 = bsl_r(v673, splat(v664 as u32), v582);
											v676 = bsl_r(v673, splat(v606 as u32), v580);
											(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v645, v654, v662, v676, v674, v675, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
											break 'b120;
										} else {
											v678 = any(&v575);
											if v678 {
												v680 = i86776bff44285cd2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v575, v169, v170, v176, v576);
												if v678 {
													if ((0u32 < v602)) {
														(v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695) = (v575, 0u32, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
														'l145: loop {
															'b152: {
																v696 = v598.wrapping_add(v684);
																v701 = (((base_on(&v683, (v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v696)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v705 = (((base_on(&v683, (v169.wrapping_add(((v701.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v706 = v701.wrapping_add(48u32);
																v710 = (((base_on(&v683, (v169.wrapping_add(((v701.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																if ((v710 == 0u32)) {
																	v718 = bsl_r(v683, splat(0u32 as u32), v685);
																	(v722, v723) = (v718, v686);
																	break 'b152;
																} else {
																	if ((v710 == 2u32)) {
																		v725 = bsl_r(v683, splat(3u32 as u32), v685);
																		(v722, v723) = (v725, v686);
																		break 'b152;
																	} else {
																		'b168: {
																			v730 = (((base_on(&v683, (v169.wrapping_add(((v701.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			if ((v730 == 4294967295u32)) {
																				v733 = bsl_r(v683, splat(1u32 as u32), v686);
																				v737 = v733;
																				break 'b168;
																			} else {
																				v735 = bsl_r(v683, splat(2u32 as u32), v686);
																				v737 = v735;
																				break 'b168;
																			}
																		}
																		v738 = bsl_r(v683, v737, v685);
																		(v722, v723) = (v738, v737);
																		break 'b152;
																	}
																}
															}
															'b167: {
																if v680 {
																	v741 = bsl_r(v683, ceq_r(v722, splat(3u32 as u32)), splat(if v680 { u32::MAX } else { 0 }));
																	v744 = v741;
																	break 'b167;
																} else {
																	v744 = splat(if v680 { u32::MAX } else { 0 });
																	break 'b167;
																}
															}
															'b177: {
																v745 = v744;
																v746 = and_r(v683, v745);
																v747 = bic_r(v683, v746);
																v748 = bic_r(v747, v156);
																v749 = any(&v748);
																if v749 {
																	v753 = v169.wrapping_add(((v701.wrapping_add(8u32) as u64)));
																	v754 = (((v753 as u64)) as *const u32).read_unaligned();
																	(v769, v770, v771) = (v748, 0u32, splat(4294967295u32 as u32));
																	'l176: loop {
																		'b184: {
																			v772 = any(&v769);
																			if v772 {
																				'b187: {
																					v801 = (v770 < 8u32);
																					if v801 {
																						v805 = bsl_r(v769, ceq_r(v771, splat(4294967295u32 as u32)), splat(if v801 { u32::MAX } else { 0 }));
																						v808 = v805;
																						break 'b187;
																					} else {
																						v808 = splat(if v801 { u32::MAX } else { 0 });
																						break 'b187;
																					}
																				}
																				v809 = v808;
																				v810 = and_r(v769, v809);
																				v811 = any(&v810);
																				if v811 {
																					'b201: {
																						if ((v754 != 0u32)) {
																							v821 = (((v169.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v770))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v821 == v754)) {
																								v825 = bsl_r(v810, splat(v770 as u32), v771);
																								v828 = v825;
																								break 'b201;
																							} else {
																								v828 = v771;
																								break 'b201;
																							}
																						} else {
																							v828 = v771;
																							break 'b201;
																						}
																					}
																					v829 = bic_r(v810, v156);
																					v830 = any(&v829);
																					if v830 {
																						v832 = v770.wrapping_add(1u32);
																						(v769, v770, v771) = (v829, v832, v828);
																						continue 'l176;
																					} else {
																						v774 = v828;
																						break 'b184;
																					}
																				} else {
																					v774 = v771;
																					break 'b184;
																				}
																			} else {
																				v774 = v771;
																				break 'b184;
																			}
																		}
																		'b194: {
																			v775 = bic_r(v748, v156);
																			if any(&v775) { (((v169.wrapping_add(((v701.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v774)[last(&v775)] as u32)); }
																			v780 = ceq_r(v774, splat(4294967295u32 as u32));
																			v781 = ceq_r(v722, splat(0u32 as u32));
																			v783 = and_r(v780, v781);
																			v784 = and_r(v775, v783);
																			v786 = bsl_r(v784, add_r(v687, splat(1u32 as u32)), v687);
																			v789 = v169.wrapping_add(((v701.wrapping_add(28u32) as u64)));
																			v790 = (((base_on(&v775, (v789 as u64)) as u64)) as *const u32).read_unaligned();
																			v792 = cgt_r(splat(v790 as u32), v688);
																			v793 = and_r(v775, v792);
																			v794 = (((base_on(&v793, (v789 as u64)) as u64)) as *const u32).read_unaligned();
																			v795 = bsl_r(v793, splat(v794 as u32), v688);
																			v796 = v781;
																			v797 = and_r(v775, v796);
																			v798 = bic_r(v775, v796);
																			v799 = any(&v797);
																			if v799 {
																				v836 = bsl_r(v797, add_r(v689, splat(1u32 as u32)), v689);
																				v838 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v689));
																				{ let i = words2(v838); stj_u32(v797, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v844 = v836;
																				break 'b194;
																			} else {
																				v844 = v689;
																				break 'b194;
																			}
																		}
																		'b204: {
																			v845 = any(&v798);
																			if v845 {
																				'b207: {
																					v848 = ceq_r(v722, splat(1u32 as u32));
																					v849 = and_r(v798, v848);
																					v850 = bic_r(v798, v848);
																					v851 = any(&v849);
																					if v851 {
																						v862 = bsl_r(v849, add_r(v690, splat(1u32 as u32)), v690);
																						v864 = add_r(v568, mul_r(splat(4u32 as u32), v690));
																						{ let i = words2(v864); stj_u32(v849, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v870 = v862;
																						break 'b207;
																					} else {
																						v870 = v690;
																						break 'b207;
																					}
																				}
																				v871 = any(&v850);
																				if v871 {
																					'b222: {
																						v873 = ceq_r(v722, splat(2u32 as u32));
																						v874 = v873;
																						v875 = and_r(v850, v874);
																						v876 = any(&v875);
																						if v876 {
																							'b225: {
																								v882 = (((v169.wrapping_add(((v706.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																								v883 = (((v753 as u64)) as *const u32).read_unaligned();
																								v884 = (v882 == v883);
																								if v884 {
																									v898 = splat(if v884 { u32::MAX } else { 0 });
																									break 'b225;
																								} else {
																									v895 = i6a927ada613c5842(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v875, v169, v170, v176, v882, v883);
																									v896 = bsl_r(v875, splat(if v895 { u32::MAX } else { 0 }), splat(if v884 { u32::MAX } else { 0 }));
																									v898 = v896;
																									break 'b225;
																								}
																							}
																							v899 = bsl_r(v875, v898, v691);
																							v900 = (words2(v899)[first(&v875) & 7] != 0);
																							v901 = bsl_r(v875, splat(if v900 { u32::MAX } else { 0 }), v873);
																							(v887, v888) = (v901, v899);
																							break 'b222;
																						} else {
																							(v887, v888) = (v873, v691);
																							break 'b222;
																						}
																					}
																					'b229: {
																						v889 = v887;
																						v890 = and_r(v850, v889);
																						v891 = bic_r(v850, v889);
																						v892 = any(&v890);
																						if v892 {
																							v904 = bsl_r(v890, add_r(v692, splat(1u32 as u32)), v692);
																							v906 = add_r(v570, mul_r(splat(4u32 as u32), v692));
																							{ let i = words2(v906); stj_u32(v890, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v912 = v904;
																							break 'b229;
																						} else {
																							v912 = v692;
																							break 'b229;
																						}
																					}
																					v913 = any(&v891);
																					if v913 {
																						'b240: {
																							v915 = and_r(v891, v874);
																							v916 = bic_r(v891, v874);
																							v917 = any(&v915);
																							if v917 {
																								v921 = bsl_r(v915, add_r(v693, splat(1u32 as u32)), v693);
																								v923 = add_r(v570, mul_r(splat(4u32 as u32), v693));
																								{ let i = words2(v923); stj_u32(v915, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v929 = v921;
																								break 'b240;
																							} else {
																								v929 = v693;
																								break 'b240;
																							}
																						}
																						v930 = any(&v916);
																						if v930 {
																							v933 = bsl_r(v916, add_r(v694, splat(1u32 as u32)), v694);
																							v935 = add_r(v572, mul_r(splat(4u32 as u32), v694));
																							{ let i = words2(v935); stj_u32(v916, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v854, v855, v856, v857, v858) = (v870, v888, v912, v929, v933);
																							break 'b204;
																						} else {
																							(v854, v855, v856, v857, v858) = (v870, v888, v912, v929, v694);
																							break 'b204;
																						}
																					} else {
																						(v854, v855, v856, v857, v858) = (v870, v888, v912, v693, v694);
																						break 'b204;
																					}
																				} else {
																					(v854, v855, v856, v857, v858) = (v870, v691, v692, v693, v694);
																					break 'b204;
																				}
																			} else {
																				(v854, v855, v856, v857, v858) = (v690, v691, v692, v693, v694);
																				break 'b204;
																			}
																		}
																		'b214: {
																			v859 = any(&v775);
																			if v859 {
																				if ((0u32 < v705)) {
																					(v941, v942, v943, v944) = (v775, splat(v706 as u32), v695, 0u32);
																					'l217: loop {
																						'b228: {
																							v947 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v942), 1);
																							v948 = add_r(v942, splat(4u32 as u32));
																							v951 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v948), 1);
																							v952 = add_r(v942, splat(8u32 as u32));
																							v955 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v952), 1);
																							v956 = add_r(v942, splat(12u32 as u32));
																							v959 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v956), 1);
																							v960 = add_r(v942, splat(28u32 as u32));
																							v963 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v960), 1);
																							v964 = cne_r(v947, splat(5u32 as u32));
																							v966 = and_r(v964, cne_r(v947, splat(7u32 as u32)));
																							v969 = and_r(v966, ceq_r(and_r(v959, splat(255u32 as u32)), splat(255u32 as u32)));
																							v971 = and_r(v969, cne_r(v963, splat(0u32 as u32)));
																							v972 = v971;
																							v973 = and_r(v941, v972);
																							v974 = any(&v973);
																							if v974 {
																								v986 = orr_r(v955, R(core::array::from_fn(|r| vshlq_u32(v963.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																								v987 = (words2(v951)[first(&v973) & 7] as u32);
																								v988 = (words2(v986)[first(&v973) & 7] as u32);
																								v989 = if6a999c265662f2d(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v973, v169, v172, v174, v987, v988);
																								v990 = bsl_r(v973, splat(if v989 { u32::MAX } else { 0 }), v971);
																								v993 = v990;
																								break 'b228;
																							} else {
																								v993 = v971;
																								break 'b228;
																							}
																						}
																						v994 = v993;
																						v995 = and_r(v941, v994);
																						v997 = bsl_r(v995, add_r(v943, splat(1u32 as u32)), v943);
																						v1002 = bsl_r(v941, add_r(v942, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v955)))), v942);
																						v1003 = bic_r(v941, v156);
																						v1004 = any(&v1003);
																						if v1004 {
																							v1006 = v944.wrapping_add(1u32);
																							if v1004 {
																								if ((v1006 < v705)) {
																									(v941, v942, v943, v944) = (v1003, v1002, v997, v1006);
																									continue 'l217;
																								} else {
																									(v976, v977) = (v1002, v997);
																									break 'b214;
																								}
																							} else {
																								(v976, v977) = (v1002, v997);
																								break 'b214;
																							}
																						} else {
																							(v976, v977) = (v1002, v997);
																							break 'b214;
																						}
																					}
																				} else {
																					(v976, v977) = (splat(v706 as u32), v695);
																					break 'b214;
																				}
																			} else {
																				(v976, v977) = (splat(v706 as u32), v695);
																				break 'b214;
																			}
																		}
																		v978 = bic_r(v775, v156);
																		if v680 {
																			v1014 = add_r(v976, splat(12u32 as u32));
																			v1016 = add64(splat64(v169 as u64), cat_w(v1014, R([vdupq_n_u32(0); 2])));
																			v1017 = ld_u32(base_on(&v978, 0u64.wrapping_add((v169 as u64))), ix_on(v978, v1014), 1);
																			{ let i = words2(v1014); stj_u32(v978, orr_r(v1017, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v757, v758, v759, v760, v761, v762, v763, v764, v765) = (v786, v795, v844, v854, v855, v856, v857, v858, v977);
																			break 'b177;
																		} else {
																			(v757, v758, v759, v760, v761, v762, v763, v764, v765) = (v786, v795, v844, v854, v855, v856, v857, v858, v977);
																			break 'b177;
																		}
																	}
																} else {
																	(v757, v758, v759, v760, v761, v762, v763, v764, v765) = (v687, v688, v689, v690, v691, v692, v693, v694, v695);
																	break 'b177;
																}
															}
															v766 = bic_r(v683, v156);
															v767 = any(&v766);
															if v767 {
																v1022 = v684.wrapping_add(1u32);
																if v767 {
																	if ((v1022 < v602)) {
																		(v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695) = (v766, v1022, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																		continue 'l145;
																	} else {
																		(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																		break 'b120;
																	}
																} else {
																	(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																	break 'b120;
																}
															} else {
																(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																break 'b120;
															}
														}
													} else {
														(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
														break 'b120;
													}
												} else {
													(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
													break 'b120;
												}
											} else {
												(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
												break 'b120;
											}
										}
									}
									v641 = bic_r(v575, v156);
									v642 = any(&v641);
									if v642 {
										v1030 = v576.wrapping_add(1u32);
										if v642 {
											if ((v1030 < v170)) {
												(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593) = (v641, v1030, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640);
												continue 'l106;
											} else {
												(v609, v610, v611, v612, v613, v614, v615) = (v640, v624, v633, v632, v627, v628, v629);
												break 'b97;
											}
										} else {
											(v609, v610, v611, v612, v613, v614, v615) = (v640, v624, v633, v632, v627, v628, v629);
											break 'b97;
										}
									} else {
										(v609, v610, v611, v612, v613, v614, v615) = (v640, v624, v633, v632, v627, v628, v629);
										break 'b97;
									}
								}
							} else {
								(v609, v610, v611, v612, v613, v614, v615) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b97;
							}
						} else {
							(v609, v610, v611, v612, v613, v614, v615) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b97;
						}
					}
					v616 = bic_r(v405, v156);
					v617 = any(&v616);
					if v617 {
						'b123: {
							(((v169.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v609)[last(&v616)] as u32));
							(((v169.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v610)[last(&v616)] as u32));
							(((v169.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v611)[last(&v616)] as u32));
							(((v169.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v400)[last(&v616)] as u32));
							(((v177 as u64)) as *mut u32).write_unaligned(v178);
							(((v169.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v401)[last(&v616)] as u32));
							(((v169.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v568)[last(&v616)] as u32));
							(((v169.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v402)[last(&v616)] as u32));
							(((v169.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v570)[last(&v616)] as u32));
							(((v169.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v404)[last(&v616)] as u32));
							(((v169.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v572)[last(&v616)] as u32));
							(((v169.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v612)[last(&v616)] as u32));
							(((v169.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v403)[last(&v616)] as u32));
							v1064 = cne_r(v613, splat(0u32 as u32));
							v1065 = and_r(v616, v1064);
							v1066 = any(&v1065);
							if v1066 {
								(((v169.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v613)[last(&v1065)] as u32));
								(((v169.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v614)[last(&v1065)] as i32));
								(((v169.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v615)[last(&v1065)] as u32));
								break 'b123;
							} else {
								break 'b123;
							}
						}
						v1077 = v119.wrapping_add(408u64);
						v1079 = (((v169.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
						(((v1077 as u64)) as *mut u32).write_unaligned(v1079.wrapping_sub(320u32));
						v1083 = cne_r(v610, splat(0u32 as u32));
						v1084 = and_r(v616, v1083);
						v1085 = any(&v1084);
						if v1085 {
							v1087 = v119.wrapping_add(360u64);
							(((v1087 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v613))[last(&v1084)] as u32));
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
	}
}

/// `stats_of`, called.
pub(super) unsafe fn i70255fc8397d1b28(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v4: R<2>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v60: u32;
	let mut v70: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v75: bool;
	let mut v77: u32;
	let mut v57: u64;
	v4 = k;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v22 = (cx.fp as u64).wrapping_add(6912);
	v23 = v22.wrapping_add(40u64);
	v24 = (cx.fp as u64).wrapping_add(16128);
	i1c97078f3b865afd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, a0, a1);
	v26 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 240);
	core::ptr::copy((v24 as u64) as *const u8, (v23 as u64) as *mut u8, 240);
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v22 as u64)) as *mut u32).write_unaligned(((v30 as u32)));
	v33 = (cx.fp as u64).wrapping_add(6916);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	(((v33 as u64)) as *mut u32).write_unaligned(((v35 as u32)));
	v38 = (cx.fp as u64).wrapping_add(6920);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(((v40 as u32)));
	v43 = (cx.fp as u64).wrapping_add(6924);
	(((v43 as u64)) as *mut u32).write_unaligned(v21);
	v45 = (cx.fp as u64).wrapping_add(6928);
	(((v45 as u64)) as *mut u32).write_unaligned(6u32);
	v47 = (cx.fp as u64).wrapping_add(6932);
	(((v47 as u64)) as *mut u32).write_unaligned(2u32);
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = v22.wrapping_add(24u64);
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = v51.wrapping_add(v53);
			if ((v50 == 0u32)) {
				v60 = i06192742d3c87aba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = (((v22.wrapping_add(v53) as u64)) as *const u32).read_unaligned();
				v68 = (((a1.wrapping_add(((v63.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			(((v54 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
			v75 = any(&v4);
			if v75 {
				v77 = v50.wrapping_add(1u32);
				if v75 {
					if ((v77 < 3u32)) {
						v50 = v77;
						continue 'l1;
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
		v57 = (cx.fp as u64).wrapping_add(24064);
		core::ptr::copy((v22 as u64) as *const u8, (v57 as u64) as *mut u8, 280);
		return ;
	}
}

/// `ukl_tg_exclusive_sum`, called.
pub(super) unsafe fn i7044de532cdd1abe(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v107: u32;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<4>;
	let mut v95: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v118: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	if ((v12 <= 1u32)) {
		v15 = fla((cx.fp as u64).wrapping_add(2048), 4);
		{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v17 = i37b8a2e1a74c960a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, v10);
		v18 = { let v = words2(v17); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
		{ let i = words2(iota(0)); stj_u32(v1, v18, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v20 = fla((cx.fp as u64).wrapping_add(1792), 8);
		{ let i = words2(iota(0)); stj_u32(v1, sub_r(v17, a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v23 = fla((cx.fp as u64).wrapping_add(1796), 8);
		v24 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
		{ let i = words2(iota(0)); stj_u32(v1, v24, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v29 = fla((cx.fp as u64).wrapping_add(2048), 4);
			v30 = i37b8a2e1a74c960a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a0, v10);
			{ let i = words2(iota(0)); stj_u32(v1, v30, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v33 = ceq_r(v10, splat(7u32 as u32));
			v34 = and_r(v1, v33);
			v35 = any(&v34);
			if v35 {
				v39 = add64(splat64(a3 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v40 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(v11); stj_u32(v34, v40, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v12 <= 8u32)) {
				v48 = clt_r(v10, splat(v12 as u32));
				v49 = and_r(v1, v48);
				v50 = bic_r(v1, v48);
				v54 = ld_u32(base_on(&v49, 0u64.wrapping_add((a3 as u64))), ix_on(v49, v10), 4);
				v55 = bsl_r(v50, splat(0u32 as u32), v54);
				v56 = i37b8a2e1a74c960a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v55, v10);
				v57 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v58 = sub_r(v56, v55);
				v60 = { let v = words2(v58); let l = words2(and_r(v11, splat(7u32 as u32))); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v61 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(iota(0)); stj_u32(v1, sub_r(add_r(v60, v61), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v65 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v66 = { let v = words2(v56); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				{ let i = words2(iota(0)); stj_u32(v1, v66, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			} else {
				'b13: {
					v70 = ceq_r(a1, splat(0u32 as u32));
					v71 = and_r(v1, v70);
					v72 = any(&v71);
					if v72 {
						'b16: {
							if v72 {
								if ((0u32 < v12)) {
									(v98, v99) = (0u32, 0u32);
									'l17: loop {
										v102 = a3.wrapping_add((((v98 as u64)).wrapping_mul(4u64)));
										v103 = (((v102 as u64)) as *const u32).read_unaligned();
										(((v102 as u64)) as *mut u32).write_unaligned(v99);
										v105 = v99.wrapping_add(v103);
										if v72 {
											v118 = v98.wrapping_add(1u32);
											if v72 {
												if ((v118 < v12)) {
													(v98, v99) = (v118, v105);
													continue 'l17;
												} else {
													v107 = v105;
													break 'b16;
												}
											} else {
												v107 = v105;
												break 'b16;
											}
										} else {
											v107 = v105;
											break 'b16;
										}
									}
								} else {
									v107 = 0u32;
									break 'b16;
								}
							} else {
								v107 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v107);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v82 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v86 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v1, v11), 4);
				v87 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(iota(0)); stj_u32(v1, sub_r(add_r(v86, v87), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v91 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v95 = (((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v1, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			}
		}
		v75 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v76 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `consolidate_encwords_items_n`, called.
pub(super) unsafe fn i70e4673fa413fb26(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v65: u32;
	'b3: {
		v3 = k;
		v14 = (cx.fp as u64).wrapping_add(7424);
		v15 = (cx.fp as u64).wrapping_add(14080);
		i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v17 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 208);
		core::ptr::copy((v15 as u64) as *const u8, (v14 as u64) as *mut u8, 208);
		v21 = (((v15.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(20736);
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v24);
		v26 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v25, v21);
		v28 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		v31 = (((v23 as u64)) as *const u32).read_unaligned();
		v32 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v31);
		v34 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v35 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v34);
		v36 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		v40 = (((v38.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v41 = (cx.fp as u64).wrapping_add(28416);
		if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v35, v14, v40);
		v43 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v43 as u64) as *const u8, (v41 as u64) as *mut u8, 104);
		v46 = (((v41.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v48 = (((v41.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v41.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v52 = (((v36 as u64)) as *const u64).read_unaligned();
		v54 = (((v52.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v54 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			if ((v50 != 0u32)) {
				v65 = (((v46.wrapping_add(((v48.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v60 = v65;
				break 'b3;
			} else {
				v60 = 0u32;
				break 'b3;
			}
		}
	}
	return v60;
}

/// `merge_pscan_items`'s chunk of every lane.
pub(super) unsafe fn i71028b040788eb9c(cx: Cx) {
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
	i10d24180e9fc4cb1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_item_reads`, called.
pub(super) unsafe fn i711a7a4c11c82d19(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v18: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v43: u32;
	let mut v48: R<2>;
	let mut v56: u32;
	let mut v61: R<2>;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v67: u32;
	let mut v71: u32;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: u32;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v23 = (((a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v28.wrapping_add(48u32);
		v33 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v33)) {
			(v36, v37, v38, v39) = (v29, v18, v14, 0u32);
			'l3: loop {
				'b10: {
					'b9: {
						v43 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v43 == a3)) {
							v56 = (((a0.wrapping_add(((v36.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v56 & 255u32)) == 255u32)) {
								v61 = orr_r(v38, v3);
								(v73, v74, v75) = (v61, v36, true);
								break 'b10;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v67 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v71 = v36.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v67))));
					(v73, v74, v75) = (v38, v71, v37);
					break 'b10;
				}
				v76 = bic_r(v3, v73);
				v77 = any(&v76);
				if v77 {
					v79 = v39.wrapping_add(1u32);
					if v77 {
						if ((v79 < v33)) {
							(v36, v37, v38, v39) = (v74, v75, v73, v79);
							continue 'l3;
						} else {
							(v46, v47) = (v73, v75);
							break 'b4;
						}
					} else {
						(v46, v47) = (v73, v75);
						break 'b4;
					}
				} else {
					(v46, v47) = (v73, v75);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v14, v18);
			break 'b4;
		}
	}
	v48 = bic_r(v3, v46);
	return (if any(&v48) { false } else { v47 });
}

/// `ch_measure`, called.
pub(super) unsafe fn i7129424436ab84b1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v4: R<2>;
	let mut v16: i64;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v116: u32;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v161: i64;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v158: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	v4 = k;
	v16 = 0i64;
	v26 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v30 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v32 = add64(splat64(a1 as u64), cat_w(v30, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v30); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v34 = add_r(v30, splat(4u32 as u32));
	v36 = add64(splat64(a1 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v34); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v38 = add_r(v30, splat(8u32 as u32));
	v40 = add64(splat64(a1 as u64), cat_w(v38, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v38); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v42 = add_r(v30, splat(12u32 as u32));
	v44 = add64(splat64(a1 as u64), cat_w(v42, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v42); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v46 = icd7e3aca2a9cddbf(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
	v48 = ceq_r(v46, splat(4294967295u32 as u32));
	v49 = and_r(v4, v48);
	v50 = bic_r(v4, v49);
	v51 = any(&v50);
	if v51 {
		v53 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, splat64(a0 as u64), splat(v26 as u32), a2);
		v54 = fla((cx.fp as u64).wrapping_add(18176), 80);
		ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, splat64(a0 as u64), v53);
		v56 = fla((cx.fp as u64).wrapping_add(30208), 80);
		cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v50, 80);
		v58 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, v54, a2, splat(0u32 as u32));
		v59 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, splat64(a0 as u64), splat(v26 as u32), a2);
		ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, splat64(a0 as u64), v59);
		cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v50, 80);
		v62 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, v54, a2, splat(1u32 as u32));
		v63 = i7427325ef4610986(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, a1, v58, v62);
		v64 = i1568ec7f5b35fa14(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v58, v62, true, (0i64 as i64), (0i64 as i64));
		(v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v50, v64, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat64(v16 as u64), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v80 = any(&v67);
				if v80 {
					v89 = cne_r(v68, splat(4294967295u32 as u32));
					v90 = and_r(v67, v89);
					v91 = any(&v90);
					if v91 {
						'b13: {
							v94 = if304dee3fe4410f9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v68);
							v95 = bsl_w(v90, v94, v69);
							v96 = i86379f085b75d47f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v68);
							v97 = bsl_w(v90, v96, v70);
							v98 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v71);
							v99 = if935fbde441366af(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v58, v62, v95, v97);
							v101 = bsl_r(v90, add_r(v72, splat(1u32 as u32)), v72);
							v103 = bsl_r(v90, add_r(v73, v99), v73);
							v104 = cgt_r(v99, splat(16u32 as u32));
							v107 = and_r(v104, ceq_r(v74, splat(0u32 as u32)));
							v108 = and_r(v90, v107);
							v109 = bsl_r(v108, splat(2u32 as u32), v74);
							v110 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, splat64(a0 as u64), splat(v28 as u32), v68);
							ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, splat64(a0 as u64), v110);
							cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v90, 80);
							v113 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, v54, v68, splat(4u32 as u32));
							v114 = bsl_w(v90, v113, v75);
							v116 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
							v118 = bsl_w(v90, splat64(((v116 as i64)) as u64), v76);
							v120 = eq64(v114, v118);
							v121 = and_r(v90, v120);
							v122 = bic_r(v90, v121);
							v123 = bic_r(v122, v49);
							v124 = any(&v123);
							if v124 {
								v128 = bsl_r(v123, add_r(v77, splat(1u32 as u32)), v77);
								v129 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, splat64(a0 as u64), splat(v28 as u32), v68);
								ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, splat64(a0 as u64), v129);
								cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v123, 80);
								v132 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, v54, v68, splat(5u32 as u32));
								v133 = bsl_w(v123, v132, v78);
								v134 = ic9c83bfe0ee36761(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v123, a1, v133, v99);
								v136 = ceq_r(v134, splat(4294967295u32 as u32));
								v137 = and_r(v123, v136);
								v138 = bic_r(v123, v136);
								v140 = bsl_r(v137, add_r(v79, splat(1u32 as u32)), v79);
								v141 = ceq_r(v63, R([vdupq_n_u32(0); 2]));
								v143 = and_r(v141, cne_r(v134, splat(6u32 as u32)));
								v146 = and_r(v143, ceq_r(v109, splat(0u32 as u32)));
								v147 = and_r(v138, v146);
								v148 = bsl_r(v147, splat(3u32 as u32), v109);
								(v151, v152, v153, v154) = (v148, v128, v133, v140);
								break 'b13;
							} else {
								(v151, v152, v153, v154) = (v109, v77, v78, v79);
								break 'b13;
							}
						}
						v155 = bic_r(v90, v49);
						v156 = any(&v155);
						if v156 {
							v158 = ia057a8047c8470b2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v155, a0, v58, v62, v98, v95, v97);
							(v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v155, v158, v95, v97, v98, v101, v103, v151, v114, v118, v152, v153, v154);
							continue 'l3;
						} else {
							(v82, v83, v84, v85, v86) = (v101, v151, v103, v152, v154);
							break 'b8;
						}
					} else {
						(v82, v83, v84, v85, v86) = (v72, v74, v73, v77, v79);
						break 'b8;
					}
				} else {
					(v82, v83, v84, v85, v86) = (v72, v74, v73, v77, v79);
					break 'b8;
				}
			}
			if v51 {
				'b18: {
					v161 = ((-1i64 as i32) as i64);
					v162 = i66f57f7f2053a0cb(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v58, v62, v161, v161);
					v164 = cgt_r(v82, splat(64u32 as u32));
					v165 = and_r(v50, v164);
					v166 = bic_r(v50, v164);
					v167 = bsl_r(v165, splat(1u32 as u32), v83);
					v168 = cgt_r(v162, splat(16u32 as u32));
					v171 = and_r(v168, ceq_r(v167, splat(0u32 as u32)));
					v172 = and_r(v166, v171);
					v173 = bsl_r(v172, splat(2u32 as u32), v167);
					v175 = cne_r(v173, splat(0u32 as u32));
					v176 = and_r(v50, v175);
					v177 = any(&v176);
					if v177 {
						{ let i = words2(v42); stj_u32(v176, v173, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v181 = orr_r(v49, v176);
						v184 = v181;
						break 'b18;
					} else {
						v184 = v49;
						break 'b18;
					}
				}
				v185 = bic_r(v50, v184);
				v186 = any(&v185);
				if v186 {
					v188 = v63;
					v189 = bic_r(v185, v188);
					v191 = add_r(v82, bsl_r(v189, splat(1u32 as u32), splat(0u32 as u32)));
					v194 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v191, splat(1u32 as u32))));
					{ let i = words2(v30); stj_u32(v185, add_r(v194, mul_r(splat(4u32 as u32), add_r(v84, v162))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v34); stj_u32(v185, bsl_r(v189, add_r(splat(2u32 as u32), v85), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v38); stj_u32(v185, orr_r(v191, R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `clif_f16_start`, called.
#[inline]
pub(super) unsafe fn i71488c286de1c216(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v8 = i350adeef7b14cd37(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `probe_cmp`, called.
pub(super) unsafe fn i717d00d65118a691(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v14: i32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v37: R<4>;
	let mut v39: u64;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v27: R<2>;
	let mut v61: u32;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v14 = 0i32;
	(v17, v18, v19, v20, v21, v22) = (v1, 0u32, splat(v7 as u32), splat(v14 as u32), splat(v14 as u32), v8);
	'l1: loop {
		'b6: {
			v23 = any(&v17);
			if v23 {
				v31 = clt_r(splat(v18 as u32), a3);
				v32 = and_r(v17, v31);
				v33 = any(&v32);
				if v33 {
					v37 = lda_u64(add64(a0, splat64(280u64 as u64)), v32);
					v39 = (4u32.wrapping_mul(v18) as u64);
					v43 = bsl_r(v32, and_r((lo::<2, 4>(shr64(v37, (v39 as u32) % 64))), splat(15u32 as u32)), v19);
					v44 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v32, a1, a2, v43);
					v45 = iad59f21990aabc36(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v32, a0, v18);
					v47 = ne64(v44, v45);
					v48 = and_r(v32, v47);
					v50 = lt64s(v44, v45);
					v51 = and_r(v48, v50);
					v52 = bic_r(v48, v50);
					v54 = bsl_r(v52, splat((1i64 as i32) as u32), bsl_r(v51, splat((-1i64 as i32) as u32), v20));
					v55 = bsl_r(v48, v54, v21);
					v56 = orr_r(v22, v48);
					v57 = bic_r(v32, v56);
					v58 = any(&v57);
					if v58 {
						v61 = v18.wrapping_add(1u32);
						(v17, v18, v19, v20, v21, v22) = (v57, v61, v43, v54, v55, v56);
						continue 'l1;
					} else {
						(v25, v26) = (v56, v55);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v1, v25);
		return bsl_r(v27, splat((0i64 as i32) as u32), v26);
	}
}

/// `merge_place_items_n`, called.
pub(super) unsafe fn i71801815fada7642(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v38: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14080);
		i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v15 = (((v10.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v19, v15);
		v22 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v26 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v38 = v26;
			break 'b3;
		}
	}
	return v38;
}

/// `merge_encwords_items`'s chunk of every lane.
pub(super) unsafe fn i71a25d93b0c67ec1(cx: Cx) {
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
	i167eaaaaeb9fee74(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_places_inner`, called.
pub(super) unsafe fn i71cfe0db0c71e066(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v115: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u32;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v221: u64;
	let mut v224: u32;
	let mut v225: R<4>;
	let mut v227: R<4>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v238: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(143360);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v115 = (cx.fp as u64).wrapping_add(19968);
				v116 = (cx.fp as u64).wrapping_add(26624);
				i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v103, v56, v70, v73, false);
				v118 = (cx.fp as u64).wrapping_add(145920);
				core::ptr::copy((v118 as u64) as *const u8, (v116 as u64) as *mut u8, 208);
				core::ptr::copy((v116 as u64) as *const u8, (v115 as u64) as *mut u8, 208);
				v122 = (((v116.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
				v124 = (((v116.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v125 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v126 = v70.wrapping_add(4u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v103, v56, v127);
				v129 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v103, v128, splat(v124 as u32));
				v131 = fla((cx.fp as u64).wrapping_add(129536), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(129536), &v103, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v103, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(35328).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v136 = (((v126 as u64)) as *const u32).read_unaligned();
				v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v103, v56, v136);
				v138 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v140 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v103, v56, v140);
				v142 = fla((cx.fp as u64).wrapping_add(126464), 64);
				cpyb((cx.fp as u64).wrapping_add(126464), (cx.fp as u64).wrapping_add(33280), &v103, 64);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(126464)) as *const u8, iota(0), 64);
				v146 = lda_u32(add64(v144, splat64(4u64 as u64)), v103);
				v147 = fla((cx.fp as u64).wrapping_add(40960), 104);
				i52731383dc0380b3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v103, v141, v115, v146);
				v149 = fla((cx.fp as u64).wrapping_add(152064), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(152064), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v103, 104);
				v153 = ld_u32(((cx.fp as u64).wrapping_add(40960).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v155 = ld_u32(((cx.fp as u64).wrapping_add(40960).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v157 = lda_u32(add64(v135, splat64(36u64 as u64)), v103);
				v159 = cne_r(v157, splat(0u32 as u32));
				v160 = bic_r(v103, v159);
				v161 = bsl_r(v160, v153, v155);
				v162 = i7ca2e0a95151121e(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v103, v122);
				cpyb((cx.fp as u64).wrapping_add(126464), (cx.fp as u64).wrapping_add(33280), &v103, 64);
				v164 = ld_u64(((cx.fp as u64).wrapping_add(126464)) as *const u8, iota(0), 64);
				v166 = lda_u32(add64(v164, splat64(4u64 as u64)), v103);
				v169 = clt_r(v84, mul_r(splat(v162 as u32), v166));
				v170 = and_r(v103, v169);
				v171 = any(&v170);
				if v171 {
					v174 = fla((cx.fp as u64).wrapping_add(44544), 472);
					i7e7927cd44631bb6(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v170, v115, v137);
					v176 = fla((cx.fp as u64).wrapping_add(163328), 472);
					cpyb((cx.fp as u64).wrapping_add(44544), (cx.fp as u64).wrapping_add(163328), &v170, 472);
					ic617dbcc4fb0a39d(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v170, splat64(v115 as u64), v137, v174, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(126464), (cx.fp as u64).wrapping_add(33280), &v103, 64);
				v182 = ld_u64(((cx.fp as u64).wrapping_add(126464)) as *const u8, iota(0), 64);
				v184 = lda_u32(add64(v182, splat64(0u64 as u64)), v103);
				v186 = clt_r(v84, v184);
				v187 = and_r(v103, v186);
				v188 = any(&v187);
				if v188 {
					i4c42a82334a45a58(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v187, splat64(v115 as u64), v125, v137, v84);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v193 = (cx.fp as u64).wrapping_add(59648);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v103, v115);
				v195 = (cx.fp as u64).wrapping_add(141824);
				core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 216);
				v197 = (((v193 as u64)) as *const u32).read_unaligned();
				v198 = (cx.fp as u64).wrapping_add(66560);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v103, v115);
				core::ptr::copy((v195 as u64) as *const u8, (v198 as u64) as *mut u8, 216);
				v202 = (((v198.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v203 = v197.wrapping_add(v202);
				cpyb((cx.fp as u64).wrapping_add(126464), (cx.fp as u64).wrapping_add(33280), &v103, 64);
				v205 = ld_u64(((cx.fp as u64).wrapping_add(126464)) as *const u8, iota(0), 64);
				v207 = lda_u32(add64(v205, splat64(4u64 as u64)), v103);
				v210 = clt_r(v84, mul_r(splat(v203 as u32), v207));
				v211 = and_r(v103, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((cx.fp as u64).wrapping_add(73472), 472);
					i7e7927cd44631bb6(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v211, v115, v137);
					v216 = fla((cx.fp as u64).wrapping_add(163328), 472);
					cpyb((cx.fp as u64).wrapping_add(73472), (cx.fp as u64).wrapping_add(163328), &v211, 472);
					ic0195e4da97770ea(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v211, v137, v138, v214, v161, v84);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v221 = (cx.fp as u64).wrapping_add(88576);
			i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v103, v115);
			core::ptr::copy((v195 as u64) as *const u8, (v221 as u64) as *mut u8, 216);
			v224 = (((v221 as u64)) as *const u32).read_unaligned();
			v225 = fla((cx.fp as u64).wrapping_add(95488), 472);
			i7e7927cd44631bb6(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v103, v115, v137);
			v227 = fla((cx.fp as u64).wrapping_add(163328), 472);
			cpyb((cx.fp as u64).wrapping_add(95488), (cx.fp as u64).wrapping_add(163328), &v103, 472);
			v230 = ld_u32(((cx.fp as u64).wrapping_add(95488).wrapping_add(228u64)) as *const u8, iota(0), 472);
			v234 = clt_r(v84, mul_r(splat(v224 as u32), add_r(v230, splat(1u32 as u32))));
			v235 = and_r(v103, v234);
			v236 = any(&v235);
			if v236 {
				v238 = fla((cx.fp as u64).wrapping_add(110592), 472);
				i7e7927cd44631bb6(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v235, v115, v137);
				cpyb((cx.fp as u64).wrapping_add(110592), (cx.fp as u64).wrapping_add(163328), &v235, 472);
				i1bbfc23d0c6a9b2b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v235, v137, v138, v238, v161, v84);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `state_live`, called.
pub(super) unsafe fn i71d243772d9d25c9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v15: R<2>;
	'b3: {
		v0 = k;
		v5 = idc8ab3b1850e5a90(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (cx.fp as u64).wrapping_add(6400);
			i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
			v10 = (cx.fp as u64).wrapping_add(18432);
			core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v12 = i3e71439e981eac44(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, v5, v8, a2);
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v15;
}

/// `ukl_sg_shuffle_up_u64`, called.
pub(super) unsafe fn i71e5eec69972b502(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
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

/// `packed_perm`, called.
pub(super) unsafe fn i723edf3c74333c29(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v11: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v53: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v11 as u64), v9);
			'l3: loop {
				v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
				v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
				v39 = ceq_r(splat(v37 as u32), a1);
				v40 = and_r(v29, v39);
				v41 = bsl_w(v40, splat64(v35 as u64), v31);
				v42 = orr_r(v32, v40);
				v43 = bic_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v53 = v30.wrapping_add(1u32);
					if v44 {
						if ((v53 < v26)) {
							(v29, v30, v31, v32) = (v43, v53, v41, v42);
							continue 'l3;
						} else {
							(v46, v47) = (v42, v41);
							break 'b4;
						}
					} else {
						(v46, v47) = (v42, v41);
						break 'b4;
					}
				} else {
					(v46, v47) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v9, splat64(v11 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `enc_sample`, called.
pub(super) unsafe fn i7246cb0978b8aa7d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v69: i64;
	let mut v70: i64;
	let mut v71: i64;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: bool;
	let mut v79: u64;
	let mut v115: u32;
	let mut v84: u32;
	let mut v85: i64;
	let mut v86: i64;
	let mut v87: i64;
	let mut v88: u32;
	let mut v89: u64;
	let mut v106: i64;
	let mut v107: i64;
	let mut v108: i64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v111: bool;
	let mut v122: u32;
	let mut v214: u32;
	let mut v125: i64;
	let mut v129: i64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v140: i64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: i64;
	let mut v158: i64;
	let mut v164: i64;
	let mut v170: i64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v177: u64;
	let mut v184: u32;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: u64;
	let mut v197: u64;
	let mut v199: bool;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	'b4: {
		v2 = k;
		v29 = a0.wrapping_add(240u64);
		v30 = (((v29 as u64)) as *const u64).read_unaligned();
		v31 = (cx.fp as u64).wrapping_add(12544);
		v32 = (cx.fp as u64).wrapping_add(15360);
		i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v30, a4);
		v34 = (cx.fp as u64).wrapping_add(29696);
		core::ptr::copy((v34 as u64) as *const u8, (v32 as u64) as *mut u8, 88);
		core::ptr::copy((v32 as u64) as *const u8, (v31 as u64) as *mut u8, 88);
		(((v31 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v38 = (cx.fp as u64).wrapping_add(12552);
		v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v38 as u64)) as *mut i64).write_unaligned(v39);
		v41 = (cx.fp as u64).wrapping_add(12560);
		(((v41 as u64)) as *mut i64).write_unaligned(v39);
		v43 = v31.wrapping_add(40u64);
		v44 = (!0u64);
		v45 = (cx.fp as u64).wrapping_add(26624);
		v46 = v45.wrapping_add(0u64);
		(((v46 as u64)) as *mut u64).write_unaligned(v44);
		v48 = v45.wrapping_add(8u64);
		(((v48 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v50 = (cx.fp as u64).wrapping_add(18176);
		core::ptr::copy((v45 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
		core::ptr::copy((v50 as u64) as *const u8, (v43 as u64) as *mut u8, 16);
		v53 = v31.wrapping_add(56u64);
		(((v46 as u64)) as *mut u64).write_unaligned(0u64);
		(((v48 as u64)) as *mut i64).write_unaligned(v39);
		v56 = (cx.fp as u64).wrapping_add(18688);
		core::ptr::copy((v45 as u64) as *const u8, (v56 as u64) as *mut u8, 16);
		core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
		v59 = (cx.fp as u64).wrapping_add(12616);
		(((v59 as u64)) as *mut u64).write_unaligned(0u64);
		v61 = (cx.fp as u64).wrapping_add(12624);
		(((v61 as u64)) as *mut u32).write_unaligned(0u32);
		v63 = (cx.fp as u64).wrapping_add(12628);
		v64 = if627d1aab616d47f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		(((v63 as u64)) as *mut u32).write_unaligned(v64);
		if ((0u32 < a3)) {
			(v68, v69, v70, v71, v72, v73) = (0u32, (9223372036854775807i64 as i64), v39, v39, 0u32, 0u64);
			'l3: loop {
				'b7: {
					v74 = v68.checked_div(128u32).unwrap_or(0);
					v75 = v74.wrapping_mul(128u32);
					v76 = v68.wrapping_add(256u32);
					v77 = (v76 < a3);
					if v77 {
						v115 = v76;
						break 'b7;
					} else {
						v115 = a3;
						break 'b7;
					}
				}
				'b11: {
					if ((v75 < v115)) {
						(v84, v85, v86, v87, v88, v89) = (v74, v69, v70, v71, v72, v73);
						'l10: loop {
							'b16: {
								v90 = (cx.fp as u64).wrapping_add(26112);
								core::ptr::copy((v29 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
								v92 = (cx.fp as u64).wrapping_add(26148);
								v93 = (((v92 as u64)) as *const u32).read_unaligned();
								v94 = (cx.fp as u64).wrapping_add(26200);
								v95 = (((v94 as u64)) as *const u32).read_unaligned();
								v101 = v93.wrapping_add(a1.wrapping_mul(v95).wrapping_add(v84).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
								v103 = a3.wrapping_sub(v84.wrapping_mul(128u32));
								if ((128u32 < v103)) {
									v122 = 128u32;
									break 'b16;
								} else {
									v122 = v103;
									break 'b16;
								}
							}
							'b23: {
								v125 = (((v30.wrapping_add(((v101 as u64))) as u64)) as *const i64).read_unaligned();
								v129 = (((v30.wrapping_add(((v101.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
								v130 = (cx.fp as u64).wrapping_add(20736);
								v134 = (((v30.wrapping_add(((v101.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v130 as u64)) as *mut u64).write_unaligned(v134);
								v136 = (cx.fp as u64).wrapping_add(20744);
								v140 = (((v30.wrapping_add(((v101.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v136 as u64)) as *mut i64).write_unaligned(v140);
								v142 = (cx.fp as u64).wrapping_add(21248);
								v146 = (((v30.wrapping_add(((v101.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v142 as u64)) as *mut u64).write_unaligned(v146);
								v148 = (cx.fp as u64).wrapping_add(21256);
								v152 = (((v30.wrapping_add(((v101.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v148 as u64)) as *mut i64).write_unaligned(v152);
								if ((v125 < v85)) {
									v158 = v125;
									break 'b23;
								} else {
									v158 = v85;
									break 'b23;
								}
							}
							'b26: {
								(((v31 as u64)) as *mut i64).write_unaligned(v158);
								if ((v129 > v86)) {
									v164 = v129;
									break 'b26;
								} else {
									v164 = v86;
									break 'b26;
								}
							}
							'b29: {
								(((v38 as u64)) as *mut i64).write_unaligned(v164);
								if ((v125 > v87)) {
									v170 = v125;
									break 'b29;
								} else {
									v170 = v87;
									break 'b29;
								}
							}
							(((v41 as u64)) as *mut i64).write_unaligned(v170);
							v172 = (cx.fp as u64).wrapping_add(21760);
							i0bff1cd8209a24ed(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v43, v130);
							v174 = (cx.fp as u64).wrapping_add(27648);
							core::ptr::copy((v174 as u64) as *const u8, (v172 as u64) as *mut u8, 16);
							core::ptr::copy((v172 as u64) as *const u8, (v43 as u64) as *mut u8, 16);
							v177 = (cx.fp as u64).wrapping_add(22272);
							ibda879da03b85e9f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v53, v142);
							core::ptr::copy((v174 as u64) as *const u8, (v177 as u64) as *mut u8, 16);
							core::ptr::copy((v177 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
							v184 = (((v30.wrapping_add(((v101.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
							v186 = v88.wrapping_add(((v184 & 65535u32)));
							(((v61 as u64)) as *mut u32).write_unaligned(v186);
							v188 = (v122 as u64);
							v189 = (v129 as u64);
							v192 = (v189.wrapping_sub(((v125 as u64))).leading_zeros() as u64);
							v197 = v89.wrapping_add(v188.wrapping_mul(((64u32.wrapping_sub(((v192 as u32))) as u64))));
							(((v59 as u64)) as *mut u64).write_unaligned(v197);
							v199 = any(&v2);
							if v199 {
								v201 = v84.wrapping_add(1u32);
								if v199 {
									'b36: {
										v204 = v201.wrapping_mul(128u32);
										if v77 {
											v209 = v76;
											break 'b36;
										} else {
											v209 = a3;
											break 'b36;
										}
									}
									if ((v204 < v209)) {
										(v84, v85, v86, v87, v88, v89) = (v201, v158, v164, v170, v186, v197);
										continue 'l10;
									} else {
										(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
										break 'b11;
									}
								} else {
									(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
									break 'b11;
								}
							} else {
								(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
								break 'b11;
							}
						}
					} else {
						(v106, v107, v108, v109, v110) = (v69, v70, v71, v72, v73);
						break 'b11;
					}
				}
				v111 = any(&v2);
				if v111 {
					v214 = v68.wrapping_add(2048u32);
					if v111 {
						if ((v214 < a3)) {
							(v68, v69, v70, v71, v72, v73) = (v214, v106, v107, v108, v109, v110);
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v79 = (cx.fp as u64).wrapping_add(23040);
	core::ptr::copy((v31 as u64) as *const u8, (v79 as u64) as *mut u8, 88);
	return ;
}

