//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i614643213882de0a(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v31: R<2>;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v133: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: u64;
	let mut v147: u64;
	let mut v150: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v166: u32;
	let mut v170: u32;
	let mut v174: u32;
	let mut v198: R<2>;
	let mut v219: u32;
	let mut v190: u32;
	let mut v194: u32;
	let mut v195: bool;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v221: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v207: bool;
	let mut v208: R<2>;
	let mut v211: u32;
	let mut v238: u32;
	let mut v243: u32;
	let mut v247: u32;
	let mut v248: bool;
	let mut v264: u32;
	let mut v251: u32;
	let mut v266: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v271: bool;
	let mut v256: u32;
	let mut v283: u32;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v351: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v353: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v293: bool;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v373: u32;
	let mut v391: R<2>;
	let mut v392: u32;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v403: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v414: u32;
	let mut v586: R<2>;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v304: u64;
	let mut v305: u32;
	let mut v383: u32;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v447: bool;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v310: u32;
	let mut v311: bool;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v449: bool;
	let mut v601: R<2>;
	let mut v602: u32;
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
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v316: u32;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v577: u32;
	let mut v620: u32;
	let mut v623: u32;
	let mut v627: u32;
	let mut v631: u32;
	let mut v1001: u64;
	let mut v1002: R<2>;
	let mut v1029: u64;
	let mut v1034: u64;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1042: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v452: R<2>;
	let mut v453: u32;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v669: R<2>;
	let mut v670: R<4>;
	let mut v671: R<2>;
	let mut v672: R<4>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v687: bool;
	let mut v326: bool;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v468: u32;
	let mut v469: u32;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v689: bool;
	let mut v1053: u64;
	let mut v1055: u32;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1061: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v993: u32;
	let mut v337: u64;
	let mut v338: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v493: bool;
	let mut v692: R<2>;
	let mut v693: u32;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v706: u32;
	let mut v711: u32;
	let mut v715: u32;
	let mut v716: u32;
	let mut v717: u32;
	let mut v343: u32;
	let mut v569: u32;
	let mut v499: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v514: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v744: bool;
	let mut v548: u32;
	let mut v552: u32;
	let mut v553: bool;
	let mut v556: R<2>;
	let mut v519: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v748: u64;
	let mut v749: u32;
	let mut v752: R<2>;
	let mut v753: u32;
	let mut v754: R<2>;
	let mut v566: R<2>;
	let mut v563: bool;
	let mut v564: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v524: R<2>;
	let mut v985: u32;
	let mut v755: bool;
	let mut v567: R<2>;
	let mut v529: R<2>;
	let mut v783: bool;
	let mut v757: R<2>;
	let mut v534: R<2>;
	let mut v787: R<2>;
	let mut v790: R<2>;
	let mut v758: R<2>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v772: u64;
	let mut v773: u32;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: u32;
	let mut v778: R<2>;
	let mut v779: u32;
	let mut v781: R<2>;
	let mut v539: R<2>;
	let mut v542: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: bool;
	let mut v818: R<2>;
	let mut v820: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v839: R<2>;
	let mut v841: R<2>;
	let mut v846: bool;
	let mut v803: u32;
	let mut v810: R<2>;
	let mut v951: R<2>;
	let mut v851: u32;
	let mut v852: u32;
	let mut v853: bool;
	let mut v856: R<2>;
	let mut v807: R<2>;
	let mut v811: R<2>;
	let mut v812: bool;
	let mut v939: R<2>;
	let mut v940: u32;
	let mut v866: R<2>;
	let mut v863: bool;
	let mut v864: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: bool;
	let mut v814: u32;
	let mut v941: R<2>;
	let mut v944: R<2>;
	let mut v949: R<2>;
	let mut v867: R<2>;
	let mut v870: R<2>;
	let mut v872: R<2>;
	let mut v878: R<2>;
	let mut v959: u32;
	let mut v879: bool;
	let mut v967: R<2>;
	let mut v969: R<4>;
	let mut v970: R<2>;
	let mut v980: bool;
	let mut v884: R<2>;
	let mut v886: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v904: R<2>;
	let mut v906: R<2>;
	let mut v914: R<2>;
	let mut v916: R<2>;
	let mut v924: R<2>;
	let mut v926: R<2>;
	let mut v932: R<2>;
	let mut v934: R<2>;
	v31 = k;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (fp as u64).wrapping_add(7936);
	v94 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(47616), v31);
	v96 = (fp as u64).wrapping_add(64512);
	core::ptr::copy((v96 as u64) as *const u8, (v93 as u64) as *mut u8, 176);
	v99 = ia215259217eebe44(cx, fp.wrapping_add(47616), v31, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v103 = i6506bd37c82c5674(cx, fp.wrapping_add(47616), v31, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v119 = v118.wrapping_add(360u64);
			v120 = (((v119 as u64)) as *const u32).read_unaligned();
			v121 = (v120 != 0u32);
			if v121 {
				v128 = v121;
				break 'b5;
			} else {
				v125 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v126 = (v125 != 0u32);
				v128 = v126;
				break 'b5;
			}
		}
		if v128 {
			return ;
		} else {
			v133 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(8u32) as u32), a28);
			v138 = (((v117.wrapping_add((((0u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v140 = cge_r(v133, splat(v138 as u32));
			v141 = and_r(v31, v140);
			v142 = bic_r(v31, v141);
			v143 = any(&v142);
			if v143 {
				'b14: {
					v145 = (fp as u64).wrapping_add(26880);
					i42a04ba904ef2a7c(cx, fp.wrapping_add(47616), v142, v93, v110);
					v147 = (fp as u64).wrapping_add(62464);
					core::ptr::copy((v147 as u64) as *const u8, (v145 as u64) as *mut u8, 216);
					v150 = (((v145.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v152 = (((v107.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v153 = if4d177b29973b08b(cx, fp.wrapping_add(47616), v142, v93, v152);
					v154 = iec780672dc8ebec8(cx, fp.wrapping_add(47616), v142, v93, v110);
					v156 = (((v153.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v157 = v153.wrapping_add(536u64);
					v158 = (((v157 as u64)) as *const u32).read_unaligned();
					if v143 {
						if ((0u32 < v154)) {
							v161 = 0u32;
							'l15: loop {
								'b25: {
									v163 = 2560u32.wrapping_add(24u32.wrapping_mul(v161));
									v166 = (((v153.wrapping_add(((v163 as u64))) as u64)) as *const u32).read_unaligned();
									v170 = (((v153.wrapping_add(((v163.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v174 = (((v153.wrapping_add(((v163.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v174 == 0u32)) {
										if ((v170 > 0u32)) {
											v190 = (((v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v166)) as u64))) as u64)) as *const u32).read_unaligned();
											v194 = (((v153.wrapping_add(((v190.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v195 = (v194 != 0u32);
											if v195 {
												v207 = ia0b503ca5bd77804(cx, fp.wrapping_add(47616), v142, v153, v190);
												v208 = bsl_r(v142, splat(if v207 { u32::MAX } else { 0 }), splat(if v195 { u32::MAX } else { 0 }));
												v198 = v208;
												break 'b25;
											} else {
												v198 = splat(if v195 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v198 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v198 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v201 = v153.wrapping_add(((v163.wrapping_add(8u32) as u64)));
								v202 = v198;
								v203 = bic_r(v142, v202);
								(((v201 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v203, splat(0u32 as u32), splat(1u32 as u32)))[last(&v142)] as u32));
								if v143 {
									v211 = v161.wrapping_add(1u32);
									if v143 {
										if ((v211 < v154)) {
											v161 = v211;
											continue 'l15;
										} else {
											break 'b14;
										}
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					if v143 {
						if ((0u32 < v154)) {
							v219 = 0u32;
							'l26: loop {
								'b42: {
									v221 = 2560u32.wrapping_add(24u32.wrapping_mul(v219));
									v224 = v153.wrapping_add(((v221.wrapping_add(8u32) as u64)));
									v225 = (((v224 as u64)) as *const u32).read_unaligned();
									if ((((v225 & 1u32)) != 0u32)) {
										v238 = (((v153.wrapping_add(((v221 as u64))) as u64)) as *const u32).read_unaligned();
										v243 = (((v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v238)) as u64))) as u64)) as *const u32).read_unaligned();
										v247 = (((v153.wrapping_add(((v243.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v248 = i0c1d066585f8bdbd(cx, fp.wrapping_add(49664), v142, v153, v154, v156, v247, v247);
										if v248 {
											v251 = (((v224 as u64)) as *const u32).read_unaligned();
											(((v224 as u64)) as *mut u32).write_unaligned(((v251 | 2u32)));
											break 'b42;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
								if v143 {
									v256 = v219.wrapping_add(1u32);
									if v143 {
										if ((v256 < v154)) {
											v219 = v256;
											continue 'l26;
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
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b37: {
					if v143 {
						if ((0u32 < v154)) {
							v264 = 0u32;
							'l43: loop {
								'b57: {
									v266 = 2560u32.wrapping_add(24u32.wrapping_mul(v264));
									v269 = v153.wrapping_add(((v266.wrapping_add(12u32) as u64)));
									v270 = (((v269 as u64)) as *const u32).read_unaligned();
									v271 = (v270 == 0u32);
									if v271 {
										v283 = (((v153.wrapping_add(((v266.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v285 = bsl_r(v142, splat(if ((v283 > 0u32)) { u32::MAX } else { 0 }), splat(if v271 { u32::MAX } else { 0 }));
										v288 = v285;
										break 'b57;
									} else {
										v288 = splat(if v271 { u32::MAX } else { 0 });
										break 'b57;
									}
								}
								'b70: {
									v289 = v288;
									v290 = and_r(v142, v289);
									v291 = any(&v290);
									if v291 {
										v293 = i82ee502eaa09d725(cx, fp.wrapping_add(47616), v290, v153, v154, v156, v264);
										v294 = bsl_r(v290, splat(if v293 { u32::MAX } else { 0 }), v288);
										v297 = v294;
										break 'b70;
									} else {
										v297 = v288;
										break 'b70;
									}
								}
								'b85: {
									v298 = v297;
									v299 = and_r(v142, v298);
									v300 = any(&v299);
									if v300 {
										v304 = v153.wrapping_add(((v266.wrapping_add(8u32) as u64)));
										v305 = (((v304 as u64)) as *const u32).read_unaligned();
										(((v304 as u64)) as *mut u32).write_unaligned(((v305 | 8u32)));
										break 'b85;
									} else {
										break 'b85;
									}
								}
								'b105: {
									v310 = (((v269 as u64)) as *const u32).read_unaligned();
									v311 = (v310 == 0u32);
									if v311 {
										v316 = (((v153.wrapping_add(((v266.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v318 = bsl_r(v142, splat(if ((v316 > 0u32)) { u32::MAX } else { 0 }), splat(if v311 { u32::MAX } else { 0 }));
										v321 = v318;
										break 'b105;
									} else {
										v321 = splat(if v311 { u32::MAX } else { 0 });
										break 'b105;
									}
								}
								'b123: {
									v322 = v321;
									v323 = and_r(v142, v322);
									v324 = any(&v323);
									if v324 {
										v326 = iebe095204e9d4913(cx, fp.wrapping_add(47616), v323, v153, v154, v156, v264);
										v327 = bsl_r(v323, splat(if v326 { u32::MAX } else { 0 }), v321);
										v330 = v327;
										break 'b123;
									} else {
										v330 = v321;
										break 'b123;
									}
								}
								'b141: {
									v331 = v330;
									v332 = and_r(v142, v331);
									v333 = any(&v332);
									if v333 {
										v337 = v153.wrapping_add(((v266.wrapping_add(8u32) as u64)));
										v338 = (((v337 as u64)) as *const u32).read_unaligned();
										(((v337 as u64)) as *mut u32).write_unaligned(((v338 | 16u32)));
										break 'b141;
									} else {
										break 'b141;
									}
								}
								if v143 {
									v343 = v264.wrapping_add(1u32);
									if v143 {
										if ((v343 < v154)) {
											v264 = v343;
											continue 'l43;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				'b54: {
					if v143 {
						if ((0u32 < v154)) {
							v351 = 0u32;
							'l58: loop {
								'b71: {
									v353 = 2560u32.wrapping_add(24u32.wrapping_mul(v351));
									v356 = v153.wrapping_add(((v353.wrapping_add(8u32) as u64)));
									v357 = (((v356 as u64)) as *const u32).read_unaligned();
									if ((((v357 & 8u32)) != 0u32)) {
										(((v153.wrapping_add(((v353.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b71;
									} else {
										v373 = (((v356 as u64)) as *const u32).read_unaligned();
										if ((((v373 & 16u32)) != 0u32)) {
											(((v153.wrapping_add(((v353.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(12u32);
											break 'b71;
										} else {
											break 'b71;
										}
									}
								}
								if v143 {
									v383 = v351.wrapping_add(1u32);
									if v143 {
										if ((v383 < v154)) {
											v351 = v383;
											continue 'l58;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b69: {
					if v143 {
						if ((0u32 < v154)) {
							(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401) = (v142, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l74: loop {
								'b88: {
									v403 = 2560u32.wrapping_add(24u32.wrapping_mul(v392));
									v406 = (((base_on(&v391, (v153.wrapping_add(((v403 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v410 = (((base_on(&v391, (v153.wrapping_add(((v403.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v414 = (((base_on(&v391, (v153.wrapping_add(((v403.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v414 != 0u32)) {
										(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
										break 'b88;
									} else {
										v447 = any(&v391);
										if v447 {
											v449 = i34c8e9d26b0ac1c4(cx, fp.wrapping_add(47616), v391, v153, v154, v156, v392);
											if v447 {
												if ((0u32 < v410)) {
													(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462) = (v391, 0u32, v393, v394, v395, v396, v397, v398, v399, v400, v401);
													'l118: loop {
														'b142: {
															'b136: {
																v468 = (((base_on(&v452, (v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v406.wrapping_add(v453))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v469 = i2f101c090d7a5ba4(cx, fp.wrapping_add(47616), v452, v153, v468);
																if v449 {
																	if ((v469 == 3u32)) {
																		(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v454, v455, v456, v457, v458, v459, v460, v461, v462);
																		break 'b142;
																	} else {
																		break 'b136;
																	}
																} else {
																	break 'b136;
																}
															}
															v493 = any(&v452);
															if v493 {
																'b160: {
																	if ((v469 == 0u32)) {
																		v499 = bsl_r(v452, add_r(v454, splat(1u32 as u32)), v454);
																		(v503, v504, v505, v506, v507, v508, v509, v510) = (v499, v455, v456, v457, v458, v459, v460, v461);
																		break 'b160;
																	} else {
																		if ((v469 == 1u32)) {
																			v514 = bsl_r(v452, add_r(v455, splat(1u32 as u32)), v455);
																			(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v514, v456, v457, v458, v459, v460, v461);
																			break 'b160;
																		} else {
																			if ((v469 == 2u32)) {
																				v519 = bsl_r(v452, add_r(v456, splat(1u32 as u32)), v456);
																				(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v519, v457, v458, v459, v460, v461);
																				break 'b160;
																			} else {
																				if ((v469 == 3u32)) {
																					v524 = bsl_r(v452, add_r(v457, splat(1u32 as u32)), v457);
																					(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v524, v458, v459, v460, v461);
																					break 'b160;
																				} else {
																					if ((v469 == 4u32)) {
																						v529 = bsl_r(v452, add_r(v458, splat(1u32 as u32)), v458);
																						(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v529, v459, v460, v461);
																						break 'b160;
																					} else {
																						if ((v469 == 5u32)) {
																							v534 = bsl_r(v452, add_r(v459, splat(1u32 as u32)), v459);
																							(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v458, v534, v460, v461);
																							break 'b160;
																						} else {
																							if ((v469 == 6u32)) {
																								v539 = bsl_r(v452, add_r(v460, splat(1u32 as u32)), v460);
																								(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v458, v459, v539, v461);
																								break 'b160;
																							} else {
																								v542 = bsl_r(v452, add_r(v461, splat(1u32 as u32)), v461);
																								(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v458, v459, v460, v542);
																								break 'b160;
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
																'b179: {
																	v511 = (v469 == 2u32);
																	if v511 {
																		'b185: {
																			v548 = (((v153.wrapping_add(((v468.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v552 = (((v153.wrapping_add(((v468.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v553 = (v548 == v552);
																			if v553 {
																				v566 = splat(if v553 { u32::MAX } else { 0 });
																				break 'b185;
																			} else {
																				v563 = i0c1d066585f8bdbd(cx, fp.wrapping_add(49664), v452, v153, v154, v156, v548, v552);
																				v564 = bsl_r(v452, splat(if v563 { u32::MAX } else { 0 }), splat(if v553 { u32::MAX } else { 0 }));
																				v566 = v564;
																				break 'b185;
																			}
																		}
																		v567 = bsl_r(v452, v566, splat(if v511 { u32::MAX } else { 0 }));
																		v556 = v567;
																		break 'b179;
																	} else {
																		v556 = splat(if v511 { u32::MAX } else { 0 });
																		break 'b179;
																	}
																}
																v557 = v556;
																v558 = and_r(v452, v557);
																v560 = bsl_r(v558, add_r(v462, splat(1u32 as u32)), v462);
																(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v503, v504, v505, v506, v507, v508, v509, v510, v560);
																break 'b142;
															} else {
																(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v454, v455, v456, v457, v458, v459, v460, v461, v462);
																break 'b142;
															}
														}
														v485 = bic_r(v452, v141);
														v486 = any(&v485);
														if v486 {
															v569 = v453.wrapping_add(1u32);
															if v486 {
																if ((v569 < v410)) {
																	(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462) = (v485, v569, v476, v477, v478, v479, v480, v481, v482, v483, v484);
																	continue 'l118;
																} else {
																	(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v476, v477, v478, v479, v480, v481, v482, v483, v484);
																	break 'b88;
																}
															} else {
																(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v476, v477, v478, v479, v480, v481, v482, v483, v484);
																break 'b88;
															}
														} else {
															(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v476, v477, v478, v479, v480, v481, v482, v483, v484);
															break 'b88;
														}
													}
												} else {
													(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
													break 'b88;
												}
											} else {
												(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
												break 'b88;
											}
										} else {
											(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
											break 'b88;
										}
									}
								}
								v443 = bic_r(v391, v141);
								v444 = any(&v443);
								if v444 {
									v577 = v392.wrapping_add(1u32);
									if v444 {
										if ((v577 < v154)) {
											(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401) = (v443, v577, v434, v435, v436, v437, v438, v439, v440, v441, v442);
											continue 'l74;
										} else {
											(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v434, v435, v436, v437, v438, v439, v440, v442, v441);
											break 'b69;
										}
									} else {
										(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v434, v435, v436, v437, v438, v439, v440, v442, v441);
										break 'b69;
									}
								} else {
									(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v434, v435, v436, v437, v438, v439, v440, v442, v441);
									break 'b69;
								}
							}
						} else {
							(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b69;
						}
					} else {
						(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b69;
					}
				}
				v426 = bic_r(v142, v141);
				v427 = any(&v426);
				if v427 {
					'b93: {
						v586 = add_r(splat(v158 as u32), mul_r(splat(4u32 as u32), v417));
						v588 = add_r(v586, mul_r(splat(4u32 as u32), v418));
						v590 = add_r(v588, mul_r(splat(4u32 as u32), v419));
						v592 = add_r(v590, mul_r(splat(4u32 as u32), v420));
						v594 = add_r(v592, mul_r(splat(4u32 as u32), v421));
						v596 = add_r(v594, mul_r(splat(4u32 as u32), v422));
						v598 = add_r(v596, mul_r(splat(4u32 as u32), v423));
						if v427 {
							if ((0u32 < v154)) {
								(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618) = (v426, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v424, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l102: loop {
									'b119: {
										v620 = 2560u32.wrapping_add(24u32.wrapping_mul(v602));
										v623 = (((base_on(&v601, (v153.wrapping_add(((v620 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v627 = (((base_on(&v601, (v153.wrapping_add(((v620.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v631 = (((base_on(&v601, (v153.wrapping_add(((v620.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v631 != 0u32)) {
											v669 = bsl_r(v601, add_r(v603, splat(1u32 as u32)), v603);
											v670 = i971bbe8b682c616e(cx, fp.wrapping_add(47616), v601, v93, v150, v602, 0u32);
											v671 = lo::<2, 4>(v670);
											v672 = i971bbe8b682c616e(cx, fp.wrapping_add(47616), v601, v93, v150, v602, 1u32);
											v673 = lo::<2, 4>(v672);
											v674 = ceq_r(v604, splat(0u32 as u32));
											v676 = orr_r(v674, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v671.0[r]), vreinterpretq_s32_u32(v605.0[r])); r += 1; } R(_o) }));
											v677 = ceq_r(v671, v605);
											v681 = orr_r(v676, and_r(v677, clt_r(v673, v606)));
											v682 = and_r(v601, v681);
											v683 = bsl_r(v682, v671, v605);
											v684 = bsl_r(v682, v673, v606);
											v685 = bsl_r(v682, splat(v631 as u32), v604);
											(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v669, v685, v683, v684, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
											break 'b119;
										} else {
											v687 = any(&v601);
											if v687 {
												v689 = i34c8e9d26b0ac1c4(cx, fp.wrapping_add(47616), v601, v153, v154, v156, v602);
												if v687 {
													if ((0u32 < v627)) {
														(v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705) = (v601, 0u32, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
														'l147: loop {
															'b174: {
																'b165: {
																	v706 = v623.wrapping_add(v693);
																	v711 = (((base_on(&v692, (v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v706)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v715 = (((base_on(&v692, (v153.wrapping_add(((v711.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v716 = v711.wrapping_add(48u32);
																	v717 = i2f101c090d7a5ba4(cx, fp.wrapping_add(47616), v692, v153, v711);
																	if v689 {
																		if ((v717 == 3u32)) {
																			(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705);
																			break 'b174;
																		} else {
																			break 'b165;
																		}
																	} else {
																		break 'b165;
																	}
																}
																v744 = any(&v692);
																if v744 {
																	v748 = v153.wrapping_add(((v711.wrapping_add(8u32) as u64)));
																	v749 = (((v748 as u64)) as *const u32).read_unaligned();
																	(v752, v753, v754) = (v692, 0u32, splat(4294967295u32 as u32));
																	'l184: loop {
																		'b198: {
																			v755 = any(&v752);
																			if v755 {
																				'b201: {
																					v783 = (v753 < 8u32);
																					if v783 {
																						v787 = bsl_r(v752, ceq_r(v754, splat(4294967295u32 as u32)), splat(if v783 { u32::MAX } else { 0 }));
																						v790 = v787;
																						break 'b201;
																					} else {
																						v790 = splat(if v783 { u32::MAX } else { 0 });
																						break 'b201;
																					}
																				}
																				v791 = v790;
																				v792 = and_r(v752, v791);
																				v793 = any(&v792);
																				if v793 {
																					'b217: {
																						if ((v749 != 0u32)) {
																							v803 = (((v153.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v753))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v803 == v749)) {
																								v807 = bsl_r(v792, splat(v753 as u32), v754);
																								v810 = v807;
																								break 'b217;
																							} else {
																								v810 = v754;
																								break 'b217;
																							}
																						} else {
																							v810 = v754;
																							break 'b217;
																						}
																					}
																					v811 = bic_r(v792, v141);
																					v812 = any(&v811);
																					if v812 {
																						v814 = v753.wrapping_add(1u32);
																						(v752, v753, v754) = (v811, v814, v810);
																						continue 'l184;
																					} else {
																						v757 = v810;
																						break 'b198;
																					}
																				} else {
																					v757 = v754;
																					break 'b198;
																				}
																			} else {
																				v757 = v754;
																				break 'b198;
																			}
																		}
																		'b206: {
																			v758 = bic_r(v692, v141);
																			if any(&v758) { (((v153.wrapping_add(((v711.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v757)[last(&v758)] as u32)); }
																			v763 = ceq_r(v757, splat(4294967295u32 as u32));
																			v764 = (v717 == 0u32);
																			v766 = and_r(v763, splat(if v764 { u32::MAX } else { 0 }));
																			v767 = and_r(v758, v766);
																			v769 = bsl_r(v767, add_r(v694, splat(1u32 as u32)), v694);
																			v772 = v153.wrapping_add(((v711.wrapping_add(28u32) as u64)));
																			v773 = (((base_on(&v758, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																			v775 = cgt_r(splat(v773 as u32), v695);
																			v776 = and_r(v758, v775);
																			v777 = (((base_on(&v776, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																			v778 = bsl_r(v776, splat(v777 as u32), v695);
																			v779 = i970536bf45044709(cx, fp.wrapping_add(47616), v758, v153, v711);
																			v781 = bsl_r(v758, add_r(v696, splat(v779 as u32)), v696);
																			if v764 {
																				v818 = bsl_r(v758, add_r(v697, splat(1u32 as u32)), v697);
																				v820 = add_r(splat(v158 as u32), mul_r(splat(4u32 as u32), v697));
																				{ let i = words2(v820); stj_u32(v758, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v818, v698, v699, v700, v701, v702, v703, v704, v705);
																				break 'b206;
																			} else {
																				if ((v717 == 1u32)) {
																					v839 = bsl_r(v758, add_r(v698, splat(1u32 as u32)), v698);
																					v841 = add_r(v586, mul_r(splat(4u32 as u32), v698));
																					{ let i = words2(v841); stj_u32(v758, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v839, v699, v700, v701, v702, v703, v704, v705);
																					break 'b206;
																				} else {
																					'b223: {
																						v846 = (v717 == 2u32);
																						if v846 {
																							'b229: {
																								v851 = (((base_on(&v758, (v153.wrapping_add(((v716.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v852 = (((base_on(&v758, (v748 as u64)) as u64)) as *const u32).read_unaligned();
																								v853 = (v851 == v852);
																								if v853 {
																									v866 = splat(if v853 { u32::MAX } else { 0 });
																									break 'b229;
																								} else {
																									v863 = i0c1d066585f8bdbd(cx, fp.wrapping_add(49664), v758, v153, v154, v156, v851, v852);
																									v864 = bsl_r(v758, splat(if v863 { u32::MAX } else { 0 }), splat(if v853 { u32::MAX } else { 0 }));
																									v866 = v864;
																									break 'b229;
																								}
																							}
																							v867 = bsl_r(v758, v866, splat(if v846 { u32::MAX } else { 0 }));
																							v856 = v867;
																							break 'b223;
																						} else {
																							v856 = splat(if v846 { u32::MAX } else { 0 });
																							break 'b223;
																						}
																					}
																					'b237: {
																						v857 = v856;
																						v858 = and_r(v758, v857);
																						v859 = bic_r(v758, v857);
																						v860 = any(&v858);
																						if v860 {
																							v870 = bsl_r(v858, add_r(v699, splat(1u32 as u32)), v699);
																							v872 = add_r(v588, mul_r(splat(4u32 as u32), v699));
																							{ let i = words2(v872); stj_u32(v858, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v878 = v870;
																							break 'b237;
																						} else {
																							v878 = v699;
																							break 'b237;
																						}
																					}
																					v879 = any(&v859);
																					if v879 {
																						if v846 {
																							v884 = bsl_r(v859, add_r(v700, splat(1u32 as u32)), v700);
																							v886 = add_r(v588, mul_r(splat(4u32 as u32), v700));
																							{ let i = words2(v886); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v884, v701, v702, v703, v704, v705);
																							break 'b206;
																						} else {
																							if ((v717 == 3u32)) {
																								v894 = bsl_r(v859, add_r(v701, splat(1u32 as u32)), v701);
																								v896 = add_r(v590, mul_r(splat(4u32 as u32), v701));
																								{ let i = words2(v896); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v894, v702, v703, v704, v705);
																								break 'b206;
																							} else {
																								if ((v717 == 4u32)) {
																									v904 = bsl_r(v859, add_r(v702, splat(1u32 as u32)), v702);
																									v906 = add_r(v592, mul_r(splat(4u32 as u32), v702));
																									{ let i = words2(v906); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v904, v703, v704, v705);
																									break 'b206;
																								} else {
																									if ((v717 == 5u32)) {
																										v914 = bsl_r(v859, add_r(v703, splat(1u32 as u32)), v703);
																										v916 = add_r(v594, mul_r(splat(4u32 as u32), v703));
																										{ let i = words2(v916); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v914, v704, v705);
																										break 'b206;
																									} else {
																										if ((v717 == 6u32)) {
																											v924 = bsl_r(v859, add_r(v704, splat(1u32 as u32)), v704);
																											v926 = add_r(v596, mul_r(splat(4u32 as u32), v704));
																											{ let i = words2(v926); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v703, v924, v705);
																											break 'b206;
																										} else {
																											v932 = bsl_r(v859, add_r(v705, splat(1u32 as u32)), v705);
																											v934 = add_r(v598, mul_r(splat(4u32 as u32), v705));
																											{ let i = words2(v934); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v703, v704, v932);
																											break 'b206;
																										}
																									}
																								}
																							}
																						}
																					} else {
																						(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v703, v704, v705);
																						break 'b206;
																					}
																				}
																			}
																		}
																		'b220: {
																			v836 = any(&v758);
																			if v836 {
																				if ((0u32 < v715)) {
																					(v939, v940) = (splat(v716 as u32), 0u32);
																					'l226: loop {
																						v941 = add_r(v939, splat(8u32 as u32));
																						v944 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v758, v941), 1);
																						v949 = bsl_r(v758, add_r(v939, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v944)))), v939);
																						if v836 {
																							v959 = v940.wrapping_add(1u32);
																							if v836 {
																								if ((v959 < v715)) {
																									(v939, v940) = (v949, v959);
																									continue 'l226;
																								} else {
																									v951 = v949;
																									break 'b220;
																								}
																							} else {
																								v951 = v949;
																								break 'b220;
																							}
																						} else {
																							v951 = v949;
																							break 'b220;
																						}
																					}
																				} else {
																					v951 = splat(v716 as u32);
																					break 'b220;
																				}
																			} else {
																				v951 = splat(v716 as u32);
																				break 'b220;
																			}
																		}
																		'b240: {
																			'b236: {
																				if ((v717 < 4u32)) {
																					if v689 {
																						break 'b240;
																					} else {
																						break 'b236;
																					}
																				} else {
																					break 'b236;
																				}
																			}
																			if ((v717 >= 4u32)) {
																				v980 = ib4c7a34c0d1e5999(cx, fp.wrapping_add(47616), v758, v153, v711);
																				if v980 {
																					break 'b240;
																				} else {
																					(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v769, v778, v781, v827, v828, v829, v830, v831, v832, v833, v834, v835);
																					break 'b174;
																				}
																			} else {
																				(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v769, v778, v781, v827, v828, v829, v830, v831, v832, v833, v834, v835);
																				break 'b174;
																			}
																		}
																		v967 = add_r(v951, splat(12u32 as u32));
																		v969 = add64(splat64(v153 as u64), cat_w(v967, R([vdupq_n_u32(0); 2])));
																		v970 = ld_u32(base_on(&v758, 0u64.wrapping_add((v153 as u64))), ix_on(v758, v967), 1);
																		{ let i = words2(v967); stj_u32(v758, orr_r(v970, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v769, v778, v781, v827, v828, v829, v830, v831, v832, v833, v834, v835);
																		break 'b174;
																	}
																} else {
																	(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705);
																	break 'b174;
																}
															}
															v736 = bic_r(v692, v141);
															v737 = any(&v736);
															if v737 {
																v985 = v693.wrapping_add(1u32);
																if v737 {
																	if ((v985 < v627)) {
																		(v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705) = (v736, v985, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																		continue 'l147;
																	} else {
																		(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																		break 'b119;
																	}
																} else {
																	(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																	break 'b119;
																}
															} else {
																(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																break 'b119;
															}
														}
													} else {
														(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
														break 'b119;
													}
												} else {
													(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
													break 'b119;
												}
											} else {
												(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
												break 'b119;
											}
										}
									}
									v665 = bic_r(v601, v141);
									v666 = any(&v665);
									if v666 {
										v993 = v602.wrapping_add(1u32);
										if v666 {
											if ((v993 < v154)) {
												(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618) = (v665, v993, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664);
												continue 'l102;
											} else {
												(v634, v635, v636, v637, v638, v639, v640) = (v649, v654, v653, v655, v650, v651, v652);
												break 'b93;
											}
										} else {
											(v634, v635, v636, v637, v638, v639, v640) = (v649, v654, v653, v655, v650, v651, v652);
											break 'b93;
										}
									} else {
										(v634, v635, v636, v637, v638, v639, v640) = (v649, v654, v653, v655, v650, v651, v652);
										break 'b93;
									}
								}
							} else {
								(v634, v635, v636, v637, v638, v639, v640) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b93;
							}
						} else {
							(v634, v635, v636, v637, v638, v639, v640) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b93;
						}
					}
					v641 = bic_r(v426, v141);
					v642 = any(&v641);
					if v642 {
						'b122: {
							v1001 = v153.wrapping_add(508u64);
							v1002 = i80afcbc3c5842d9d(cx, fp.wrapping_add(47616), v641, v153, v154);
							(((v1001 as u64)) as *mut u32).write_unaligned((words2(v1002)[last(&v641)] as u32));
							(((v153.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v634)[last(&v641)] as u32));
							(((v153.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v635)[last(&v641)] as u32));
							(((v153.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v417)[last(&v641)] as u32));
							(((v157 as u64)) as *mut u32).write_unaligned(v158);
							(((v153.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v641)] as u32));
							(((v153.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words2(v586)[last(&v641)] as u32));
							(((v153.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words2(v419)[last(&v641)] as u32));
							(((v153.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words2(v588)[last(&v641)] as u32));
							(((v153.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v641)] as u32));
							(((v153.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words2(v590)[last(&v641)] as u32));
							(((v153.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v636)[last(&v641)] as u32));
							(((v153.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words2(v424)[last(&v641)] as u32));
							(((v153.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words2(v637)[last(&v641)] as u32));
							v1029 = v153.wrapping_add(576u64);
							(((v1029 as u64)) as *mut u32).write_unaligned((words2(add_r(v421, v422))[last(&v641)] as u32));
							(((v153.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words2(v592)[last(&v641)] as u32));
							v1034 = v153.wrapping_add(592u64);
							(((v1034 as u64)) as *mut u32).write_unaligned((words2(add_r(v423, v425))[last(&v641)] as u32));
							(((v153.wrapping_add(596u64) as u64)) as *mut u32).write_unaligned((words2(v596)[last(&v641)] as u32));
							v1040 = cne_r(v638, splat(0u32 as u32));
							v1041 = and_r(v641, v1040);
							v1042 = any(&v1041);
							if v1042 {
								(((v153.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v638)[last(&v1041)] as u32));
								(((v153.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words2(v639)[last(&v1041)] as i32));
								(((v153.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v640)[last(&v1041)] as u32));
								break 'b122;
							} else {
								break 'b122;
							}
						}
						v1053 = v118.wrapping_add(412u64);
						v1055 = (((v153.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
						(((v1053 as u64)) as *mut u32).write_unaligned(v1055.wrapping_sub(320u32));
						v1059 = cne_r(v634, splat(0u32 as u32));
						v1060 = and_r(v641, v1059);
						v1061 = any(&v1060);
						if v1061 {
							(((v119 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v638))[last(&v1060)] as u32));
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
		}
	}
}

/// `phase_pscan`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i61aeb7e7cb91e7f0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: u32, a4: u64, a5: u64) {
	let mut v3: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v25: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v58: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v107: R<4>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v96: u32;
	v3 = k;
	v16 = lda_u64(a0, v3);
	v18 = lda_u32_o(add64(v16, splat64(0u64 as u64)), v3);
	(v20, v21, v22) = (v3, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v20);
			if v23 {
				v33 = clt_r(splat(v21 as u32), v18);
				v34 = and_r(v20, v33);
				v35 = any(&v34);
				if v35 {
					'b13: {
						v38 = add_r(splat(v21 as u32), a2);
						v40 = clt_r(v38, v18);
						v41 = and_r(v34, v40);
						v42 = bic_r(v34, v40);
						v43 = lda_u64(a0, v41);
						v45 = lda_u32(add64(a0, splat64(52u64 as u64)), v41);
						v46 = mul_r(splat(4u32 as u32), v38);
						v50 = lda_u32(add64(v43, cat_w(add_r(v45, v46), R([vdupq_n_u32(0); 2]))), v41);
						v51 = bsl_r(v42, splat(0u32 as u32), v50);
						v52 = fla((fp as u64).wrapping_add(4608), 8);
						v53 = fla((fp as u64).wrapping_add(4864), 4);
						if24a9ae422b448ba(cx, fp.wrapping_add(5632), v34, v51, a2, a3, a4);
						v55 = fla((fp as u64).wrapping_add(8704), 8);
						cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(8704), &v34, 8);
						v58 = any(&v41);
						if v58 {
							'b14: {
								v62 = cne_r(v51, splat(0u32 as u32));
								v63 = and_r(v41, v62);
								v64 = any(&v63);
								if v64 {
									v72 = lda_u64(a0, v63);
									v74 = lda_u32(add64(a0, splat64(56u64 as u64)), v63);
									v75 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
									sta_u32(add64(v72, cat_w(add_r(v74, mul_r(splat(4u32 as u32), add_r(v22, v75))), R([vdupq_n_u32(0); 2]))), v63, v38);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v84 = lda_u64(a0, v41);
							v86 = lda_u32(add64(a0, splat64(24u64 as u64)), v41);
							v89 = add64(v84, cat_w(add_r(v86, v46), R([vdupq_n_u32(0); 2])));
							v90 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
							sta_u32(v89, v41, sub_r(add_r(add_r(v22, v90), v51), splat(1u32 as u32)));
							break 'b13;
						} else {
							break 'b13;
						}
					}
					v67 = fla((fp as u64).wrapping_add(4612), 8);
					v68 = ld_u32(((fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
					v70 = bsl_r(v34, add_r(v22, v68), v22);
					if v35 {
						v96 = v21.wrapping_add(a3);
						(v20, v21, v22) = (v34, v96, v70);
						continue 'l1;
					} else {
						v25 = v70;
						break 'b6;
					}
				} else {
					v25 = v22;
					break 'b6;
				}
			} else {
				v25 = v22;
				break 'b6;
			}
		}
		v27 = cne_r(a2, splat(0u32 as u32));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			v99 = lda_u64(a0, v29);
			v101 = lda_u32(add64(a0, splat64(56u64 as u64)), v29);
			sta_u32_o(add64(v99, cat_w(add_r(v101, mul_r(splat(4u32 as u32), v25)), R([vdupq_n_u32(0); 2]))), v29, v18);
			v107 = lda_u64(a0, v29);
			sta_u32_o(add64(v107, splat64(20u64 as u64)), v29, v25);
			v111 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v112 = (v111 as u32);
			v113 = (words2(v25)[first(&v29) & 7] as u32);
			v114 = id54192af31e03537(cx, fp.wrapping_add(5632), v29, a1, a5, 1u32, v112, v113);
			return ;
		} else {
			return ;
		}
	}
}

/// `xt_full`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i61ef40108dfda8f6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u64, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: R<2>) {
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	v0 = k;
	v25 = (fp as u64).wrapping_add(9984);
	core::ptr::copy((a0 as u64) as *const u8, (v25 as u64) as *mut u8, 176);
	v27 = v25.wrapping_add(208u64);
	core::ptr::copy((a5 as u64) as *const u8, (v27 as u64) as *mut u8, 56);
	v29 = fla((fp as u64).wrapping_add(19456), 288);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(0u64), iota(0), 288), [(v25.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(208u64), iota(0), 288), [(v27 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(176u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(184u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(192u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(19456).wrapping_add(200u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(19456).wrapping_add(264u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(19456).wrapping_add(268u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(19456).wrapping_add(272u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(19456).wrapping_add(276u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(19456).wrapping_add(280u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a11, |j| (((fp as u64).wrapping_add(19456).wrapping_add(284u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `ch_is_agg`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6241d98bb20dc8c8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v9: R<4>;
	let mut v11: u32;
	v1 = k;
	v8 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v9 = i299e36266d815bf7(cx, fp.wrapping_add(8192), v1, a0, v8, a2, 4u32);
	v11 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
	return eq64(v9, splat64(((v11 as i64)) as u64));
}

/// `sk_vput`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i624b1e9436a558de(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = add_r(v9, splat(1u32 as u32));
				v13 = add64(splat64(a0 as u64), cat_w(v9, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v9); stj_u8(v2, splat(((((v10 | 128u64)) as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = add_r(v19, splat(1u32 as u32));
	v23 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
	stg_u8_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v19, 1, v2, splat(((v20 as u8)) as u32));
	return v21;
}

/// `k0_pass_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i627408af4c431ea6(cx: Cx) {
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
	iaa0eba35ad0ca7f6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_head_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i630c613cb4f913a0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `state_owner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i632e541b45969736(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v20: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, a1, splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((fp as u64).wrapping_add(8960), 80);
					ib456cca0e4dcbdbf(cx, fp.wrapping_add(12288), v25, a0, v12);
					v31 = fla((fp as u64).wrapping_add(20992), 80);
					cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(a2, v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(a2, v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `wv_rfits`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i633399f0b3f633d6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v28: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	(v20, v21, v22, v23) = (v2, 0u32, splat(if v17 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v31 = add64(a0, splat64(176u64 as u64));
				v32 = lda_u64(v31, v20);
				v36 = lda_u32(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v20);
				v38 = clt_r(splat(v21 as u32), v36);
				v39 = and_r(v20, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						v46 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v21))) as u32));
						v47 = lda_u64(v31, v39);
						v48 = cat_w(v46, R([vdupq_n_u32(0); 2]));
						v50 = lda_u32(add64(v47, v48), v39);
						v52 = ceq_r(v50, splat(3u32 as u32));
						v53 = and_r(v39, v52);
						v54 = bic_r(v39, v52);
						v55 = any(&v53);
						if v55 {
							v58 = i76a67fe81132699f(cx, fp.wrapping_add(11264), v53, a2, a3, splat(v21 as u32));
							v59 = lda_u64(v31, v53);
							v63 = lda_u32(add64(v59, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
							v66 = i76a67fe81132699f(cx, fp.wrapping_add(11264), v53, a2, a3, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
							v68 = ne64(v58, v66);
							v69 = and_r(v53, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v22);
							v71 = orr_r(v23, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v22, v23);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v54);
						if v76 {
							'b15: {
								v78 = lda_u64(v31, v54);
								v80 = lda_u32(add64(v78, v48), v54);
								v81 = ceq_r(v80, splat(2u32 as u32));
								v83 = orr_r(v81, ceq_r(v80, splat(4u32 as u32)));
								v85 = orr_r(v83, ceq_r(v80, splat(5u32 as u32)));
								v86 = v85;
								v87 = and_r(v54, v86);
								v88 = any(&v87);
								if v88 {
									v96 = i76a67fe81132699f(cx, fp.wrapping_add(11264), v87, a2, a3, splat(v21 as u32));
									v97 = i57744a225575adc0(cx, fp.wrapping_add(11264), v87, a0, v46);
									v99 = bsl_r(v87, ne64(v96, v97), v85);
									v102 = v99;
									break 'b15;
								} else {
									v102 = v85;
									break 'b15;
								}
							}
							v103 = v102;
							v104 = and_r(v54, v103);
							v105 = bsl_r(v104, splat(if false { u32::MAX } else { 0 }), v74);
							v106 = orr_r(v75, v104);
							(v91, v92) = (v106, v105);
							break 'b14;
						} else {
							(v91, v92) = (v75, v74);
							break 'b14;
						}
					}
					v93 = bic_r(v39, v91);
					v94 = any(&v93);
					if v94 {
						v108 = v21.wrapping_add(1u32);
						(v20, v21, v22, v23) = (v93, v108, v92, v91);
						continue 'l1;
					} else {
						(v26, v27) = (v91, v92);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v2, v26);
		return bsl_r(v28, splat(if true { u32::MAX } else { 0 }), v27);
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i635f89adb886d0bc(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v43: i64;
	let mut v45: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v80: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v94: R<4>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<2, 4>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
				v52 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = iaa5081ff43ef57fb(cx, fp.wrapping_add(3072), v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = iaa5081ff43ef57fb(cx, fp.wrapping_add(3072), v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
				v85 = iaa5081ff43ef57fb(cx, fp.wrapping_add(3072), v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<2, 4>(cat_w(v88, R([vdupq_n_u32(0); 2]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = i08936c4c2943e225(cx, fp.wrapping_add(0), v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `chains_place_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i63613a44bf6c304f(cx: Cx) {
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
	ic087f906c3459a4d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_count_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6396cf4b9531c5ed(cx: Cx) {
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
	i96aa4f1808139fbd(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_cmp`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i639933e69c86ddc6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v22: u64;
	let mut v28: R<4>;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19, v20) = (v1, 0u32, splat(v12 as u32), v7);
			'l3: loop {
				v22 = (((base_on(&v17, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
				v28 = i3bbef617f0432588(cx, fp.wrapping_add(4608), v17, a1, a2, ((((v22.wrapping_shr(((4u32.wrapping_mul(v18) as u64)) as u32) as u32)) & 15u32)));
				v29 = ia48e139383c72acc(cx, fp.wrapping_add(4608), v17, a0, v18);
				v31 = ne64(v28, splat64(v29 as u64));
				v32 = and_r(v17, v31);
				v34 = lt64s(v28, splat64(v29 as u64));
				v35 = bic_r(v32, v34);
				v37 = bsl_r(v32, bsl_r(v35, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v19);
				v38 = orr_r(v20, v32);
				v39 = bic_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v18.wrapping_add(1u32);
					if v40 {
						if ((v49 < a3)) {
							(v17, v18, v19, v20) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v7, splat(v12 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat((0i64 as i32) as u32), v43);
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i63ca2ff78e8bd158(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v52, v58);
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
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i63d4ed76c17fa5d3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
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
				v22 = i5ca7bb0157efcb52(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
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
					v43 = lda_u32_o(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v31);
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
			v34 = ie5c5050b2e1a04c2(cx, fp.wrapping_add(0), v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i63e912f4e83fab61(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v7: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u64;
	let mut v114: u64;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(24576), v7);
	v56 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ia215259217eebe44(cx, fp.wrapping_add(24576), v7, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i6506bd37c82c5674(cx, fp.wrapping_add(24576), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v7, v100);
			v102 = bic_r(v7, v101);
			v103 = any(&v102);
			if v103 {
				v105 = (fp as u64).wrapping_add(19968);
				v107 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v108 = if4d177b29973b08b(cx, fp.wrapping_add(24576), v102, v53, v107);
				v110 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v111 = (((v70 as u64)) as *const u32).read_unaligned();
				v112 = (fp as u64).wrapping_add(21760);
				i2eaf1d84988a9335(cx, fp.wrapping_add(24576), v102, v67, v108, 0u64, 2u32, v110, v111, 0u64);
				v114 = (fp as u64).wrapping_add(28160);
				core::ptr::copy((v114 as u64) as *const u8, (v105 as u64) as *mut u8, 56);
				v117 = i36f0026d67cac834(cx, fp.wrapping_add(24576), v102, v105, v93);
				v119 = ceq_r(v117, R([vdupq_n_u32(0); 2]));
				v120 = and_r(v102, v119);
				v121 = orr_r(v101, v120);
				v122 = bic_r(v102, v121);
				v123 = any(&v122);
				if v123 {
					v127 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v128 = if4d177b29973b08b(cx, fp.wrapping_add(24576), v122, v53, v127);
					v130 = { let b = bits(&v122); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v128.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
					v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v130));
					stg_u32_o((0u64.wrapping_add((v128 as u64))) as *mut u8, v132, 1, v122, v93);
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

/// `text_unicode`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i63f5cac03567e56f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v1: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v29: u8;
	let mut v34: u32;
	let mut v35: bool;
	let mut v24: u32;
	let mut v53: u8;
	let mut v55: bool;
	let mut v58: bool;
	let mut v84: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v46: bool;
	let mut v62: u32;
	let mut v79: u32;
	let mut v92: u32;
	let mut v115: bool;
	let mut v65: bool;
	let mut v98: u8;
	let mut v137: bool;
	let mut v135: bool;
	let mut v70: u8;
	let mut v72: bool;
	let mut v75: bool;
	let mut v105: u8;
	let mut v139: bool;
	let mut v110: u32;
	let mut v111: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v129: u32;
	let mut v131: u32;
	'b11: {
		'b12: {
			'b5: {
				v1 = k;
				v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v20 = (((a0 as u64)) as *const u64).read_unaligned();
				v21 = (((a1 as u64)) as *const u32).read_unaligned();
				if ((v21 < v19)) {
					v29 = (((v20.wrapping_add(((v21 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v29 as i32)) == (123i64 as i32))) {
						'b10: {
							v34 = v21.wrapping_add(1u32);
							v35 = (v34 < v19);
							if v35 {
								v53 = (((v20.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
								v55 = (((v53 as i32)) != (125i64 as i32));
								v58 = v55;
								break 'b10;
							} else {
								v58 = v35;
								break 'b10;
							}
						}
						'b18: {
							if v58 {
								v45 = v34;
								'l17: loop {
									v46 = any(&v1);
									if v46 {
										v62 = v45.wrapping_add(1u32);
										if v46 {
											'b41: {
												v65 = (v62 < v19);
												if v65 {
													v70 = (((v20.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
													v72 = (((v70 as i32)) != (125i64 as i32));
													v75 = v72;
													break 'b41;
												} else {
													v75 = v65;
													break 'b41;
												}
											}
											if v75 {
												v45 = v62;
												continue 'l17;
											} else {
												v48 = v62;
												break 'b18;
											}
										} else {
											v48 = v62;
											break 'b18;
										}
									} else {
										v48 = v45;
										break 'b18;
									}
								}
							} else {
								v48 = v34;
								break 'b18;
							}
						}
						if ((v48 < v19)) {
							v79 = v48.wrapping_add(1u32);
							(v38, v39, v40) = (v34, v48, v79);
							break 'b12;
						} else {
							(v38, v39, v40) = (v34, v48, v48);
							break 'b12;
						}
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			}
			v24 = i0851398e90a9c2ff(cx, fp.wrapping_add(3584), v1, v20, v21, v19, 4u32);
			if ((v24 == 4294967295u32)) {
				v84 = 4294967295u32;
				break 'b11;
			} else {
				(v38, v39, v40) = (v21, v24, v24);
				break 'b12;
			}
		}
		v41 = i209dd23451b4ade3(cx, fp.wrapping_add(3584), v1, v20, v38, v39);
		(((a1 as u64)) as *mut u32).write_unaligned(v40);
		if ((v41 == 4294967295u32)) {
			v84 = 4294967295u32;
			break 'b11;
		} else {
			'b27: {
				if ((v41 >= 55296u32)) {
					if ((v41 < 56320u32)) {
						v92 = v40.wrapping_add(1u32);
						if ((v92 < v19)) {
							v98 = (((v20.wrapping_add(((v40 as u64))) as u64)) as *const u8).read_unaligned();
							if ((((v98 as i32)) == (92i64 as i32))) {
								v105 = (((v20.wrapping_add(((v92 as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v105 as i32)) == (117i64 as i32))) {
									'b50: {
										v110 = v40.wrapping_add(2u32);
										v111 = i0851398e90a9c2ff(cx, fp.wrapping_add(3584), v1, v20, v110, v19, 4u32);
										if ((v111 == 4294967295u32)) {
											v120 = 4294967295u32;
											break 'b50;
										} else {
											v118 = i209dd23451b4ade3(cx, fp.wrapping_add(3584), v1, v20, v110, v111);
											v120 = v118;
											break 'b50;
										}
									}
									if ((v120 >= 56320u32)) {
										if ((v120 < 57344u32)) {
											(((a1 as u64)) as *mut u32).write_unaligned(v111);
											v129 = 65536u32.wrapping_add(v41.wrapping_sub(55296u32).wrapping_shl(10u32 as u32));
											v131 = v129.wrapping_add(v120.wrapping_sub(56320u32));
											v84 = v131;
											break 'b11;
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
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
			'b38: {
				v115 = (v41 < 55296u32);
				if v115 {
					v137 = v115;
					break 'b38;
				} else {
					v135 = (v41 >= 57344u32);
					if v135 {
						v139 = (v41 <= 1114111u32);
						v137 = v139;
						break 'b38;
					} else {
						v137 = v135;
						break 'b38;
					}
				}
			}
			if v137 {
				v84 = v41;
				break 'b11;
			} else {
				v84 = 4294967295u32;
				break 'b11;
			}
		}
	}
	return v84;
}

/// `room_of_room_of`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i63fd29dc8d4d7ca6(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i889479bb1af42e7b(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

