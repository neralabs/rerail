//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe extern "C" fn if88394bd1ba22eec(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	id61a63ee2e419770(cx, fp.wrapping_add(47616), v31[0], v31[1]);
	v96 = (fp as u64).wrapping_add(64512);
	core::ptr::copy((v96 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	core::ptr::copy((v94 as u64) as *const u8, (v93 as u64) as *mut u8, 176);
	v99 = i21caf6f2fed31640(cx, fp.wrapping_add(47616), v31[0], v31[1], a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v103 = i7ae4700ab417ae6a(cx, fp.wrapping_add(47616), v31[0], v31[1], v99);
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
					i236a1669afbe74aa(cx, fp.wrapping_add(47616), v142[0], v142[1], v93, v110);
					v147 = (fp as u64).wrapping_add(62464);
					core::ptr::copy((v147 as u64) as *const u8, (v145 as u64) as *mut u8, 216);
					v150 = (((v145.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v152 = (((v107.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v153 = ifb64803d849ff25c(cx, fp.wrapping_add(47616), v142[0], v142[1], v93, v152);
					v154 = if79c07d39ee8d36f(cx, fp.wrapping_add(47616), v142[0], v142[1], v93, v110);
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
												v207 = ie743a79a1ae80d14(cx, fp.wrapping_add(47616), v142[0], v142[1], v153, v190);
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
										v248 = i785cf321153153ae(cx, fp.wrapping_add(49664), v142[0], v142[1], v153, v154, v156, v247, v247);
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
										v293 = i736e6ff0e79f4da6(cx, fp.wrapping_add(47616), v290[0], v290[1], v153, v154, v156, v264);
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
										v326 = id137eb1cfd1a3c82(cx, fp.wrapping_add(47616), v323[0], v323[1], v153, v154, v156, v264);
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
											v449 = i03c2738628359660(cx, fp.wrapping_add(47616), v391[0], v391[1], v153, v154, v156, v392);
											if v447 {
												if ((0u32 < v410)) {
													(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462) = (v391, 0u32, v393, v394, v395, v396, v397, v398, v399, v400, v401);
													'l118: loop {
														'b142: {
															'b136: {
																v468 = (((base_on(&v452, (v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v406.wrapping_add(v453))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v469 = if5d831aea176d8e6(cx, fp.wrapping_add(47616), v452[0], v452[1], v153, v468);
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
																				v563 = i785cf321153153ae(cx, fp.wrapping_add(49664), v452[0], v452[1], v153, v154, v156, v548, v552);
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
											v670 = id825ee3d033af780(cx, fp.wrapping_add(47616), v601[0], v601[1], v93, v150, v602, 0u32);
											v671 = lo::<2, 4>(v670);
											v672 = id825ee3d033af780(cx, fp.wrapping_add(47616), v601[0], v601[1], v93, v150, v602, 1u32);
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
												v689 = i03c2738628359660(cx, fp.wrapping_add(47616), v601[0], v601[1], v153, v154, v156, v602);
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
																	v717 = if5d831aea176d8e6(cx, fp.wrapping_add(47616), v692[0], v692[1], v153, v711);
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
																			v779 = i845122a0d6174191(cx, fp.wrapping_add(47616), v758[0], v758[1], v153, v711);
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
																									v863 = i785cf321153153ae(cx, fp.wrapping_add(49664), v758[0], v758[1], v153, v154, v156, v851, v852);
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
																				v980 = i043bf9b0dd7d9011(cx, fp.wrapping_add(47616), v758[0], v758[1], v153, v711);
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
							v1002 = i5751e6b8259d43ea(cx, fp.wrapping_add(47616), v641[0], v641[1], v153, v154);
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

/// `wv_ends_here`, called.
pub(super) unsafe extern "C" fn if8894e0e96c85c6d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = { let c0: R<2> = splat(a3 as u32); i9d3c8b40de9f304e(cx, fp.wrapping_add(1536), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v19[0], v19[1], c0[0], c0[1]) };
	v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `clif_bloom_hash`, called.
pub(super) unsafe extern "C" fn if8af43e2f46016c2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

/// `part_at`, called.
pub(super) unsafe extern "C" fn if8d1f9fb1aa878a4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	v0 = k;
	v13 = lda_u64(a0, v0);
	v14 = add64(a0, splat64(56u64 as u64));
	v15 = lda_u32(v14, v0);
	v20 = lda_u32_o(add64(v13, cat_w(add_r(v15, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
	v21 = lda_u64(a0, v0);
	v22 = lda_u32(v14, v0);
	v28 = lda_u32_o(add64(v21, cat_w(add_r(v22, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v29 = lda_u64(a0, v0);
	v30 = add64(a0, splat64(48u64 as u64));
	v31 = lda_u32(v30, v0);
	v36 = lda_u32_o(add64(v29, cat_w(add_r(v31, mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v0);
	v37 = lda_u64(a0, v0);
	v38 = lda_u32(v30, v0);
	v43 = lda_u32_o(add64(v37, cat_w(add_r(v38, mul_r(splat(4u32 as u32), v28)), R([vdupq_n_u32(0); 2]))), v0);
	v44 = sub_r(v43, v36);
	v46 = sub_r(sub_r(v28, v20), v44);
	v47 = sub_r(v20, v36);
	v48 = fla((fp as u64).wrapping_add(3072), 4);
	{ let v = v20; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v28; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v36; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v44; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v46; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v47; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `blob_find`, called.
pub(super) unsafe extern "C" fn if8f039f5f2a5b5ff(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v4: R<2>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v59: R<2>;
	let mut v73: bool;
	let mut v84: bool;
	let mut v75: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v95: R<4>;
	let mut v97: u64;
	let mut v142: u64;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v106: u32;
	let mut v129: R<2>;
	'b3: {
		v4 = k;
		v132 = fla((fp as u64).wrapping_add(0), 4);
		v133 = (fp as u64).wrapping_add(0);
		v134 = a2.wrapping_sub(v133);
		v135 = add64(v132, splat64(v134 as u64));
		v136 = fla((fp as u64).wrapping_add(0), 4);
		v137 = (fp as u64).wrapping_add(0);
		v138 = a3.wrapping_sub(v137);
		v139 = add64(v136, splat64(v138 as u64));
		v10 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = fla((fp as u64).wrapping_add(6400), 376);
		v20 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		v21 = fla((fp as u64).wrapping_add(38144), 376);
		v22 = fla((fp as u64).wrapping_add(50176), 376);
		v23 = (l64(a0)[first(&v4) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			i16b847ef2c7bed2c(cx, fp.wrapping_add(74752), v4[0], v4[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
			v30 = fla((fp as u64).wrapping_add(92672), 376);
			cpyb((fp as u64).wrapping_add(50176), (fp as u64).wrapping_add(92672), &v4, 376);
			break 'b3;
		} else {
			i907f945bd575aafa(cx, fp.wrapping_add(74752), v4[0], v4[1], v23, a1[0], a1[1]);
			v34 = fla((fp as u64).wrapping_add(92672), 376);
			cpyb((fp as u64).wrapping_add(50176), (fp as u64).wrapping_add(92672), &v4, 376);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(50176), &v4, 376);
	v38 = fla((fp as u64).wrapping_add(38448), 376);
	stj_u32(v4, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 376)) as *mut u8);
	v40 = fla((fp as u64).wrapping_add(38424), 376);
	stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 376)) as *mut u8);
	v42 = fla((fp as u64).wrapping_add(38408), 376);
	stj_u64(v4, v20, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 376)) as *mut u8);
	v44 = fla((fp as u64).wrapping_add(62464), 376);
	cpyb((fp as u64).wrapping_add(62464), (fp as u64).wrapping_add(38144), &v4, 376);
	v46 = fla((fp as u64).wrapping_add(18432), 376);
	cpyb((fp as u64).wrapping_add(18432), (fp as u64).wrapping_add(62464), &v4, 376);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v4, 376);
	v49 = i49db7556fa0d32ca(cx, fp.wrapping_add(31744), v4[0], v4[1], v18[0], v18[1], v18[2], v18[3]);
	(v51, v52, v53, v54) = (v4, v49, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l4: loop {
		'b9: {
			v55 = any(&v51);
			if v55 {
				v63 = cne_r(v52, splat(4294967295u32 as u32));
				v64 = and_r(v51, v63);
				v65 = any(&v64);
				if v65 {
					(v70, v71, v72) = (v64, 1u32, splat(if true { u32::MAX } else { 0 }));
					'l10: loop {
						'b15: {
							v73 = any(&v70);
							if v73 {
								'b16: {
									v84 = (v71 < 4u32);
									if v84 {
										v87 = bsl_r(v70, v72, splat(if v84 { u32::MAX } else { 0 }));
										v90 = v87;
										break 'b16;
									} else {
										v90 = splat(if v84 { u32::MAX } else { 0 });
										break 'b16;
									}
								}
								v91 = v90;
								v92 = and_r(v70, v91);
								v93 = any(&v92);
								if v93 {
									v95 = { let c0: R<2> = splat(v71 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(31744), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v52[0], v52[1], c0[0], c0[1]) };
									v97 = ((v71 as u64)).wrapping_mul(8u64);
									v142 = v97.wrapping_shl(5u64 as u32);
									v99 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add((v142 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add((v142 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v101 = bsl_r(v92, eq64(v95, v99), v72);
									v102 = bic_r(v92, v53);
									v103 = any(&v102);
									if v103 {
										v106 = v71.wrapping_add(1u32);
										(v70, v71, v72) = (v102, v106, v101);
										continue 'l10;
									} else {
										v75 = v101;
										break 'b15;
									}
								} else {
									v75 = v72;
									break 'b15;
								}
							} else {
								v75 = v72;
								break 'b15;
							}
						}
						'b21: {
							v76 = bic_r(v64, v53);
							v78 = ceq_r(v75, R([vdupq_n_u32(0); 2]));
							v79 = and_r(v76, v78);
							v80 = bic_r(v76, v79);
							v81 = bic_r(v80, v53);
							v82 = any(&v81);
							if v82 {
								v109 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(31744), v81[0], v81[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v52[0], v52[1], c0[0], c0[1]) };
								{ let v = (lo::<2, 4>(v109)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v81, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v112 = add64(v139, splat64(128u64 as u64));
								v113 = { let c0: R<2> = splat(5u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(31744), v81[0], v81[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v52[0], v52[1], c0[0], c0[1]) };
								{ let v = (lo::<2, 4>(v113)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v81, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v116 = add64(v139, splat64(256u64 as u64));
								v117 = { let c0: R<2> = splat(6u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(31744), v81[0], v81[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v52[0], v52[1], c0[0], c0[1]) };
								{ let v = (lo::<2, 4>(v117)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v81, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v120 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v54);
								v121 = orr_r(v53, v81);
								(v124, v125) = (v121, v120);
								break 'b21;
							} else {
								(v124, v125) = (v53, v54);
								break 'b21;
							}
						}
						v126 = bic_r(v64, v124);
						v127 = any(&v126);
						if v127 {
							v129 = i49db7556fa0d32ca(cx, fp.wrapping_add(31744), v126[0], v126[1], v18[0], v18[1], v18[2], v18[3]);
							(v51, v52, v53, v54) = (v126, v129, v124, v125);
							continue 'l4;
						} else {
							(v57, v58) = (v124, v125);
							break 'b9;
						}
					}
				} else {
					(v57, v58) = (v53, v54);
					break 'b9;
				}
			} else {
				(v57, v58) = (v53, v54);
				break 'b9;
			}
		}
		v59 = bic_r(v4, v57);
		return bsl_r(v59, splat(if false { u32::MAX } else { 0 }), v58);
	}
}

/// `sk_label_put`, called.
pub(super) unsafe extern "C" fn if8f66ef7334bead1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			idc9c8c7917124dfa(cx, fp.wrapping_add(1536), v2[0], v2[1], a0);
			v17 = i981e926d5dbd5f7d(cx, fp.wrapping_add(1536), v2[0], v2[1], a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `wv_xbound`, called.
pub(super) unsafe extern "C" fn if8fedab47cb4fef9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	'b3: {
		v0 = k;
		v12 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v13 = i560179a4471b8967(cx, fp.wrapping_add(10240), v0[0], v0[1], a0, a1[0], a1[1]);
		v14 = add_r(a1, splat(12u32 as u32));
		v16 = add64(splat64(v12 as u64), cat_w(v14, R([vdupq_n_u32(0); 2])));
		v17 = ld_u32((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v0, v14), 1);
		v20 = ceq_r(and_r(v17, splat(536870912u32 as u32)), splat(0u32 as u32));
		v21 = and_r(v0, v20);
		v22 = bic_r(v0, v21);
		v23 = any(&v22);
		if v23 {
			v25 = ld_u32((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v22, v14), 1);
			v29 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
			v30 = bic_r(v22, v29);
			v31 = mul_r(splat(2u32 as u32), v13);
			v34 = bsl_r(v22, bsl_r(v30, add_r(v13, splat(1u32 as u32)), v31), v13);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v13;
			break 'b3;
		}
	}
	return v37;
}

/// `k0_pass_docs_inner`, called.
pub(super) unsafe extern "C" fn if94ee9da99637c1c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v12: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v118: R<2>;
	let mut v115: u32;
	let mut v116: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v153: bool;
	let mut v132: R<2>;
	let mut v157: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v166: R<4>;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: R<4>;
	let mut v173: R<4>;
	let mut v175: u32;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v192: u32;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v190: u32;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v193: R<4>;
	let mut v195: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u64;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v208: u64;
	let mut v209: u64;
	let mut v211: u64;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: u64;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: u64;
	let mut v224: u32;
	let mut v226: u32;
	let mut v227: u64;
	let mut v231: R<4>;
	let mut v232: R<2>;
	let mut v233: u64;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v271: bool;
	let mut v245: u32;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v273: R<2>;
	let mut v249: u64;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v258: u32;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v274: u32;
	let mut v260: u32;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	v12 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(14336);
	id61a63ee2e419770(cx, fp.wrapping_add(34816), v12[0], v12[1]);
	v69 = (fp as u64).wrapping_add(51712);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i21caf6f2fed31640(cx, fp.wrapping_add(34816), v12[0], v12[1], a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i7ae4700ab417ae6a(cx, fp.wrapping_add(34816), v12[0], v12[1], v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v92 = a29.wrapping_sub(v76);
			v93 = ceq_r(a30, splat(0u32 as u32));
			v94 = v93;
			v95 = and_r(v12, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v98 = a27.wrapping_add(0u64);
					v103 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v104 = (v92 >= v103);
					if v104 {
						v118 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v115 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v116 = (v115 != 0u32);
							if v116 {
								v131 = splat(if v116 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v127 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v129 = bsl_r(v95, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
								v131 = v129;
								break 'b13;
							}
						}
						v132 = bsl_r(v95, v131, splat(if v104 { u32::MAX } else { 0 }));
						v118 = v132;
						break 'b8;
					}
				}
				v119 = v118;
				v120 = bic_r(v95, v119);
				v122 = (words2(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 7] as u32);
				(((v98 as u64)) as *mut u32).write_unaligned(v122);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v109 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v110 = (v109 != 0u32);
		if v110 {
			return ;
		} else {
			v136 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v137 = ifb64803d849ff25c(cx, fp.wrapping_add(34816), v12[0], v12[1], v66, v136);
			v138 = (fp as u64).wrapping_add(34816);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = ifb64803d849ff25c(cx, fp.wrapping_add(41472), v12[0], v12[1], v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v145 = ifb64803d849ff25c(cx, fp.wrapping_add(34816), v12[0], v12[1], v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v153 = i03eb0679bee478b4(cx, fp.wrapping_add(34816), v12[0], v12[1], v91, 2u32, ((428u32.wrapping_add(4u32.wrapping_mul((((v147 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v153)) {
				return ;
			} else {
				'b18: {
					v157 = (v92 == 0u32);
					if v157 {
						v161 = v93;
						break 'b18;
					} else {
						v161 = splat(if v157 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b23: {
					v162 = v161;
					v163 = and_r(v12, v162);
					v164 = any(&v163);
					if v164 {
						'b25: {
							v166 = fla((fp as u64).wrapping_add(22016), 16);
							v168 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v169 = ifb64803d849ff25c(cx, fp.wrapping_add(34816), v163[0], v163[1], v66, v168);
							v170 = fla((fp as u64).wrapping_add(35072), 16);
							zrob((fp as u64).wrapping_add(35072), &v163, 16);
							stj_u64(v163, splat64(v169 as u64), |j| (((fp as u64).wrapping_add(35072)).wrapping_add(j as u64 * 16)) as *mut u8);
							v173 = fla((fp as u64).wrapping_add(35080), 16);
							v175 = (((v169.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							stj_u32(v163, splat(v175 as u32), |j| (((fp as u64).wrapping_add(35080)).wrapping_add(j as u64 * 16)) as *mut u8);
							v177 = fla((fp as u64).wrapping_add(35840), 16);
							cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(35072), &v163, 16);
							v179 = fla((fp as u64).wrapping_add(22528), 16);
							cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(35840), &v163, 16);
							cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(22528), &v163, 16);
							if v164 {
								v192 = 0u32;
								'l24: loop {
									'b31: {
										v193 = fla((fp as u64).wrapping_add(23296), 24);
										v195 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
										v198 = v195.wrapping_sub(4u32).wrapping_sub(8u32).wrapping_add(v192);
										v199 = (fp as u64).wrapping_add(24064);
										ibf680e1f47d83d6c(cx, fp.wrapping_add(34816), v163[0], v163[1], v145, v198);
										v201 = (fp as u64).wrapping_add(37376);
										core::ptr::copy((v201 as u64) as *const u8, (v199 as u64) as *mut u8, 24);
										cpy(at((fp as u64).wrapping_add(23296), iota(0), 24), [(v199 as u64); 8], &v163, 24);
										v204 = ie7a19492424129fe(cx, fp.wrapping_add(34816), v163[0], v163[1], v193[0], v193[1], v193[2], v193[3]);
										v205 = iabf0a70e1741d459(cx, fp.wrapping_add(34816), v163[0], v163[1], v166[0], v166[1], v166[2], v166[3], v193[0], v193[1], v193[2], v193[3], v204[0], v204[1], v204[2], v204[3]);
										if ((v192 == 7u32)) {
											v245 = 8u32;
											break 'b31;
										} else {
											if ((v192 == 6u32)) {
												v245 = 6u32;
												break 'b31;
											} else {
												v258 = v192.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0);
												v245 = v258;
												break 'b31;
											}
										}
									}
									v249 = v137.wrapping_add(((388u32.wrapping_add(4u32.wrapping_mul(v245)) as u64)));
									v251 = ceq_r(v205, splat(4294967295u32 as u32));
									v252 = bic_r(v163, v251);
									(((v249 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v252, v205, splat(0u32 as u32)))[last(&v163)] as u32));
									if v164 {
										v260 = v192.wrapping_add(1u32);
										if v164 {
											if ((v260 < 8u32)) {
												v192 = v260;
												continue 'l24;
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
						}
						v208 = (fp as u64).wrapping_add(23040);
						v209 = (fp as u64).wrapping_add(23808);
						ibf680e1f47d83d6c(cx, fp.wrapping_add(34816), v163[0], v163[1], v145, 104u32);
						v211 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v211 as u64) as *const u8, (v209 as u64) as *mut u8, 24);
						core::ptr::copy((v209 as u64) as *const u8, (v208 as u64) as *mut u8, 24);
						v214 = i1660c68c419d5f2b(cx, fp.wrapping_add(34816), v163[0], v163[1], v208);
						v215 = { let c0: R<4> = splat64(v208 as u64); iabf0a70e1741d459(cx, fp.wrapping_add(34816), v163[0], v163[1], v166[0], v166[1], v166[2], v166[3], c0[0], c0[1], c0[2], c0[3], v214[0], v214[1], v214[2], v214[3]) };
						v216 = v137.wrapping_add(424u64);
						v218 = ceq_r(v215, splat(4294967295u32 as u32));
						v219 = bic_r(v163, v218);
						(((v216 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v219, v215, splat(0u32 as u32)))[last(&v163)] as u32));
						v222 = (fp as u64).wrapping_add(24832);
						v224 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
						v226 = v224.wrapping_sub(33u32).wrapping_add(7u32);
						v227 = (fp as u64).wrapping_add(25600);
						ibf680e1f47d83d6c(cx, fp.wrapping_add(34816), v163[0], v163[1], v145, v226);
						core::ptr::copy((v211 as u64) as *const u8, (v227 as u64) as *mut u8, 24);
						core::ptr::copy((v227 as u64) as *const u8, (v222 as u64) as *mut u8, 24);
						v231 = i1660c68c419d5f2b(cx, fp.wrapping_add(34816), v163[0], v163[1], v222);
						v232 = { let c0: R<4> = splat64(v222 as u64); iabf0a70e1741d459(cx, fp.wrapping_add(34816), v163[0], v163[1], v166[0], v166[1], v166[2], v166[3], c0[0], c0[1], c0[2], c0[3], v231[0], v231[1], v231[2], v231[3]) };
						v233 = v137.wrapping_add(416u64);
						v235 = ceq_r(v232, splat(4294967295u32 as u32));
						v236 = bic_r(v163, v235);
						(((v233 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v236, v232, splat(0u32 as u32)))[last(&v163)] as u32));
						break 'b23;
					} else {
						break 'b23;
					}
				}
				v184 = fla((fp as u64).wrapping_add(22016), 176);
				v185 = fla((fp as u64).wrapping_add(27648), 176);
				ie6acdcf28e041602(cx, fp.wrapping_add(34816), v12[0], v12[1], v66, v142, v145, v92);
				v187 = fla((fp as u64).wrapping_add(47104), 176);
				cpyb((fp as u64).wrapping_add(27648), (fp as u64).wrapping_add(47104), &v12, 176);
				cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(27648), &v12, 176);
				v190 = i4628fac9ad5dbe3a(cx, fp.wrapping_add(34816), v12[0], v12[1], v66, v142, v92);
				(v268, v269, v270) = (v12, a30, splat(0u32 as u32));
				'l26: loop {
					'b36: {
						v271 = any(&v268);
						if v271 {
							v277 = clt_r(v269, splat(v190 as u32));
							v278 = and_r(v268, v277);
							v279 = any(&v278);
							if v279 {
								'b45: {
									v282 = cne_r(v269, splat(0u32 as u32));
									v283 = v282;
									v284 = and_r(v278, v283);
									v285 = any(&v284);
									if v285 {
										v288 = add64(v184, splat64(8u64 as u64));
										v289 = ld_u64(((fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v290 = add64(v184, splat64(40u64 as u64));
										v291 = ld_u64(((fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v292 = ibee7579649183392(cx, fp.wrapping_add(35840), v284[0], v284[1], v289[0], v289[1], v289[2], v289[3], v290[0], v290[1], v290[2], v290[3], v291[0], v291[1], v291[2], v291[3], v269[0], v269[1]);
										v294 = bsl_r(v284, ceq_r(v292, splat(0u32 as u32)), v282);
										v297 = v294;
										break 'b45;
									} else {
										v297 = v282;
										break 'b45;
									}
								}
								'b50: {
									v298 = v297;
									v299 = and_r(v278, v298);
									v300 = any(&v299);
									if v300 {
										v302 = ibd1579461b5029a5(cx, fp.wrapping_add(35840), v299[0], v299[1], v184[0], v184[1], v184[2], v184[3], v269[0], v269[1]);
										v303 = bsl_r(v299, v302, v297);
										v306 = v303;
										break 'b50;
									} else {
										v306 = v297;
										break 'b50;
									}
								}
								v307 = v306;
								v308 = bic_r(v278, v307);
								v311 = bsl_r(v278, add_r(v270, bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32))), v270);
								if v279 {
									v313 = add_r(v269, splat(a31 as u32));
									(v268, v269, v270) = (v278, v313, v311);
									continue 'l26;
								} else {
									v273 = v311;
									break 'b36;
								}
							} else {
								v273 = v270;
								break 'b36;
							}
						} else {
							v273 = v270;
							break 'b36;
						}
					}
					v274 = ie37235c5b47f07a6(cx, fp.wrapping_add(34816), v12[0], v12[1], v273[0], v273[1], a30[0], a30[1], a31, a27);
					if v96 {
						(((v137.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v92)) as u64))) as u64)) as *mut u32).write_unaligned(v274);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `ch_pv_step`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn if96168648d74a46c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v54: R<2>;
	let mut v61: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	'b3: {
		v3 = k;
		v19 = add64(a2, splat64(28u64 as u64));
		v20 = lda_u32(v19, v3);
		v21 = ceq_r(v20, splat(2u32 as u32));
		v22 = v21;
		v23 = and_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u32(add64(a2, splat64(32u64 as u64)), v23);
			v31 = lda_u32_o(add64(a1, cat_w(add_r(v27, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v23);
			v33 = bsl_r(v23, cne_r(v31, splat(0u32 as u32)), v21);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v21;
			break 'b3;
		}
	}
	'b7: {
		v37 = v36;
		v38 = and_r(v3, v37);
		v40 = ceq_r(a3, splat(0u32 as u32));
		v41 = and_r(v38, v40);
		v42 = bic_r(v38, v41);
		v44 = bsl_r(v42, sub_r(a3, splat(1u32 as u32)), a3);
		v45 = bic_r(v3, v41);
		v46 = any(&v45);
		if v46 {
			v48 = lda_u64(a2, v45);
			v49 = add64(a2, splat64(8u64 as u64));
			v50 = lda_u64(v49, v45);
			v51 = { let c0: R<2> = splat(if true { u32::MAX } else { 0 }); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); i91eba40d3f209566(cx, fp.wrapping_add(10240), v45[0], v45[1], a0[0], a0[1], a0[2], a0[3], v48[0], v48[1], v48[2], v48[3], v50[0], v50[1], v50[2], v50[3], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
			(v56, v57, v58, v59, v60) = (v45, v51, v41, v44, splat(4294967294u32 as u32));
			'l6: loop {
				'b12: {
					v61 = any(&v56);
					if v61 {
						v69 = cne_r(v57, splat(4294967295u32 as u32));
						v70 = and_r(v56, v69);
						v71 = any(&v70);
						if v71 {
							v74 = lda_u32(v19, v70);
							v76 = lda_u32(add64(a2, splat64(32u64 as u64)), v70);
							v77 = ic9c26c068afe588c(cx, fp.wrapping_add(10240), v70[0], v70[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v74[0], v74[1], v76[0], v76[1], v57[0], v57[1]);
							v79 = ceq_r(v77, R([vdupq_n_u32(0); 2]));
							v80 = and_r(v70, v79);
							v81 = bic_r(v70, v80);
							v82 = bic_r(v81, v58);
							v84 = ceq_r(v59, splat(0u32 as u32));
							v85 = and_r(v82, v84);
							v86 = bsl_r(v85, v57, v60);
							v87 = orr_r(v58, v85);
							v88 = bic_r(v82, v80);
							v89 = bic_r(v88, v87);
							v91 = bsl_r(v89, sub_r(v59, splat(1u32 as u32)), v59);
							v92 = bic_r(v70, v87);
							v93 = any(&v92);
							if v93 {
								v96 = lda_u64(a2, v92);
								v97 = lda_u64(v49, v92);
								v98 = add64(a0, splat64(180u64 as u64));
								v99 = lda_u32(v98, v92);
								v100 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(17920), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], v99[0], v99[1], v57[0], v57[1], c0[0], c0[1]) };
								v101 = lda_u32(v98, v92);
								v102 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(17920), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], v101[0], v101[1], v57[0], v57[1], c0[0], c0[1]) };
								v103 = { let c0: R<2> = splat(if false { u32::MAX } else { 0 }); i91eba40d3f209566(cx, fp.wrapping_add(10240), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], v96[0], v96[1], v96[2], v96[3], v97[0], v97[1], v97[2], v97[3], c0[0], c0[1], v100[0], v100[1], v100[2], v100[3], v102[0], v102[1], v102[2], v102[3]) };
								(v56, v57, v58, v59, v60) = (v92, v103, v87, v91, v86);
								continue 'l6;
							} else {
								(v63, v64) = (v87, v86);
								break 'b12;
							}
						} else {
							(v63, v64) = (v58, v60);
							break 'b12;
						}
					} else {
						(v63, v64) = (v58, v60);
						break 'b12;
					}
				}
				v65 = bic_r(v45, v63);
				v66 = bsl_r(v65, splat(4294967295u32 as u32), v64);
				v54 = v66;
				break 'b7;
			}
		} else {
			v54 = splat(4294967294u32 as u32);
			break 'b7;
		}
	}
	return v54;
}

/// `drop_parts_drop`'s chunk of every lane.
pub(super) unsafe fn if97a7cea559ec131(cx: Cx) {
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
	i1f0790f369043a9c(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `probe_may`, called.
pub(super) unsafe extern "C" fn if99b4d7cd6bd410e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v46: u32;
	let mut v50: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v36: R<2>;
	let mut v74: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v101: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v111: u32;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v140: R<2>;
	let mut v141: u32;
	let mut v142: R<4>;
	let mut v129: R<4>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v143: bool;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v169: u32;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v145: R<4>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v166: u32;
	v8 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v22 = false;
	v23 = iac68457e1027d9d1(cx, fp.wrapping_add(4096), v8[0], v8[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
	v24 = add64(v23, splat64(432u64 as u64));
	v26 = lda_u32(add64(v24, splat64(24u64 as u64)), v8);
	(v28, v29, v30, v31) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(splat(v29 as u32), v26);
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v46 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v50 = lda_u32(add64(v24, splat64(((v46.wrapping_add(4u32) as u64)) as u64)), v41);
					v55 = lda_u64(add64(v23, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64)) as u64)), v41);
					v58 = lda_u32(add64(v24, splat64(((v46 as u64)) as u64)), v41);
					v60 = cne_r(and_r(v58, splat(16u32 as u32)), splat(0u32 as u32));
					v61 = v60;
					v62 = and_r(v41, v61);
					v63 = add64(a0, splat64(304u64 as u64));
					v64 = lda_u32(v63, v62);
					v66 = and_r(v60, ceq_r(v50, v64));
					v68 = and_r(v66, ne64(v55, splat64(0u64 as u64)));
					(v71, v72, v73) = (v41, 0u32, v68);
					'l7: loop {
						'b12: {
							v74 = any(&v71);
							if v74 {
								v87 = and_r(clt_r(splat(v72 as u32), v50), v73);
								v88 = and_r(v71, v87);
								v89 = any(&v88);
								if v89 {
									v96 = lda_u8(add64(v24, splat64(((v46.wrapping_add(8u32).wrapping_add(v72) as u64)) as u64)), v88);
									v97 = v96;
									v99 = lda_u64(add64(a0, splat64(280u64 as u64)), v88);
									v101 = (4u32.wrapping_mul(v72) as u64);
									v106 = bsl_r(v88, ceq_r(v97, and_r((lo::<2, 4>(shr64(v99, (v101 as u32) % 64))), splat(15u32 as u32))), v73);
									v107 = bic_r(v88, v30);
									v108 = any(&v107);
									if v108 {
										v111 = v72.wrapping_add(1u32);
										(v71, v72, v73) = (v107, v111, v106);
										continue 'l7;
									} else {
										v76 = v106;
										break 'b12;
									}
								} else {
									v76 = v73;
									break 'b12;
								}
							} else {
								v76 = v73;
								break 'b12;
							}
						}
						'b19: {
							v77 = bic_r(v41, v30);
							v79 = ceq_r(v76, R([vdupq_n_u32(0); 2]));
							v80 = and_r(v77, v79);
							v81 = bic_r(v77, v80);
							v82 = bic_r(v81, v30);
							v83 = any(&v82);
							if v83 {
								'b21: {
									v114 = i459e79b43a08ab1d(cx, fp.wrapping_add(4096), v82[0], v82[1], a0[0], a0[1], a0[2], a0[3], 0u32);
									v115 = lda_u32(v63, v82);
									v117 = cgt_r(v115, splat(1u32 as u32));
									v118 = and_r(v82, v117);
									v119 = any(&v118);
									if v119 {
										(v140, v141, v142) = (v118, 0u32, splat64(2611923443488327891u64 as u64));
										'l20: loop {
											'b28: {
												v143 = any(&v140);
												if v143 {
													v151 = lda_u32(v63, v140);
													v153 = clt_r(splat(v141 as u32), v151);
													v154 = and_r(v140, v153);
													v155 = any(&v154);
													if v155 {
														v158 = i459e79b43a08ab1d(cx, fp.wrapping_add(4096), v154[0], v154[1], a0[0], a0[1], a0[2], a0[3], v141);
														v160 = i4037287f00aa27c2(cx, fp.wrapping_add(4096), v154[0], v154[1], 0u64, 0u32, v142[0], v142[1], v142[2], v142[3], v158[0], v158[1], v158[2], v158[3]);
														v161 = bsl_w(v154, v160, v142);
														v162 = bic_r(v154, v30);
														v163 = any(&v162);
														if v163 {
															v166 = v141.wrapping_add(1u32);
															(v140, v141, v142) = (v162, v166, v161);
															continue 'l20;
														} else {
															v145 = v161;
															break 'b28;
														}
													} else {
														v145 = v142;
														break 'b28;
													}
												} else {
													v145 = v142;
													break 'b28;
												}
											}
											v146 = bic_r(v118, v30);
											v147 = i37a17a5977486fba(cx, fp.wrapping_add(4096), v146[0], v146[1], 0u64, 0u32, v145[0], v145[1], v145[2], v145[3], 24301u64);
											v149 = bsl_w(v146, v147, v114);
											v129 = v149;
											break 'b21;
										}
									} else {
										v129 = v114;
										break 'b21;
									}
								}
								v130 = lo::<2, 4>(v55);
								v132 = ia0078430b1838a38(cx, fp.wrapping_add(4096), v82[0], v82[1], 0u64, 0u32, v129[0], v129[1], v129[2], v129[3]);
								v133 = ieaa0508650cf061b(cx, fp.wrapping_add(4096), v82[0], v82[1], v23[0], v23[1], v23[2], v23[3], v130[0], v130[1], v132[0], v132[1], v132[2], v132[3]);
								v135 = ceq_r(v133, splat(0u32 as u32));
								v136 = and_r(v82, v135);
								v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v31);
								v138 = orr_r(v30, v136);
								(v122, v123) = (v138, v137);
								break 'b19;
							} else {
								(v122, v123) = (v30, v31);
								break 'b19;
							}
						}
						v124 = bic_r(v41, v122);
						v125 = any(&v124);
						if v125 {
							v169 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31) = (v124, v169, v122, v123);
							continue 'l1;
						} else {
							(v34, v35) = (v122, v123);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v8, v34);
		return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
	}
}

/// `unheld_one`, called.
pub(super) unsafe extern "C" fn if9a32f0d01c1ba51(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v67: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v101: R<2>;
	let mut v103: u32;
	let mut v108: u64;
	let mut v104: R<4>;
	let mut v122: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = i4849051d1abe6aff(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, a1, a2[0], a2[1]);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = id85424c7ffd1f0f4(cx, fp.wrapping_add(9216), v24[0], v24[1], a0, a1, a2[0], a2[1], a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
								v58 = { let c0: R<2> = splat(0u32 as u32); i543c30cebb7cc633(cx, fp.wrapping_add(9216), v52[0], v52[1], a3, v57[0], v57[1], c0[0], c0[1]) };
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v67 = mul_r(splat(4u32 as u32), v57);
									v72 = ld_u32((0u64.wrapping_add((v66 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v61, v67), 1);
									v74 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = id85424c7ffd1f0f4(cx, fp.wrapping_add(9216), v47[0], v47[1], a0, a1, a2[0], a2[1], v103);
											ia07f5a77230c2271(cx, fp.wrapping_add(9216), v47[0], v47[1], a6, a7, v103, v104[0], v104[1], v104[2], v104[3]);
											if v48 {
												v122 = v103.wrapping_add(1u32);
												if v48 {
													if ((v122 < a4)) {
														v103 = v122;
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v108 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							(((a6.wrapping_add(((v108.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64))) as u64)) as *mut i32).write_unaligned((-1i64 as i32));
							iac984b88b34e0e75(cx, fp.wrapping_add(10752), v47[0], v47[1], a6, a7, (-1i64 as i32));
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `clif_rows_at`, called.
pub(super) unsafe extern "C" fn if9de8febf6267deb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v12 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = lda_u32_o(add64(a0, cat_w(v13, R([vdupq_n_u32(0); 2]))), v1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = { let c0: R<2> = add_r(v22, splat(a3.wrapping_mul(776u32) as u32)); i4f9c3aac0f62f46c(cx, fp.wrapping_add(3072), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], v12[0], v12[1], a2[0], a2[1]) };
	return v25;
}

