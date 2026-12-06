//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_encruns_items_inner`, called.
pub(super) unsafe fn ic87b3b5ff7e38e19(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i2fbc22fcd16baeb8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_run_key`, called.
pub(super) unsafe fn ic8b48053a400ca6d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: u32;
	v1 = k;
	v11 = add64(a0, splat64(176u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = icfc596e015fc57ce(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v12, a1);
	(v15, v16, v17) = (v1, 0u32, splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v22 = lda_u64(v11, v15);
				v26 = lda_u32(add64(v22, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v15);
				v29 = and_r(clt_r(splat(v16 as u32), v26), v17);
				v30 = and_r(v15, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v37 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-(((v16 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v38 = and_r(v30, v37);
						v39 = any(&v38);
						if v39 {
							v42 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a2, a3, splat(v16 as u32));
							v47 = i192557683c2da12f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v16))) as u32)));
							v49 = bsl_r(v38, eq64(v42, v47), v17);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v17;
							break 'b9;
						}
					}
					if v31 {
						v54 = v16.wrapping_add(1u32);
						(v15, v16, v17) = (v30, v54, v52);
						continue 'l1;
					} else {
						v20 = v52;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `chains_finish_inner`, called.
pub(super) unsafe fn ic8c1351cc4b06fdb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v59: R<2>;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v119: R<2>;
	let mut v124: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v147: R<2>;
	let mut v143: u32;
	let mut v145: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v160: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v174: R<2>;
	let mut v175: u32;
	let mut v176: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v199: u32;
	let mut v202: u32;
	let mut v206: u32;
	let mut v210: u32;
	let mut v211: bool;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u32;
	let mut v184: u32;
	let mut v185: u64;
	let mut v187: u64;
	let mut v260: R<2>;
	let mut v261: u32;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v262: bool;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v322: R<2>;
	let mut v323: u32;
	let mut v227: u32;
	let mut v231: u32;
	let mut v232: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v238: R<2>;
	let mut v271: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v277: bool;
	let mut v324: bool;
	let mut v250: bool;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v241: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: u32;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v281: u64;
	let mut v282: u32;
	let mut v287: u32;
	let mut v291: u32;
	let mut v292: u32;
	let mut v297: u32;
	let mut v301: u32;
	let mut v302: bool;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v372: R<2>;
	let mut v373: u32;
	let mut v255: R<2>;
	let mut v257: u32;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v333: u32;
	let mut v337: u32;
	let mut v338: bool;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v344: u32;
	let mut v346: bool;
	let mut v374: bool;
	let mut v311: u32;
	let mut v349: bool;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v385: u32;
	let mut v389: u32;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v409: R<2>;
	let mut v410: u32;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v319: u32;
	let mut v360: u64;
	let mut v361: u32;
	let mut v416: bool;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v369: u32;
	let mut v406: u32;
	let mut v431: u32;
	let mut v434: u32;
	let mut v438: u32;
	let mut v442: u32;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v451: bool;
	let mut v462: R<2>;
	let mut v463: u32;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v598: R<2>;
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
	let mut v469: bool;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v615: bool;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v590: u32;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: bool;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v482: u32;
	let mut v486: u32;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v500: u32;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v506: u32;
	let mut v632: u32;
	let mut v635: u32;
	let mut v639: u32;
	let mut v643: u32;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: bool;
	let mut v651: R<2>;
	let mut v652: i64;
	let mut v653: i32;
	let mut v654: i64;
	let mut v655: u32;
	let mut v656: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v972: u64;
	let mut v973: u32;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: bool;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v679: bool;
	let mut v693: R<2>;
	let mut v694: u32;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v1014: u64;
	let mut v1015: u32;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1021: bool;
	let mut v587: u32;
	let mut v527: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v703: bool;
	let mut v690: R<2>;
	let mut v691: bool;
	let mut v1023: u64;
	let mut v535: bool;
	let mut v538: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v969: u32;
	let mut v548: u64;
	let mut v550: u32;
	let mut v551: u64;
	let mut v555: u32;
	let mut v556: u64;
	let mut v560: u32;
	let mut v561: bool;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v567: R<2>;
	let mut v543: R<2>;
	let mut v546: R<2>;
	let mut v711: u32;
	let mut v716: u32;
	let mut v720: u32;
	let mut v721: u32;
	let mut v725: u32;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v739: u32;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v745: u32;
	let mut v573: u64;
	let mut v577: u32;
	let mut v580: bool;
	let mut v581: R<2>;
	let mut v584: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v585: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: bool;
	let mut v766: u64;
	let mut v768: u32;
	let mut v771: R<2>;
	let mut v772: u32;
	let mut v773: R<2>;
	let mut v966: u32;
	let mut v774: bool;
	let mut v802: bool;
	let mut v776: R<2>;
	let mut v806: R<2>;
	let mut v809: R<2>;
	let mut v777: R<2>;
	let mut v782: R<2>;
	let mut v783: bool;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v788: R<2>;
	let mut v791: u64;
	let mut v792: u32;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: u32;
	let mut v797: R<2>;
	let mut v798: u32;
	let mut v800: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: bool;
	let mut v838: R<2>;
	let mut v840: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v814: bool;
	let mut v929: R<2>;
	let mut v930: u32;
	let mut v931: R<2>;
	let mut v854: R<2>;
	let mut v856: R<2>;
	let mut v861: bool;
	let mut v822: u32;
	let mut v824: R<2>;
	let mut v827: R<2>;
	let mut v932: bool;
	let mut v863: u64;
	let mut v865: u64;
	let mut v869: u32;
	let mut v870: u64;
	let mut v872: u32;
	let mut v873: bool;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v879: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: bool;
	let mut v934: R<2>;
	let mut v885: u64;
	let mut v889: u32;
	let mut v892: bool;
	let mut v893: R<2>;
	let mut v896: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: bool;
	let mut v834: u32;
	let mut v942: R<2>;
	let mut v945: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v952: bool;
	let mut v897: R<2>;
	let mut v900: R<2>;
	let mut v902: R<2>;
	let mut v908: R<2>;
	let mut v955: u32;
	let mut v958: R<2>;
	let mut v960: R<4>;
	let mut v961: R<2>;
	let mut v909: bool;
	let mut v914: R<2>;
	let mut v916: R<2>;
	let mut v922: R<2>;
	let mut v924: R<2>;
	v28 = k;
	v59 = R([vdupq_n_u32(0); 2]);
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (cx.fp as u64).wrapping_add(7936);
	v92 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v94 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v94 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	core::ptr::copy((v92 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v97 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a5, a3, a27);
	if ((v97 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v101 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a5, a3, v97);
			v105 = a1.wrapping_add((((v97.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v108 = a2.wrapping_add(((v97.wrapping_mul(v89) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = a4.wrapping_add(v114);
			v116 = a5.wrapping_add(v114);
			v119 = add_r(splat(a27.wrapping_sub(v101).wrapping_mul(8u32) as u32), a28);
			v124 = (((v115.wrapping_add((((0u32.wrapping_add(v90) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v119, splat(v124 as u32));
			v126 = v125;
			v127 = bic_r(v28, v126);
			v128 = any(&v127);
			if v128 {
				'b8: {
					v131 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v132 = (v131 != 0u32);
					if v132 {
						v147 = splat(if v132 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v143 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v145 = bsl_r(v127, splat(if ((v143 != 0u32)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
						v147 = v145;
						break 'b8;
					}
				}
				v148 = bsl_r(v127, v147, v125);
				v135 = v148;
				break 'b7;
			} else {
				v135 = v125;
				break 'b7;
			}
		}
		v136 = v135;
		v137 = and_r(v28, v136);
		v138 = bic_r(v28, v137);
		v139 = any(&v138);
		if v139 {
			v151 = cne_r(v119, splat(0u32 as u32));
			v152 = and_r(v138, v151);
			v153 = orr_r(v137, v152);
			v154 = bic_r(v138, v153);
			v155 = any(&v154);
			if v155 {
				v158 = (cx.fp as u64).wrapping_add(26880);
				if090ee4e42f84352(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v108);
				v160 = (cx.fp as u64).wrapping_add(60928);
				core::ptr::copy((v160 as u64) as *const u8, (v158 as u64) as *mut u8, 216);
				v163 = (((v158.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
				v165 = (((v105.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v166 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v165);
				v167 = i9dbc3be66eec5dc3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v108);
				v169 = (((v166.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v170 = v166.wrapping_add(504u64);
				v171 = (((v170 as u64)) as *const u32).read_unaligned();
				(v174, v175) = (v154, 0u32);
				'l13: loop {
					'b18: {
						v176 = any(&v174);
						if v176 {
							v193 = splat(if ((v175 < v167)) { u32::MAX } else { 0 });
							v194 = and_r(v174, v193);
							v195 = any(&v194);
							if v195 {
								'b22: {
									v199 = 2784u32.wrapping_add(16u32.wrapping_mul(v175));
									v202 = (((v166.wrapping_add(((v199 as u64))) as u64)) as *const u32).read_unaligned();
									v206 = (((v166.wrapping_add(((v199.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v210 = (((v166.wrapping_add(((v199.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v211 = (v210 == 0u32);
									if v211 {
										v215 = bsl_r(v194, splat(if ((v206 > 0u32)) { u32::MAX } else { 0 }), splat(if v211 { u32::MAX } else { 0 }));
										v218 = v215;
										break 'b22;
									} else {
										v218 = splat(if v211 { u32::MAX } else { 0 });
										break 'b22;
									}
								}
								'b32: {
									v219 = v218;
									v220 = and_r(v194, v219);
									v221 = any(&v220);
									if v221 {
										'b37: {
											v227 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v202)) as u64))) as u64)) as *const u32).read_unaligned();
											v231 = (((v166.wrapping_add(((v227.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v232 = (v231 != 0u32);
											v233 = splat(if v232 { u32::MAX } else { 0 });
											v234 = and_r(v220, v233);
											v235 = any(&v234);
											if v235 {
												v250 = i1114f1cc1a99d2b5(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v234, v166, v227);
												v251 = bsl_r(v234, splat(if v250 { u32::MAX } else { 0 }), splat(if v232 { u32::MAX } else { 0 }));
												v254 = v251;
												break 'b37;
											} else {
												v254 = splat(if v232 { u32::MAX } else { 0 });
												break 'b37;
											}
										}
										v255 = bsl_r(v220, v254, splat(if false { u32::MAX } else { 0 }));
										v238 = v255;
										break 'b32;
									} else {
										v238 = splat(if false { u32::MAX } else { 0 });
										break 'b32;
									}
								}
								v241 = v166.wrapping_add(((v199.wrapping_add(8u32) as u64)));
								v242 = v238;
								v243 = bic_r(v194, v242);
								v245 = (words2(bsl_r(v243, splat(0u32 as u32), splat(1u32 as u32)))[first(&v194) & 7] as u32);
								(((v241 as u64)) as *mut u32).write_unaligned(v245);
								v247 = bic_r(v194, v153);
								v248 = any(&v247);
								if v248 {
									v257 = v175.wrapping_add(1u32);
									(v174, v175) = (v247, v257);
									continue 'l13;
								} else {
									break 'b18;
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					v178 = (cx.fp as u64).wrapping_add(37888);
					v179 = v166.wrapping_add(492u64);
					v180 = (((v179 as u64)) as *const u32).read_unaligned();
					v181 = v180.wrapping_add(7u32);
					v184 = ((v181 & ((!7u32)))).wrapping_add(0u32);
					v185 = (cx.fp as u64).wrapping_add(38656);
					i2988aab4408482f4(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v166, v167, v169, v184);
					v187 = (cx.fp as u64).wrapping_add(49152);
					core::ptr::copy((v187 as u64) as *const u8, (v185 as u64) as *mut u8, 24);
					core::ptr::copy((v185 as u64) as *const u8, (v178 as u64) as *mut u8, 24);
					i371925bfa767984b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v178);
					(v260, v261) = (v154, 0u32);
					'l21: loop {
						'b29: {
							v262 = any(&v260);
							if v262 {
								v265 = splat(if ((v261 < v167)) { u32::MAX } else { 0 });
								v266 = and_r(v260, v265);
								v267 = any(&v266);
								if v267 {
									'b40: {
										v271 = 2784u32.wrapping_add(16u32.wrapping_mul(v261));
										v274 = v166.wrapping_add(((v271.wrapping_add(8u32) as u64)));
										v275 = (((v274 as u64)) as *const u32).read_unaligned();
										v277 = (((v275 & 1u32)) != 0u32);
										if v277 {
											v281 = v166.wrapping_add(((v271 as u64)));
											v282 = (((v281 as u64)) as *const u32).read_unaligned();
											v287 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v282)) as u64))) as u64)) as *const u32).read_unaligned();
											v291 = (((v166.wrapping_add(((v287.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v292 = (((v281 as u64)) as *const u32).read_unaligned();
											v297 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v292)) as u64))) as u64)) as *const u32).read_unaligned();
											v301 = (((v166.wrapping_add(((v297.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v302 = i9d6092c8efbef820(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v266, v178, v291, v301, true);
											v303 = bsl_r(v266, splat(if v302 { u32::MAX } else { 0 }), splat(if v277 { u32::MAX } else { 0 }));
											v306 = v303;
											break 'b40;
										} else {
											v306 = splat(if v277 { u32::MAX } else { 0 });
											break 'b40;
										}
									}
									'b50: {
										v307 = v306;
										v308 = and_r(v266, v307);
										v309 = any(&v308);
										if v309 {
											v311 = (((v274 as u64)) as *const u32).read_unaligned();
											(((v274 as u64)) as *mut u32).write_unaligned(((v311 | 2u32)));
											break 'b50;
										} else {
											break 'b50;
										}
									}
									v316 = bic_r(v266, v153);
									v317 = any(&v316);
									if v317 {
										v319 = v261.wrapping_add(1u32);
										(v260, v261) = (v316, v319);
										continue 'l21;
									} else {
										(v322, v323) = (v154, 0u32);
										break 'b29;
									}
								} else {
									(v322, v323) = (v154, 0u32);
									break 'b29;
								}
							} else {
								(v322, v323) = (v154, 0u32);
								break 'b29;
							}
						}
						'l29: loop {
							'b43: {
								v324 = any(&v322);
								if v324 {
									v327 = splat(if ((v323 < v167)) { u32::MAX } else { 0 });
									v328 = and_r(v322, v327);
									v329 = any(&v328);
									if v329 {
										'b51: {
											v333 = 2784u32.wrapping_add(16u32.wrapping_mul(v323));
											v337 = (((v166.wrapping_add(((v333.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v338 = (v337 == 0u32);
											v339 = splat(if v338 { u32::MAX } else { 0 });
											v340 = and_r(v328, v339);
											v344 = (((base_on(&v340, (v166.wrapping_add(((v333.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v346 = (v338 & ((v344 > 0u32)));
											if v346 {
												v349 = ib9a1f2dbcc36ab42(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v328, v178, v323);
												v350 = bsl_r(v328, splat(if v349 { u32::MAX } else { 0 }), splat(if v346 { u32::MAX } else { 0 }));
												v353 = v350;
												break 'b51;
											} else {
												v353 = splat(if v346 { u32::MAX } else { 0 });
												break 'b51;
											}
										}
										'b62: {
											v354 = v353;
											v355 = and_r(v328, v354);
											v356 = any(&v355);
											if v356 {
												v360 = v166.wrapping_add(((v333.wrapping_add(8u32) as u64)));
												v361 = (((v360 as u64)) as *const u32).read_unaligned();
												(((v360 as u64)) as *mut u32).write_unaligned(((v361 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v366 = bic_r(v328, v153);
										v367 = any(&v366);
										if v367 {
											v369 = v323.wrapping_add(1u32);
											(v322, v323) = (v366, v369);
											continue 'l29;
										} else {
											(v372, v373) = (v154, 0u32);
											break 'b43;
										}
									} else {
										(v372, v373) = (v154, 0u32);
										break 'b43;
									}
								} else {
									(v372, v373) = (v154, 0u32);
									break 'b43;
								}
							}
							'l43: loop {
								'b54: {
									v374 = any(&v372);
									if v374 {
										v379 = splat(if ((v373 < v167)) { u32::MAX } else { 0 });
										v380 = and_r(v372, v379);
										v381 = any(&v380);
										if v381 {
											'b63: {
												v385 = 2784u32.wrapping_add(16u32.wrapping_mul(v373));
												v389 = (((v166.wrapping_add(((v385.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v392 = splat(if ((((v389 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v393 = and_r(v380, v392);
												v394 = any(&v393);
												if v394 {
													(((v166.wrapping_add(((v385.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v403 = bic_r(v380, v153);
											v404 = any(&v403);
											if v404 {
												v406 = v373.wrapping_add(1u32);
												(v372, v373) = (v403, v406);
												continue 'l43;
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
								i371925bfa767984b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v178);
								(v409, v410, v411, v412, v413, v414, v415) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l61: loop {
									'b72: {
										v416 = any(&v409);
										if v416 {
											v425 = splat(if ((v410 < v167)) { u32::MAX } else { 0 });
											v426 = and_r(v409, v425);
											v427 = any(&v426);
											if v427 {
												'b78: {
													v431 = 2784u32.wrapping_add(16u32.wrapping_mul(v410));
													v434 = (((v166.wrapping_add(((v431 as u64))) as u64)) as *const u32).read_unaligned();
													v438 = (((v166.wrapping_add(((v431.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v442 = (((v166.wrapping_add(((v431.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v444 = splat(if ((v442 != 0u32)) { u32::MAX } else { 0 });
													v445 = and_r(v426, v444);
													v446 = bic_r(v426, v445);
													v447 = bic_r(v446, v153);
													v448 = any(&v447);
													if v448 {
														v451 = i0042019939b27807(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v447, v178, v410);
														(v462, v463, v464, v465, v466, v467, v468) = (v447, 0u32, v411, v412, v413, v414, v415);
														'l77: loop {
															v469 = any(&v462);
															if v469 {
																v472 = splat(if ((v463 < v438)) { u32::MAX } else { 0 });
																v473 = and_r(v462, v472);
																v474 = any(&v473);
																if v474 {
																	'b103: {
																		'b99: {
																			v482 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v434.wrapping_add(v463))) as u64))) as u64)) as *const u32).read_unaligned();
																			v486 = (((v166.wrapping_add(((v482.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v488 = splat(if ((v486 == 0u32)) { u32::MAX } else { 0 });
																			v489 = and_r(v473, v488);
																			v490 = bic_r(v473, v489);
																			v492 = splat(if ((v486 == 2u32)) { u32::MAX } else { 0 });
																			v493 = and_r(v490, v492);
																			v494 = bsl_r(v493, splat(3u32 as u32), splat(0u32 as u32));
																			v495 = orr_r(v489, v493);
																			v496 = bic_r(v490, v495);
																			v500 = (((base_on(&v496, (v166.wrapping_add(((v482.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v502 = splat(if ((v500 == 4294967295u32)) { u32::MAX } else { 0 });
																			v503 = bic_r(v496, v502);
																			v506 = (words2(bsl_r(v496, bsl_r(v503, splat(2u32 as u32), splat(1u32 as u32)), v494))[first(&v473) & 7] as u32);
																			if v451 {
																				if ((v506 == 3u32)) {
																					(v515, v516, v517, v518, v519) = (v464, v465, v466, v467, v468);
																					break 'b103;
																				} else {
																					break 'b99;
																				}
																			} else {
																				break 'b99;
																			}
																		}
																		if v474 {
																			'b117: {
																				if ((v506 == 0u32)) {
																					v527 = bsl_r(v473, add_r(v464, splat(1u32 as u32)), v464);
																					(v531, v532, v533, v534) = (v527, v465, v466, v467);
																					break 'b117;
																				} else {
																					if ((v506 == 1u32)) {
																						v538 = bsl_r(v473, add_r(v465, splat(1u32 as u32)), v465);
																						(v531, v532, v533, v534) = (v464, v538, v466, v467);
																						break 'b117;
																					} else {
																						if ((v506 == 2u32)) {
																							v543 = bsl_r(v473, add_r(v466, splat(1u32 as u32)), v466);
																							(v531, v532, v533, v534) = (v464, v465, v543, v467);
																							break 'b117;
																						} else {
																							v546 = bsl_r(v473, add_r(v467, splat(1u32 as u32)), v467);
																							(v531, v532, v533, v534) = (v464, v465, v466, v546);
																							break 'b117;
																						}
																					}
																				}
																			}
																			'b132: {
																				v535 = (v506 == 2u32);
																				if v535 {
																					'b135: {
																						v548 = (cx.fp as u64).wrapping_add(46080);
																						core::ptr::copy((v178 as u64) as *const u8, (v548 as u64) as *mut u8, 24);
																						v550 = v482.wrapping_add(48u32);
																						v551 = (((v548 as u64)) as *const u64).read_unaligned();
																						v555 = (((v551.wrapping_add(((v550.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v556 = (((v548 as u64)) as *const u64).read_unaligned();
																						v560 = (((v556.wrapping_add(((v482.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v561 = (v555 == v560);
																						v562 = splat(if v561 { u32::MAX } else { 0 });
																						v563 = bic_r(v473, v562);
																						v564 = any(&v563);
																						if v564 {
																							v573 = (((v548 as u64)) as *const u64).read_unaligned();
																							v577 = (((v573.wrapping_add(((v550.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v580 = i9d6092c8efbef820(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v563, v548, v555, v560, ((((v577 & 255u32)) == 255u32)));
																							v581 = bsl_r(v563, splat(if v580 { u32::MAX } else { 0 }), splat(if v561 { u32::MAX } else { 0 }));
																							v584 = v581;
																							break 'b135;
																						} else {
																							v584 = splat(if v561 { u32::MAX } else { 0 });
																							break 'b135;
																						}
																					}
																					v585 = bsl_r(v473, v584, splat(if v535 { u32::MAX } else { 0 }));
																					v567 = v585;
																					break 'b132;
																				} else {
																					v567 = splat(if v535 { u32::MAX } else { 0 });
																					break 'b132;
																				}
																			}
																			v568 = v567;
																			v569 = and_r(v473, v568);
																			v571 = bsl_r(v569, add_r(v468, splat(1u32 as u32)), v468);
																			(v515, v516, v517, v518, v519) = (v531, v532, v533, v534, v571);
																			break 'b103;
																		} else {
																			(v515, v516, v517, v518, v519) = (v464, v465, v466, v467, v468);
																			break 'b103;
																		}
																	}
																	v520 = bic_r(v473, v153);
																	v521 = any(&v520);
																	if v521 {
																		v587 = v463.wrapping_add(1u32);
																		(v462, v463, v464, v465, v466, v467, v468) = (v520, v587, v515, v516, v517, v518, v519);
																		continue 'l77;
																	} else {
																		(v454, v455, v456, v457, v458) = (v515, v516, v517, v518, v519);
																		break 'b78;
																	}
																} else {
																	(v454, v455, v456, v457, v458) = (v464, v465, v466, v467, v468);
																	break 'b78;
																}
															} else {
																(v454, v455, v456, v457, v458) = (v464, v465, v466, v467, v468);
																break 'b78;
															}
														}
													} else {
														(v454, v455, v456, v457, v458) = (v411, v412, v413, v414, v415);
														break 'b78;
													}
												}
												v459 = bic_r(v426, v153);
												v460 = any(&v459);
												if v460 {
													v590 = v410.wrapping_add(1u32);
													(v409, v410, v411, v412, v413, v414, v415) = (v459, v590, v454, v455, v456, v457, v458);
													continue 'l61;
												} else {
													(v418, v419, v420, v421, v422) = (v454, v455, v456, v458, v457);
													break 'b72;
												}
											} else {
												(v418, v419, v420, v421, v422) = (v411, v412, v413, v415, v414);
												break 'b72;
											}
										} else {
											(v418, v419, v420, v421, v422) = (v411, v412, v413, v415, v414);
											break 'b72;
										}
									}
									if v155 {
										v594 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v418));
										v596 = add_r(v594, mul_r(splat(4u32 as u32), v419));
										v598 = add_r(v596, mul_r(splat(4u32 as u32), v420));
										(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v421, splat(0u32 as u32));
										'l79: loop {
											'b90: {
												v615 = any(&v601);
												if v615 {
													v626 = splat(if ((v602 < v167)) { u32::MAX } else { 0 });
													v627 = and_r(v601, v626);
													v628 = any(&v627);
													if v628 {
														'b100: {
															v632 = 2784u32.wrapping_add(16u32.wrapping_mul(v602));
															v635 = (((v166.wrapping_add(((v632 as u64))) as u64)) as *const u32).read_unaligned();
															v639 = (((v166.wrapping_add(((v632.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v643 = (((v166.wrapping_add(((v632.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v645 = splat(if ((v643 != 0u32)) { u32::MAX } else { 0 });
															v646 = and_r(v627, v645);
															v647 = any(&v646);
															if v647 {
																v651 = bsl_r(v646, add_r(v603, splat(1u32 as u32)), v603);
																v652 = ic95e62c6666aa99d(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v646, v91, v163, v602, 0u32);
																v653 = (v652 as i32);
																v654 = ic95e62c6666aa99d(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v646, v91, v163, v602, 1u32);
																v655 = (v654 as u32);
																v656 = ceq_r(v604, splat(0u32 as u32));
																v658 = orr_r(v656, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v653 as u32).0[r]), vreinterpretq_s32_u32(v605.0[r])))));
																v659 = ceq_r(splat(v653 as u32), v605);
																v663 = orr_r(v658, and_r(v659, clt_r(splat(v655 as u32), v606)));
																v664 = and_r(v646, v663);
																v665 = bsl_r(v664, splat(v653 as u32), v605);
																v666 = bsl_r(v664, splat(v655 as u32), v606);
																v667 = bsl_r(v664, splat(v643 as u32), v604);
																(v670, v671, v672, v673, v674) = (v646, v651, v667, v665, v666);
																break 'b100;
															} else {
																(v670, v671, v672, v673, v674) = (v59, v603, v604, v605, v606);
																break 'b100;
															}
														}
														'b114: {
															v675 = bic_r(v627, v670);
															v676 = bic_r(v675, v153);
															v677 = any(&v676);
															if v677 {
																v679 = i0042019939b27807(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v676, v178, v602);
																(v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v676, 0u32, v607, v608, v609, v610, v611, v612, v613, v614);
																'l113: loop {
																	v703 = any(&v693);
																	if v703 {
																		v706 = splat(if ((v694 < v639)) { u32::MAX } else { 0 });
																		v707 = and_r(v693, v706);
																		v708 = any(&v707);
																		if v708 {
																			'b139: {
																				'b138: {
																					v711 = v635.wrapping_add(v694);
																					v716 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v711)) as u64))) as u64)) as *const u32).read_unaligned();
																					v720 = (((v166.wrapping_add(((v716.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v721 = v716.wrapping_add(48u32);
																					v725 = (((v166.wrapping_add(((v716.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v727 = splat(if ((v725 == 0u32)) { u32::MAX } else { 0 });
																					v728 = and_r(v707, v727);
																					v729 = bic_r(v707, v728);
																					v731 = splat(if ((v725 == 2u32)) { u32::MAX } else { 0 });
																					v732 = and_r(v729, v731);
																					v733 = bsl_r(v732, splat(3u32 as u32), splat(0u32 as u32));
																					v734 = orr_r(v728, v732);
																					v735 = bic_r(v729, v734);
																					v739 = (((base_on(&v735, (v166.wrapping_add(((v716.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v741 = splat(if ((v739 == 4294967295u32)) { u32::MAX } else { 0 });
																					v742 = bic_r(v735, v741);
																					v745 = (words2(bsl_r(v735, bsl_r(v742, splat(2u32 as u32), splat(1u32 as u32)), v733))[first(&v707) & 7] as u32);
																					if v679 {
																						if ((v745 == 3u32)) {
																							(v754, v755, v756, v757, v758, v759, v760, v761) = (v695, v696, v697, v698, v699, v700, v701, v702);
																							break 'b139;
																						} else {
																							break 'b138;
																						}
																					} else {
																						break 'b138;
																					}
																				}
																				if v708 {
																					v766 = (v716.wrapping_add(8u32) as u64);
																					v768 = (((v166.wrapping_add(v766) as u64)) as *const u32).read_unaligned();
																					(v771, v772, v773) = (v707, 0u32, splat(4294967295u32 as u32));
																					'l144: loop {
																						'b149: {
																							v774 = any(&v771);
																							if v774 {
																								'b150: {
																									v802 = (v772 < 8u32);
																									if v802 {
																										v806 = bsl_r(v771, ceq_r(v773, splat(4294967295u32 as u32)), splat(if v802 { u32::MAX } else { 0 }));
																										v809 = v806;
																										break 'b150;
																									} else {
																										v809 = splat(if v802 { u32::MAX } else { 0 });
																										break 'b150;
																									}
																								}
																								v810 = v809;
																								v811 = and_r(v771, v810);
																								v812 = any(&v811);
																								if v812 {
																									'b163: {
																										v814 = (v768 != 0u32);
																										if v814 {
																											v822 = (((v166.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v772))) as u64))) as u64)) as *const u32).read_unaligned();
																											v824 = bsl_r(v811, splat(if ((v822 == v768)) { u32::MAX } else { 0 }), splat(if v814 { u32::MAX } else { 0 }));
																											v827 = v824;
																											break 'b163;
																										} else {
																											v827 = splat(if v814 { u32::MAX } else { 0 });
																											break 'b163;
																										}
																									}
																									v828 = v827;
																									v829 = and_r(v811, v828);
																									v830 = bsl_r(v829, splat(v772 as u32), v773);
																									v831 = bic_r(v811, v153);
																									v832 = any(&v831);
																									if v832 {
																										v834 = v772.wrapping_add(1u32);
																										(v771, v772, v773) = (v831, v834, v830);
																										continue 'l144;
																									} else {
																										v776 = v830;
																										break 'b149;
																									}
																								} else {
																									v776 = v773;
																									break 'b149;
																								}
																							} else {
																								v776 = v773;
																								break 'b149;
																							}
																						}
																						'b155: {
																							v777 = bic_r(v707, v153);
																							if any(&v777) { (((v166.wrapping_add(((v716.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v776)[last(&v777)] as u32)); }
																							v782 = ceq_r(v776, splat(4294967295u32 as u32));
																							v783 = (v745 == 0u32);
																							v785 = and_r(v782, splat(if v783 { u32::MAX } else { 0 }));
																							v786 = and_r(v777, v785);
																							v788 = bsl_r(v786, add_r(v695, splat(1u32 as u32)), v695);
																							v791 = v166.wrapping_add(((v716.wrapping_add(28u32) as u64)));
																							v792 = (((base_on(&v777, (v791 as u64)) as u64)) as *const u32).read_unaligned();
																							v794 = cgt_r(splat(v792 as u32), v696);
																							v795 = and_r(v777, v794);
																							v796 = (((base_on(&v795, (v791 as u64)) as u64)) as *const u32).read_unaligned();
																							v797 = bsl_r(v795, splat(v796 as u32), v696);
																							v798 = i17df702ad59833b0(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v777, v166, v716);
																							v800 = bsl_r(v777, add_r(v697, splat(v798 as u32)), v697);
																							if v783 {
																								v838 = bsl_r(v777, add_r(v698, splat(1u32 as u32)), v698);
																								v840 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v698));
																								{ let i = words2(v840); stj_u32(v777, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v847, v848, v849, v850, v851) = (v838, v699, v700, v701, v702);
																								break 'b155;
																							} else {
																								if ((v745 == 1u32)) {
																									v854 = bsl_r(v777, add_r(v699, splat(1u32 as u32)), v699);
																									v856 = add_r(v594, mul_r(splat(4u32 as u32), v699));
																									{ let i = words2(v856); stj_u32(v777, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v847, v848, v849, v850, v851) = (v698, v854, v700, v701, v702);
																									break 'b155;
																								} else {
																									'b168: {
																										v861 = (v745 == 2u32);
																										if v861 {
																											'b174: {
																												v863 = (cx.fp as u64).wrapping_add(46080);
																												if any(&v777) { core::ptr::copy((v178 as u64) as *const u8, (v863 as u64) as *mut u8, 24); }
																												v865 = (((base_on(&v777, (v863 as u64)) as u64)) as *const u64).read_unaligned();
																												v869 = (((base_on(&v777, (v865.wrapping_add(((v721.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v870 = (((base_on(&v777, (v863 as u64)) as u64)) as *const u64).read_unaligned();
																												v872 = (((base_on(&v777, (v870.wrapping_add(v766) as u64)) as u64)) as *const u32).read_unaligned();
																												v873 = (v869 == v872);
																												v874 = splat(if v873 { u32::MAX } else { 0 });
																												v875 = bic_r(v777, v874);
																												v876 = any(&v875);
																												if v876 {
																													v885 = (((v863 as u64)) as *const u64).read_unaligned();
																													v889 = (((v885.wrapping_add(((v721.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																													v892 = i9d6092c8efbef820(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v875, v863, v869, v872, ((((v889 & 255u32)) == 255u32)));
																													v893 = bsl_r(v875, splat(if v892 { u32::MAX } else { 0 }), splat(if v873 { u32::MAX } else { 0 }));
																													v896 = v893;
																													break 'b174;
																												} else {
																													v896 = splat(if v873 { u32::MAX } else { 0 });
																													break 'b174;
																												}
																											}
																											v897 = bsl_r(v777, v896, splat(if v861 { u32::MAX } else { 0 }));
																											v879 = v897;
																											break 'b168;
																										} else {
																											v879 = splat(if v861 { u32::MAX } else { 0 });
																											break 'b168;
																										}
																									}
																									'b181: {
																										v880 = v879;
																										v881 = and_r(v777, v880);
																										v882 = bic_r(v777, v880);
																										v883 = any(&v881);
																										if v883 {
																											v900 = bsl_r(v881, add_r(v700, splat(1u32 as u32)), v700);
																											v902 = add_r(v596, mul_r(splat(4u32 as u32), v700));
																											{ let i = words2(v902); stj_u32(v881, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v908 = v900;
																											break 'b181;
																										} else {
																											v908 = v700;
																											break 'b181;
																										}
																									}
																									v909 = any(&v882);
																									if v909 {
																										if v861 {
																											v914 = bsl_r(v882, add_r(v701, splat(1u32 as u32)), v701);
																											v916 = add_r(v596, mul_r(splat(4u32 as u32), v701));
																											{ let i = words2(v916); stj_u32(v882, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v847, v848, v849, v850, v851) = (v698, v699, v908, v914, v702);
																											break 'b155;
																										} else {
																											v922 = bsl_r(v882, add_r(v702, splat(1u32 as u32)), v702);
																											v924 = add_r(v598, mul_r(splat(4u32 as u32), v702));
																											{ let i = words2(v924); stj_u32(v882, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v847, v848, v849, v850, v851) = (v698, v699, v908, v701, v922);
																											break 'b155;
																										}
																									} else {
																										(v847, v848, v849, v850, v851) = (v698, v699, v908, v701, v702);
																										break 'b155;
																									}
																								}
																							}
																						}
																						(v929, v930, v931) = (v777, 0u32, splat(v721 as u32));
																						'l160: loop {
																							'b173: {
																								v932 = any(&v929);
																								if v932 {
																									v937 = splat(if ((v930 < v720)) { u32::MAX } else { 0 });
																									v938 = and_r(v929, v937);
																									v939 = any(&v938);
																									if v939 {
																										v942 = add_r(v931, splat(8u32 as u32));
																										v945 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v938, v942), 1);
																										v950 = bsl_r(v938, add_r(v931, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v945)))), v931);
																										v951 = bic_r(v938, v153);
																										v952 = any(&v951);
																										if v952 {
																											v955 = v930.wrapping_add(1u32);
																											(v929, v930, v931) = (v951, v955, v950);
																											continue 'l160;
																										} else {
																											v934 = v950;
																											break 'b173;
																										}
																									} else {
																										v934 = v931;
																										break 'b173;
																									}
																								} else {
																									v934 = v931;
																									break 'b173;
																								}
																							}
																							if v679 {
																								v958 = add_r(v934, splat(12u32 as u32));
																								v960 = add64(splat64(v166 as u64), cat_w(v958, R([vdupq_n_u32(0); 2])));
																								v961 = ld_u32(base_on(&v777, 0u64.wrapping_add((v166 as u64))), ix_on(v777, v958), 1);
																								{ let i = words2(v958); stj_u32(v777, orr_r(v961, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v754, v755, v756, v757, v758, v759, v760, v761) = (v788, v797, v800, v847, v848, v849, v850, v851);
																								break 'b139;
																							} else {
																								(v754, v755, v756, v757, v758, v759, v760, v761) = (v788, v797, v800, v847, v848, v849, v850, v851);
																								break 'b139;
																							}
																						}
																					}
																				} else {
																					(v754, v755, v756, v757, v758, v759, v760, v761) = (v695, v696, v697, v698, v699, v700, v701, v702);
																					break 'b139;
																				}
																			}
																			v762 = bic_r(v707, v153);
																			v763 = any(&v762);
																			if v763 {
																				v966 = v694.wrapping_add(1u32);
																				(v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v762, v966, v754, v755, v756, v757, v758, v759, v760, v761);
																				continue 'l113;
																			} else {
																				(v682, v683, v684, v685, v686, v687, v688, v689) = (v754, v755, v756, v757, v758, v759, v760, v761);
																				break 'b114;
																			}
																		} else {
																			(v682, v683, v684, v685, v686, v687, v688, v689) = (v695, v696, v697, v698, v699, v700, v701, v702);
																			break 'b114;
																		}
																	} else {
																		(v682, v683, v684, v685, v686, v687, v688, v689) = (v695, v696, v697, v698, v699, v700, v701, v702);
																		break 'b114;
																	}
																}
															} else {
																(v682, v683, v684, v685, v686, v687, v688, v689) = (v607, v608, v609, v610, v611, v612, v613, v614);
																break 'b114;
															}
														}
														v690 = bic_r(v627, v153);
														v691 = any(&v690);
														if v691 {
															v969 = v602.wrapping_add(1u32);
															(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614) = (v690, v969, v671, v672, v673, v674, v682, v683, v684, v685, v686, v687, v688, v689);
															continue 'l79;
														} else {
															(v617, v618, v619, v620, v621, v622, v623) = (v671, v683, v682, v684, v672, v673, v674);
															break 'b90;
														}
													} else {
														(v617, v618, v619, v620, v621, v622, v623) = (v603, v608, v607, v609, v604, v605, v606);
														break 'b90;
													}
												} else {
													(v617, v618, v619, v620, v621, v622, v623) = (v603, v608, v607, v609, v604, v605, v606);
													break 'b90;
												}
											}
											if v155 {
												'b108: {
													v972 = v166.wrapping_add(476u64);
													v973 = if55e88e683dd812e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v166, v167);
													(((v972 as u64)) as *mut u32).write_unaligned(v973);
													(((v166.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v617)[last(&v154)] as u32));
													(((v166.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v618)[last(&v154)] as u32));
													(((v166.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v154)] as u32));
													(((v170 as u64)) as *mut u32).write_unaligned(v171);
													(((v166.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v419)[last(&v154)] as u32));
													(((v166.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v594)[last(&v154)] as u32));
													(((v166.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v154)] as u32));
													(((v166.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v596)[last(&v154)] as u32));
													(((v166.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v422)[last(&v154)] as u32));
													(((v166.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v598)[last(&v154)] as u32));
													(((v166.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v619)[last(&v154)] as u32));
													(((v166.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v154)] as u32));
													(((v166.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v620)[last(&v154)] as u32));
													v1001 = cne_r(v621, splat(0u32 as u32));
													v1002 = and_r(v154, v1001);
													v1003 = any(&v1002);
													if v1003 {
														(((v166.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v621)[last(&v1002)] as u32));
														(((v166.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v622)[last(&v1002)] as i32));
														(((v166.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v623)[last(&v1002)] as u32));
														break 'b108;
													} else {
														break 'b108;
													}
												}
												v1014 = v116.wrapping_add(412u64);
												v1015 = (((v179 as u64)) as *const u32).read_unaligned();
												(((v1014 as u64)) as *mut u32).write_unaligned(v1015.wrapping_sub(320u32));
												v1019 = cne_r(v617, splat(0u32 as u32));
												v1020 = and_r(v154, v1019);
												v1021 = any(&v1020);
												if v1021 {
													v1023 = v116.wrapping_add(360u64);
													(((v1023 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v621))[last(&v1020)] as u32));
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

/// `runs_net`, called.
pub(super) unsafe fn ic8c40edbe40d4550(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(608u64 as u64)), v1);
			v18 = lda_u32(add64(a0, add64(v12, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v1);
			v19 = ic3c4cb46b5a0693f(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v18);
			v23 = v19;
			break 'b3;
		} else {
			v21 = i51b24a23e1d5330a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `rel_end`, called.
pub(super) unsafe fn ic8d575705eb9a92a(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: u64;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 7] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = id59c7ae05c93466d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `delta_runs_end`, called.
pub(super) unsafe fn ic8fc8abff3a457c0(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v6: R<2>;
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
		v16 = 1103u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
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
					v86 = i9905581bb15b74c9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0, v84);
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

/// `consolidate_ranges_items_inner`, called.
pub(super) unsafe fn ic9566f6c2fb12152(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i8d4932085d82c966(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ranged_get`, called.
pub(super) unsafe fn ic95c4482e3d84ee1(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v13: R<2>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: i64;
	let mut v39: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v70: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v87: R<4>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<2, 4>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
		v46 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v47 = and_r(a1, splat(4095u32 as u32));
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v52, add64(v45, cat_w(mul_r(v46, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = mul_r(splat(2u32 as u32), v46);
			v70 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(v66, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v75 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(add_r(v66, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v76 = v70;
			v78 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v80 = shlv64(v76, and_r(lo::<2, 4>(cat_w(v78, R([vdupq_n_u32(0); 2]))), splat(63)));
			v84 = bsl_w(v63, orr_r(v80, v75), v62);
			v87 = v84;
			break 'b6;
		} else {
			v87 = v62;
			break 'b6;
		}
	}
	return v87;
}

/// `state_get`, called.
#[inline(never)]
pub(super) unsafe fn ic95e62c6666aa99d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> i64 {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u64;
	let mut v8: u64;
	let mut v10: i64;
	v0 = k;
	v5 = i8e5ad355c52e57e6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = (cx.fp as u64).wrapping_add(6400);
	i6ba29d87f6fdf852(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = (cx.fp as u64).wrapping_add(18432);
	core::ptr::copy((v8 as u64) as *const u8, (v6 as u64) as *mut u8, 80);
	v10 = i50a04cf9355c2745(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, a3);
	return v10;
}

/// `consolidate_passes`'s chunk of every lane.
pub(super) unsafe fn ic96f4a0b3be1cd6f(cx: Cx) {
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
	i341bc10e0c2d97e7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_none`, called.
pub(super) unsafe fn ic978fda851c43683(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 368);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 368), [(a0 as u64); 8], &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6196), 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6200), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6204), 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6192), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6208), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6212), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6216), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6220), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6224), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6228), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6240), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6248), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6064), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6184), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6188), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6152), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(6160), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(6168), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(6176), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(17920), 368);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(5888), &v3, 368);
	return ;
}

/// `rel_seal`, called.
pub(super) unsafe fn ic988518b04cff925(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v38: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v16 = a0.wrapping_add(((a1 as u64))).wrapping_add(16u64);
		v17 = (a2 == 4294967295u32);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = a2;
			break 'b3;
		}
	}
	'b6: {
		(((v16 as u64)) as *mut u16).write_unaligned(((v21 as u16)));
		v26 = a0.wrapping_add(((a1.wrapping_add(32u32) as u64)));
		if v17 {
			v30 = 0u32;
			break 'b6;
		} else {
			v30 = 1u32;
			break 'b6;
		}
	}
	(((v26 as u64)) as *mut u32).write_unaligned(v30);
	(((a0.wrapping_add(((a1.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	v38 = a0.wrapping_add(((a1.wrapping_add(12u32) as u64)));
	v43 = (((a0.wrapping_add(((a1.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v43);
	v47 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
	v48 = (((v47 as u64)) as *const u32).read_unaligned();
	(((v47 as u64)) as *mut u32).write_unaligned(((v48 | 1u32)));
	return ;
}

/// `rl_cell`, called.
#[inline(never)]
pub(super) unsafe fn ic9a580eec4a9b120(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: u32, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<4>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = ie2ceaedc25d7e5f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = ifb16adb325e65b66(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = i813b1f2f0f81b26f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let i = words2(iota(0)); stj_u64(v31, v44, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v55 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v56 = ife042dcefe068bbf(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v76 = if6d65bf4d697eda9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v75);
				v77 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v78 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v82 = lda_u32(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 2])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `docs_of_docs_of_inner`, called.
pub(super) unsafe fn ic9ae5f885d697054(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v14: R<2>;
	let mut v59: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v77: u32;
	let mut v81: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: u64;
	let mut v108: u32;
	let mut v109: bool;
	let mut v123: R<2>;
	let mut v120: u32;
	let mut v121: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: u32;
	let mut v136: R<2>;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v140: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v137: R<2>;
	let mut v158: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v184: u64;
	let mut v185: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v407: u64;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v411: u64;
	let mut v412: u32;
	let mut v413: i64;
	let mut v417: i64;
	let mut v415: i64;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v207: R<2>;
	let mut v419: u64;
	let mut v421: R<2>;
	let mut v424: u64;
	let mut v427: u64;
	let mut v225: u32;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v214: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: u32;
	let mut v226: R<4>;
	let mut v228: u64;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v234: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<4>;
	let mut v302: u32;
	let mut v244: u32;
	let mut v252: u32;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v254: u64;
	let mut v255: R<4>;
	let mut v257: R<4>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: R<4>;
	let mut v306: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v270: u32;
	let mut v278: u32;
	let mut v313: u32;
	let mut v314: u32;
	let mut v280: u64;
	let mut v281: R<4>;
	let mut v283: R<4>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v323: R<4>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: R<4>;
	let mut v331: R<2>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v335: R<2>;
	let mut v340: R<2>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v344: R<2>;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v367: R<2>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v385: R<2>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v292: u32;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v399: u32;
	v14 = k;
	v59 = 0u32;
	v67 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3 as u64)) as *const u32).read_unaligned();
	v71 = (cx.fp as u64).wrapping_add(8704);
	v72 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v74 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v74 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	core::ptr::copy((v72 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v77 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a5, a3, a29);
	if ((v77 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v81 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a5, a3, v77);
			v85 = a1.wrapping_add((((v77.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v88 = a2.wrapping_add(((v77.wrapping_mul(v69) as u64)));
			v94 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v95 = a4.wrapping_add(v94);
			v96 = a5.wrapping_add(v94);
			v97 = a29.wrapping_sub(v81);
			v99 = ceq_r(a30, splat(0u32 as u32));
			v100 = and_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v103 = a27.wrapping_add(0u64);
					v108 = (((v95.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = (v97 >= v108);
					if v109 {
						v123 = splat(if v109 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v120 = (((v96.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v121 = (v120 != 0u32);
							if v121 {
								v136 = splat(if v121 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v132 = (((v96.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v134 = bsl_r(v100, splat(if ((v132 != 0u32)) { u32::MAX } else { 0 }), splat(if v121 { u32::MAX } else { 0 }));
								v136 = v134;
								break 'b13;
							}
						}
						v137 = bsl_r(v100, v136, splat(if v109 { u32::MAX } else { 0 }));
						v123 = v137;
						break 'b8;
					}
				}
				v124 = v123;
				v125 = bic_r(v100, v124);
				v127 = (words2(bsl_r(v125, splat(0u32 as u32), splat(1u32 as u32)))[first(&v100) & 7] as u32);
				(((v103 as u64)) as *mut u32).write_unaligned(v127);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v114 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v115 = (v114 != 0u32);
		if v115 {
			return ;
		} else {
			'b16: {
				v140 = (cx.fp as u64).wrapping_add(20992);
				core::ptr::copy((v88 as u64) as *const u8, (v140 as u64) as *mut u8, 24);
				v143 = (((v85.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v144 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v71, v143);
				v146 = (((v85.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v71, v146);
				v148 = (((v140 as u64)) as *const u64).read_unaligned();
				v149 = (v148 as u32);
				v151 = (((v144.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v153 = (((v144.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v151 < v153)) {
					v158 = v151;
					break 'b16;
				} else {
					v158 = v153;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v158)) {
					(v161, v162, v163, v164) = (0u32, 4294967295u32, 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v165 = add_r(splat(v161 as u32), a30);
							v166 = clt_r(v165, splat(v158 as u32));
							v167 = v166;
							v168 = and_r(v14, v167);
							v169 = any(&v168);
							if v169 {
								v184 = (((v144.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v185 = mul_r(splat(4u32 as u32), v165);
								v190 = ld_u32((0u64.wrapping_add((v184 as u64)).wrapping_add((v144 as u64))) as *const u8, ix_on(v168, v185), 1);
								v192 = bsl_r(v168, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v190.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v166);
								v195 = v192;
								break 'b25;
							} else {
								v195 = v166;
								break 'b25;
							}
						}
						'b33: {
							v196 = v195;
							v197 = and_r(v14, v196);
							v198 = any(&v197);
							if v198 {
								'b35: {
									v200 = (cx.fp as u64).wrapping_add(21004);
									v201 = (((v200 as u64)) as *const u32).read_unaligned();
									v202 = fla((cx.fp as u64).wrapping_add(24064), 12);
									v203 = fla((cx.fp as u64).wrapping_add(27648), 176);
									cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v71 as u64); 8], &v197, 176);
									if v198 {
										v225 = 0u32;
										'l34: loop {
											v226 = fla((cx.fp as u64).wrapping_add(34560), 32);
											v228 = ((v225 as u64)).wrapping_mul(8u64);
											v229 = add64(v226, splat64(v228 as u64));
											v231 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v197, v144, v165, v201.wrapping_add(v225));
											{ let i = words2(iota(0)); stj_u64(v197, v231, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v198 {
												v244 = v225.wrapping_add(1u32);
												if v198 {
													if ((v244 < 4u32)) {
														v225 = v244;
														continue 'l34;
													} else {
														break 'b35;
													}
												} else {
													break 'b35;
												}
											} else {
												break 'b35;
											}
										}
									} else {
										break 'b35;
									}
								}
								'b46: {
									v234 = fla((cx.fp as u64).wrapping_add(34560), 32);
									v235 = ife042dcefe068bbf(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v197, v203, splat(v149 as u32), v234, v202);
									v236 = bsl_r(v197, v235, splat(if false { u32::MAX } else { 0 }));
									v237 = (cx.fp as u64).wrapping_add(21008);
									v238 = (((v237 as u64)) as *const u32).read_unaligned();
									v239 = fla((cx.fp as u64).wrapping_add(24576), 12);
									cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v71 as u64); 8], &v197, 176);
									if v198 {
										v252 = 0u32;
										'l45: loop {
											v254 = ((v252 as u64)).wrapping_mul(8u64);
											v255 = add64(v234, splat64(v254 as u64));
											v257 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v197, v144, v165, v238.wrapping_add(v252));
											{ let i = words2(iota(0)); stj_u64(v197, v257, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v254 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v198 {
												v270 = v252.wrapping_add(1u32);
												if v198 {
													if ((v270 < 4u32)) {
														v252 = v270;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v260 = ife042dcefe068bbf(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v197, v203, splat(v149 as u32), v234, v239);
									v262 = bsl_r(v197, and_r(v260, v236), splat(if false { u32::MAX } else { 0 }));
									v263 = (cx.fp as u64).wrapping_add(21012);
									v264 = (((v263 as u64)) as *const u32).read_unaligned();
									v265 = fla((cx.fp as u64).wrapping_add(25088), 12);
									cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v71 as u64); 8], &v197, 176);
									if v198 {
										v278 = 0u32;
										'l58: loop {
											v280 = ((v278 as u64)).wrapping_mul(8u64);
											v281 = add64(v234, splat64(v280 as u64));
											v283 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v197, v144, v165, v264.wrapping_add(v278));
											{ let i = words2(iota(0)); stj_u64(v197, v283, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v280 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v198 {
												v292 = v278.wrapping_add(1u32);
												if v198 {
													if ((v292 < 4u32)) {
														v278 = v292;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v286 = ife042dcefe068bbf(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v197, v203, splat(v149 as u32), v234, v265);
								v288 = bsl_r(v197, and_r(v286, v262), splat(if false { u32::MAX } else { 0 }));
								v207 = v288;
								break 'b33;
							} else {
								v207 = splat(if false { u32::MAX } else { 0 });
								break 'b33;
							}
						}
						'b42: {
							v208 = fla((cx.fp as u64).wrapping_add(26112), 8);
							v209 = v207;
							v210 = bic_r(v14, v209);
							v211 = bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32));
							v212 = fla((cx.fp as u64).wrapping_add(26368), 8);
							ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v211, a30, a31, a27);
							v214 = fla((cx.fp as u64).wrapping_add(30720), 8);
							cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(30720), &v14, 8);
							cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(26368), &v14, 8);
							v219 = and_r(v195, ceq_r(v207, R([vdupq_n_u32(0); 2])));
							v220 = bic_r(v14, v219);
							v222 = ibeda5b61ecb3a14a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, bsl_r(v220, splat(4294967295u32 as u32), v165), a30, a31, a27);
							if ((v222 < v162)) {
								v302 = v222;
								break 'b42;
							} else {
								v302 = v162;
								break 'b42;
							}
						}
						'b55: {
							v303 = and_r(v14, v209);
							v304 = any(&v303);
							if v304 {
								v306 = fla((cx.fp as u64).wrapping_add(25096), 12);
								v307 = ld_u32(((cx.fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
								v308 = R(core::array::from_fn(|r| vshlq_u32(v307.0[r], vdupq_n_s32(-3))));
								v311 = v308;
								break 'b55;
							} else {
								v311 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v313 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, bsl_r(v210, splat(0u32 as u32), v311), a30, a31, a27);
							v314 = v163.wrapping_add(v313);
							if v304 {
								v316 = ld_u32(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v318 = mul_r(splat(8u32 as u32), add_r(v164, v316));
								v321 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(0u32 as u32))));
								v323 = add64(splat64(v147 as u64), cat_w(v321, R([vdupq_n_u32(0); 2])));
								v324 = (cx.fp as u64).wrapping_add(21000);
								v325 = (((v324 as u64)) as *const u32).read_unaligned();
								v326 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v303, v144, v165, v325);
								{ let i = words2(v321); stj_u64(v303, v326, |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v331 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(1u32 as u32))));
								v333 = add64(splat64(v147 as u64), cat_w(v331, R([vdupq_n_u32(0); 2])));
								v334 = fla((cx.fp as u64).wrapping_add(24064), 12);
								v335 = ld_u32(((cx.fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
								{ let i = words2(v331); stj_u64(v303, cat_w(v335, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v340 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(2u32 as u32))));
								v342 = add64(splat64(v147 as u64), cat_w(v340, R([vdupq_n_u32(0); 2])));
								v343 = fla((cx.fp as u64).wrapping_add(24576), 12);
								v344 = ld_u32(((cx.fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
								{ let i = words2(v340); stj_u64(v303, cat_w(v344, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(3u32 as u32))));
								v351 = add64(splat64(v147 as u64), cat_w(v349, R([vdupq_n_u32(0); 2])));
								v352 = fla((cx.fp as u64).wrapping_add(25088), 12);
								v353 = ld_u32(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
								{ let i = words2(v349); stj_u64(v303, cat_w(v353, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(4u32 as u32))));
								v360 = add64(splat64(v147 as u64), cat_w(v358, R([vdupq_n_u32(0); 2])));
								v361 = fla((cx.fp as u64).wrapping_add(24068), 12);
								v362 = ld_u32(((cx.fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
								{ let i = words2(v358); stj_u64(v303, cat_w(v362, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(5u32 as u32))));
								v369 = add64(splat64(v147 as u64), cat_w(v367, R([vdupq_n_u32(0); 2])));
								v370 = fla((cx.fp as u64).wrapping_add(24072), 12);
								v371 = ld_u32(((cx.fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
								{ let i = words2(v367); stj_u64(v303, cat_w(v371, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(6u32 as u32))));
								v378 = add64(splat64(v147 as u64), cat_w(v376, R([vdupq_n_u32(0); 2])));
								v379 = fla((cx.fp as u64).wrapping_add(24580), 12);
								v380 = ld_u32(((cx.fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
								{ let i = words2(v376); stj_u64(v303, cat_w(v380, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(7u32 as u32))));
								v387 = add64(splat64(v147 as u64), cat_w(v385, R([vdupq_n_u32(0); 2])));
								v388 = fla((cx.fp as u64).wrapping_add(24584), 12);
								v389 = ld_u32(((cx.fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
								{ let i = words2(v385); stj_u64(v303, cat_w(v389, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v394 = fla((cx.fp as u64).wrapping_add(26116), 8);
						v395 = ld_u32(((cx.fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v396 = add_r(v164, v395);
						v397 = any(&v14);
						if v397 {
							v399 = v161.wrapping_add(a31);
							if v397 {
								if ((v399 < v158)) {
									(v161, v162, v163, v164) = (v399, v302, v314, v396);
									continue 'l19;
								} else {
									(v171, v172, v173) = (v302, v396, v314);
									break 'b20;
								}
							} else {
								(v171, v172, v173) = (v302, v396, v314);
								break 'b20;
							}
						} else {
							(v171, v172, v173) = (v302, v396, v314);
							break 'b20;
						}
					}
				} else {
					(v171, v172, v173) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v176 = cne_r(a30, splat(0u32 as u32));
			v177 = and_r(v14, v176);
			v178 = bic_r(v14, v177);
			v179 = any(&v178);
			if v179 {
				'b30: {
					v407 = v147.wrapping_add(336u64);
					if ((v171 != 4294967295u32)) {
						v411 = (cx.fp as u64).wrapping_add(21000);
						v412 = (((v411 as u64)) as *const u32).read_unaligned();
						v413 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v178, v144, v171, v412);
						v417 = v413;
						break 'b30;
					} else {
						v415 = (9223372036854775808u64 as i64);
						v417 = v415;
						break 'b30;
					}
				}
				(((v407 as u64)) as *mut i64).write_unaligned(v417);
				v419 = v147.wrapping_add(320u64);
				v421 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v172));
				(((v419 as u64)) as *mut u64).write_unaligned((l64(cat_w(v421, R([vdupq_n_u32(0); 2])))[last(&v178)] as u64));
				v424 = v147.wrapping_add(328u64);
				(((v424 as u64)) as *mut u64).write_unaligned((l64(cat_w(v172, R([vdupq_n_u32(0); 2])))[last(&v178)] as u64));
				v427 = v147.wrapping_add(344u64);
				(((v427 as u64)) as *mut u64).write_unaligned(((v173 as u64)));
				(((v96.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v178)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `replace_rows_header_inner`, called.
pub(super) unsafe fn ic9bb2c7766499bb1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: u64;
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
	let mut v116: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v152: u32;
	let mut v135: u32;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v158: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = (((v55.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v52) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
			v116 = (((v73.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v116.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				'b17: {
					v122 = v70.wrapping_add(8u64);
					v123 = (((v122 as u64)) as *const u32).read_unaligned();
					v124 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v54, v123);
					v126 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v127 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v54, v126);
					v129 = (((v73.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v132 = v127.wrapping_add(((((v129 as u32)) as u64)));
					if v104 {
						v152 = 128u32.checked_div(4u32).unwrap_or(0);
						if ((0u32 < v152)) {
							v135 = 0u32;
							'l18: loop {
								v138 = (344u32.wrapping_add(4u32.wrapping_mul(v135)) as u64);
								v139 = v124.wrapping_add(v138);
								v141 = (((v132.wrapping_add(v138) as u64)) as *const u32).read_unaligned();
								(((v139 as u64)) as *mut u32).write_unaligned(v141);
								if v104 {
									v158 = v135.wrapping_add(1u32);
									if v104 {
										if ((v158 < v152)) {
											v135 = v158;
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
				v144 = (((v122 as u64)) as *const u32).read_unaligned();
				v145 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v54, v144);
				v146 = (((v122 as u64)) as *const u32).read_unaligned();
				v147 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v61, v146);
				v149 = (((v147.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i0cd2b90c09356527(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v103, v145, v149);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

