//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7ec0868fb02a9acb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v94 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v94 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	core::ptr::copy((v92 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v97 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a5, a3, a27);
	if ((v97 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v101 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a5, a3, v97);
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
				idca692cf6ee881ee(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v108);
				v160 = (cx.fp as u64).wrapping_add(60928);
				core::ptr::copy((v160 as u64) as *const u8, (v158 as u64) as *mut u8, 216);
				v163 = (((v158.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
				v165 = (((v105.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v166 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v165);
				v167 = i22776404fd3a6361(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v108);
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
												v250 = i82956a2cc830246d(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v234, v166, v227);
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
					i521bc76de3c1b688(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v166, v167, v169, v184);
					v187 = (cx.fp as u64).wrapping_add(49152);
					core::ptr::copy((v187 as u64) as *const u8, (v185 as u64) as *mut u8, 24);
					core::ptr::copy((v185 as u64) as *const u8, (v178 as u64) as *mut u8, 24);
					i8420aa38a7911f9c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v178);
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
											v302 = if4238e050d457026(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v266, v178, v291, v301, true);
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
												v349 = i459e6eef9b10c4ba(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v328, v178, v323);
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
								i8420aa38a7911f9c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v178);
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
														v451 = if190ad188453a98b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v447, v178, v410);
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
																							v580 = if4238e050d457026(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v563, v548, v555, v560, ((((v577 & 255u32)) == 255u32)));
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
																v652 = idf929132b5cfe741(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v646, v91, v163, v602, 0u32);
																v653 = (v652 as i32);
																v654 = idf929132b5cfe741(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v646, v91, v163, v602, 1u32);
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
																v679 = if190ad188453a98b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v676, v178, v602);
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
																							v798 = if081202b281e0fbc(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v777, v166, v716);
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
																													v892 = if4238e050d457026(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v875, v863, v869, v872, ((((v889 & 255u32)) == 255u32)));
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
													v973 = i4cdd29aea9cf0481(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v166, v167);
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

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7ec4da8bf0b5dc99(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: i64;
	let mut v36: i64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i8803d78fb8fd4cba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, a1.wrapping_sub(v20), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i53b1e8312d7369ba(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = (v38 as i64);
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i11d0d137c727d9d0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i8bc2900c67faede5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `sk_add`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7ee2456cb3c249e7(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v11: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v95: R<2>;
	let mut v100: i64;
	let mut v102: u64;
	let mut v105: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v117: i64;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: u64;
	let mut v120: u32;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: u64;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v122: u64;
	let mut v131: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v230: bool;
	let mut v139: u32;
	let mut v232: i64;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: i64;
	let mut v179: u32;
	let mut v236: u32;
	let mut v158: u64;
	let mut v159: i64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v184: u8;
	let mut v187: u64;
	let mut v238: u64;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v163: i64;
	let mut v164: i64;
	let mut v195: u32;
	let mut v246: u32;
	let mut v256: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v169: u32;
	let mut v273: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v172: u64;
	let mut v173: u64;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v309: R<2>;
	let mut v296: u32;
	let mut v281: i64;
	let mut v312: bool;
	let mut v287: bool;
	let mut v315: i64;
	let mut v290: i64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v320: u64;
	let mut v322: u64;
	let mut v323: u8;
	let mut v326: u64;
	let mut v334: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		v37 = a1;
		v38 = iac931384489f5fc6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v11, 0u64, 0u32, v37);
		v40 = v38;
		v42 = lo::<2, 4>(shr64(v40, (56u64 as u32) % 64));
		v44 = orr_r(shl64(v40, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v46, v47, v48) = (v11, v44, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v49 = any(&v46);
				if v49 {
					v64 = eq64(and_r(v47, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v65 = and_r(v46, v64);
					v66 = any(&v65);
					if v66 {
						v70 = bsl_w(v65, shl64(v47, (1u64 as u32) % 64), v47);
						v72 = bsl_r(v65, add_r(v48, splat(1u32 as u32)), v48);
						(v46, v47, v48) = (v65, v70, v72);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v51 = add_r(v48, splat(1u32 as u32));
				v52 = a0.wrapping_add(80u64);
				v54 = add64(splat64(v52 as u64), cat_w(v42, R([vdupq_n_u32(0); 2])));
				v55 = ld_u8((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v11, v42), 1);
				v58 = cgt_r(v51, v55);
				v59 = and_r(v11, v58);
				v60 = any(&v59);
				if v60 {
					{ let i = words2(v42); stj_u8(v59, and_r(v51, splat(0xff)), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b11;
				} else {
					break 'b11;
				}
			}
			'b14: {
				v79 = a0.wrapping_add(8u64);
				v80 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v80 == 3u64)) {
					v83 = a0.wrapping_add(51536u64);
					v84 = mul_r(v42, splat(32u32 as u32));
					v86 = clt_r(v51, splat(32u32 as u32));
					v87 = bic_r(v11, v86);
					v90 = sub_r(add_r(v84, bsl_r(v87, splat(32u32 as u32), v51)), splat(1u32 as u32));
					v93 = add64(splat64(v83 as u64), mul64(cat_w(v90, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v94 = (a2 as u32);
					v95 = ld_u32((0u64.wrapping_add((v83 as u64))) as *const u8, ix_on(v11, v90), 4);
					{ let i = words2(v90); stj_u32(v11, add_r(v95, splat(v94 as u32)), |j| ((0u64.wrapping_add((v83 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v100 = (a2 as i64);
			i95b18f0636ff2466(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, v38, v100);
			v102 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v102.wrapping_add(a2));
			v105 = (((v79 as u64)) as *const u64).read_unaligned();
			if ((v105 == 2u64)) {
				v108 = i48ab0612e4cf3dd6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
				v109 = v108;
				v110 = and_r(v11, v109);
				v111 = bic_r(v11, v110);
				v112 = any(&v111);
				if v112 {
					'b28: {
						v117 = (a0 as i64);
						if v112 {
							v120 = 0u32;
							'l27: loop {
								v122 = ((v117 as u64)).wrapping_add(51536u64);
								(((v122.wrapping_add((((v120 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v112 {
									v131 = v120.wrapping_add(1u32);
									if v112 {
										if ((v131 < 8192u32)) {
											v120 = v131;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					'b42: {
						if v112 {
							v150 = a0.wrapping_add(48u64);
							v151 = (((v150 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v151)) {
								v139 = 0u32;
								'l47: loop {
									'b62: {
										v140 = a0.wrapping_add(18768u64);
										v143 = v140.wrapping_add((((v139 as u64)).wrapping_mul(16u64)));
										v144 = v143.wrapping_add(0u64);
										v145 = (((v144 as u64)) as *const i64).read_unaligned();
										if ((v145 != (-1i64 as i64))) {
											v158 = v143.wrapping_add(8u64);
											v159 = (((v158 as u64)) as *const i64).read_unaligned();
											if ((v159 > (0i64 as i64))) {
												v163 = (((v144 as u64)) as *const i64).read_unaligned();
												v164 = (((v158 as u64)) as *const i64).read_unaligned();
												i6afcff91a54f3adb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v111, a0, v163, ((v164 as u64)));
												break 'b62;
											} else {
												break 'b62;
											}
										} else {
											break 'b62;
										}
									}
									if v112 {
										v169 = v139.wrapping_add(1u32);
										if v112 {
											v172 = (v169 as u64);
											v173 = (((v150 as u64)) as *const u64).read_unaligned();
											if ((v172 < v173)) {
												v139 = v169;
												continue 'l47;
											} else {
												break 'b42;
											}
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
					'b56: {
						i9160069687d2b802(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v111, a0, a1, a2);
						if v112 {
							v179 = 0u32;
							'l55: loop {
								v180 = (v117 as u64);
								v181 = v180.wrapping_add(80u64);
								v183 = v181.wrapping_add(((v179 as u64)));
								v184 = ib467f38f741140ad(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v111, v180, v179);
								(((v183 as u64)) as *mut u8).write_unaligned(v184);
								if v112 {
									v195 = v179.wrapping_add(1u32);
									if v112 {
										if ((v195 < 256u32)) {
											v179 = v195;
											continue 'l55;
										} else {
											break 'b56;
										}
									} else {
										break 'b56;
									}
								} else {
									break 'b56;
								}
							}
						} else {
							break 'b56;
						}
					}
					v187 = (v117 as u64);
					(((v187.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
					(((v187.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
					return ;
				} else {
					return ;
				}
			} else {
				v114 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v114 == 1u64)) {
					v203 = i25fe7fdad699a34d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
					v204 = v203;
					v205 = and_r(v11, v204);
					v206 = bic_r(v11, v205);
					v207 = any(&v206);
					if v207 {
						'b37: {
							v212 = ge64s(a1, splat64((0i64 as i64) as u64));
							v214 = and_r(v212, lt64(v37, splat64(4294967296u64 as u64)));
							v215 = v214;
							v216 = and_r(v206, v215);
							v218 = (((base_on(&v216, (a0.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
							v221 = and_r(v214, splat(if ((v218 < 1024u64)) { u32::MAX } else { 0 }));
							v222 = and_r(v206, v221);
							v223 = bic_r(v206, v221);
							v224 = any(&v222);
							if v224 {
								i9af5894c37aeed78(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v222, a0);
								break 'b37;
							} else {
								break 'b37;
							}
						}
						'b52: {
							v230 = any(&v223);
							if v230 {
								v232 = (a0 as i64);
								if v230 {
									v236 = 0u32;
									'l57: loop {
										v238 = ((v232 as u64)).wrapping_add(51536u64);
										(((v238.wrapping_add((((v236 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v230 {
											v246 = v236.wrapping_add(1u32);
											if v230 {
												if ((v246 < 8192u32)) {
													v236 = v246;
													continue 'l57;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
								} else {
									break 'b52;
								}
							} else {
								break 'b52;
							}
						}
						'b68: {
							if v207 {
								(v254, v255) = (v206, 0u32);
								'l67: loop {
									'b85: {
										v256 = a0.wrapping_add(2384u64);
										v260 = (((base_on(&v254, (v256.wrapping_add((((v255 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v261 = (v260 as u64);
										if ((v261 == 0u64)) {
											break 'b85;
										} else {
											v273 = any(&v254);
											if v273 {
												'b99: {
													v275 = and_r(v254, v221);
													v276 = bic_r(v254, v221);
													v277 = any(&v275);
													if v277 {
														v281 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														ife4f0e1dc3a9ba46(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v275, a0, v281.wrapping_add(((v255 as i64))), v261);
														break 'b99;
													} else {
														break 'b99;
													}
												}
												v287 = any(&v276);
												if v287 {
													v290 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													i6afcff91a54f3adb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v276, a0, v290.wrapping_add(((v255 as i64))), v261);
													break 'b85;
												} else {
													break 'b85;
												}
											} else {
												break 'b85;
											}
										}
									}
									v269 = bic_r(v254, v205);
									v270 = any(&v269);
									if v270 {
										v296 = v255.wrapping_add(1u32);
										if v270 {
											if ((v296 < 4096u32)) {
												(v254, v255) = (v269, v296);
												continue 'l67;
											} else {
												break 'b68;
											}
										} else {
											break 'b68;
										}
									} else {
										break 'b68;
									}
								}
							} else {
								break 'b68;
							}
						}
						v264 = bic_r(v206, v205);
						v265 = any(&v264);
						if v265 {
							'b96: {
								v304 = and_r(v264, v221);
								v305 = bic_r(v264, v221);
								v306 = any(&v304);
								if v306 {
									v309 = i48ab0612e4cf3dd6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v304, a0, a1, a2);
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v312 = any(&v305);
							if v312 {
								'b109: {
									i9160069687d2b802(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v305, a0, a1, a2);
									v315 = (a0 as i64);
									if v312 {
										v318 = 0u32;
										'l108: loop {
											v319 = (v315 as u64);
											v320 = v319.wrapping_add(80u64);
											v322 = v320.wrapping_add(((v318 as u64)));
											v323 = ib467f38f741140ad(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v305, v319, v318);
											(((v322 as u64)) as *mut u8).write_unaligned(v323);
											if v312 {
												v334 = v318.wrapping_add(1u32);
												if v312 {
													if ((v334 < 256u32)) {
														v318 = v334;
														continue 'l108;
													} else {
														break 'b109;
													}
												} else {
													break 'b109;
												}
											} else {
												break 'b109;
											}
										}
									} else {
										break 'b109;
									}
								}
								v326 = (v315 as u64);
								(((v326.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
								(((v326.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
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
					v209 = (((v79 as u64)) as *const u64).read_unaligned();
					if ((v209 == 0u64)) {
						v342 = ia2828bd82c29204b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, v100);
						v344 = ceq_r(v342, R([vdupq_n_u32(0); 2]));
						v345 = and_r(v11, v344);
						v346 = any(&v345);
						if v346 {
							i4c5b4e8d376d714f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v345, a0, a1, a2);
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

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7efa1d5c242e3b8f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = i97b1f2ec80379b3b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla((cx.fp as u64).wrapping_add(6400), 80);
	i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla((cx.fp as u64).wrapping_add(18432), 80);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v0, 80);
	v10 = i6be8f2d22acb69a0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, a3);
	return v10;
}

/// `po_joins`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7f45305740415b59(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v3 = k;
		v10 = lda_u32(add64(a0, splat64(180u64 as u64)), v3);
		v11 = ied01ebff30187da6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, a0, a1, a2);
		v12 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, a0, v10, v11, splat(4u32 as u32));
		v13 = lda_u64(a1, v3);
		v15 = lda_u32(add64(v13, splat64(436u64 as u64)), v3);
		v17 = ne64(v12, cat_w(v15, R([vdupq_n_u32(0); 2])));
		v18 = v17;
		v19 = and_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v22 = lda_u64(a1, v19);
			v24 = lda_u32(add64(v22, splat64(432u64 as u64)), v19);
			v27 = bsl_r(v19, ne64(v12, cat_w(v24, R([vdupq_n_u32(0); 2]))), v17);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v17;
			break 'b3;
		}
	}
	'b6: {
		v31 = v30;
		v32 = and_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			v35 = lda_u64(a1, v32);
			v37 = lda_u32(add64(v35, splat64(440u64 as u64)), v32);
			v40 = bsl_r(v32, ne64(v12, cat_w(v37, R([vdupq_n_u32(0); 2]))), v30);
			v43 = v40;
			break 'b6;
		} else {
			v43 = v30;
			break 'b6;
		}
	}
	return v43;
}

/// `atom_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7f66167e42aee73b(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v2: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v89: u64;
	let mut v92: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u64;
	let mut v58: bool;
	let mut v94: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v67: bool;
	let mut v82: bool;
	let mut v85: bool;
	let mut v69: u32;
	let mut v70: u32;
	'b3: {
		v2 = k;
		v13 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = (cx.fp as u64).wrapping_add(1280);
		(((v14 as u64)) as *mut u32).write_unaligned(v13);
		v16 = (cx.fp as u64).wrapping_add(1536);
		v17 = i98946b3d38ded017(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v14, v16);
		v18 = (v17 != 0u32);
		if v18 {
			v32 = (v17 != 4294967295u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v18;
			break 'b3;
		}
	}
	'b7: {
		if v35 {
			(v20, v21, v22, v23) = (v17, 0u32, 0u64, 2611923443488327891u64);
			'l6: loop {
				'b13: {
					if ((0u32 < v20)) {
						(v39, v40, v41, v42) = (0u32, v21, v22, v23);
						'l12: loop {
							'b19: {
								v43 = (((v16 as u64)) as *const u32).read_unaligned();
								v47 = (((v43.wrapping_shr(8u32.wrapping_mul(v39) as u32) & 255u32)) as u64);
								v48 = v40.checked_rem(8u32).unwrap_or(0);
								v52 = (v41 | v47.wrapping_shl(((8u32.wrapping_mul(v48) as u64)) as u32));
								if ((v48 == 7u32)) {
									v62 = i528cbaef325574fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v42, v52);
									(v65, v66) = (0u64, v62);
									break 'b19;
								} else {
									(v65, v66) = (v52, v42);
									break 'b19;
								}
							}
							v67 = any(&v2);
							if v67 {
								v69 = v39.wrapping_add(1u32);
								v70 = v40.wrapping_add(1u32);
								if v67 {
									if ((v69 < v20)) {
										(v39, v40, v41, v42) = (v69, v70, v65, v66);
										continue 'l12;
									} else {
										(v55, v56, v57) = (v70, v65, v66);
										break 'b13;
									}
								} else {
									(v55, v56, v57) = (v70, v65, v66);
									break 'b13;
								}
							} else {
								(v55, v56, v57) = (v40, v65, v66);
								break 'b13;
							}
						}
					} else {
						(v55, v56, v57) = (v21, v22, v23);
						break 'b13;
					}
				}
				v58 = any(&v2);
				if v58 {
					'b24: {
						v78 = i98946b3d38ded017(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v14, v16);
						v79 = (v78 != 0u32);
						if v79 {
							v82 = (v78 != 4294967295u32);
							v85 = v82;
							break 'b24;
						} else {
							v85 = v79;
							break 'b24;
						}
					}
					if v85 {
						(v20, v21, v22, v23) = (v78, v55, v56, v57);
						continue 'l6;
					} else {
						(v26, v27, v28) = (v55, v57, v56);
						break 'b7;
					}
				} else {
					(v26, v27, v28) = (v55, v57, v56);
					break 'b7;
				}
			}
		} else {
			(v26, v27, v28) = (0u32, 2611923443488327891u64, 0u64);
			break 'b7;
		}
	}
	'b14: {
		if ((v26.checked_rem(8u32).unwrap_or(0) != 0u32)) {
			v89 = i528cbaef325574fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v27, v28);
			v92 = v89;
			break 'b14;
		} else {
			v92 = v27;
			break 'b14;
		}
	}
	v94 = i528cbaef325574fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, ((v26 as u64)));
	return v94;
}

/// `merge_sketch`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7f669679356d908c(cx: Cx) {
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
	i705ead1727d3fd2f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_gate_lowest_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7f6c4b0d55decbda(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: bool;
	let mut v20: u32;
	let mut v21: bool;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: bool;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v13);
		v16 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v17 = (v16 != 0u32);
		if v17 {
			v20 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v21 = (v20 == 0u32);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v17;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v27 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			v31 = v28;
			break 'b6;
		} else {
			v31 = v24;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((a2 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 4u32);
		if v33 {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v33;
			break 'b9;
		}
	}
	'b12: {
		if v37 {
			v40 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v43 = v40;
			break 'b12;
		} else {
			v43 = 0u32;
			break 'b12;
		}
	}
	return v43;
}

/// `intern_hash`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7ff1987e0c798097(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i4485919e8f5701e2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_encsum`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i801dc2286d8512d7(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i3b932c622e9d5ec6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_lower_fn`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i801ddabfde7294e6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<4>, a11: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v16: R<2>;
	let mut v21: u32;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v146: R<4>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v166: R<4>;
	let mut v173: R<4>;
	let mut v180: R<4>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v210: R<2>;
	let mut v211: u32;
	let mut v212: R<2>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v375: R<2>;
	let mut v379: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v268: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v352: R<4>;
	let mut v353: R<4>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v368: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v370: u32;
	'b3: {
		v3 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v40 = add64(a0, splat64(180u64 as u64));
		v41 = lda_u32(v40, v3);
		v42 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v3, a0, v41, a9, splat(2u32 as u32));
		v43 = lda_u32(v40, v3);
		v44 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v3, a0, v43, a9, splat(3u32 as u32));
		v45 = i590f73d2776de121(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v3, a0, a6, a7, a8, a9);
		v46 = i57506e1c019c1a46(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v3, a0, a4, a5, a6, a7, a8, a9);
		v47 = fla((cx.fp as u64).wrapping_add(11264), 4);
		{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v49 = fla((cx.fp as u64).wrapping_add(10752), 4);
		v50 = fla((cx.fp as u64).wrapping_add(11008), 4);
		v51 = ie3cfef774fe5765c(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v3, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, v46, v49, v50);
		v52 = v51;
		v53 = and_r(v3, v52);
		v54 = bic_r(v3, v52);
		v55 = any(&v53);
		if v55 {
			v57 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
			v58 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11008)) as *const u32).add(4 * r))));
			v59 = ia589339a9f24000a(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v53, a1, v45, v46, v57, v58, v47);
			v62 = v59;
			break 'b3;
		} else {
			v62 = splat(v21 as u32);
			break 'b3;
		}
	}
	'b6: {
		v63 = bsl_r(v54, splat(4294967295u32 as u32), v62);
		v65 = ceq_r(v63, splat(4294967295u32 as u32));
		v66 = and_r(v3, v65);
		v67 = any(&v66);
		if v67 {
			v70 = ceq_r(v46, splat(0u32 as u32));
			v71 = bic_r(v66, v70);
			v74 = i94aa21e156adacf4(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v66, a1, v45, bsl_r(v71, sub_r(v46, splat(1u32 as u32)), splat(0u32 as u32)));
			v76 = ceq_r(v74, splat(4294967295u32 as u32));
			v77 = bic_r(v66, v76);
			v78 = bsl_r(v77, splat(11u32 as u32), splat(10u32 as u32));
			(v81, v82) = (v66, v78);
			break 'b6;
		} else {
			(v81, v82) = (v16, splat(v21 as u32));
			break 'b6;
		}
	}
	'b11: {
		v83 = bic_r(v3, v81);
		v84 = any(&v83);
		if v84 {
			'b12: {
				v86 = sub_r(v46, splat(1u32 as u32));
				v87 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
				v88 = i5b1ae446bda286f5(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v83, a1, v87);
				v89 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
				v95 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v89)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
				v96 = and_r(v95, splat(255u32 as u32));
				v98 = cne_r(v63, splat(0u32 as u32));
				v99 = and_r(v83, v98);
				v100 = any(&v99);
				if v100 {
					v105 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v106 = add_r(splat(1u32 as u32), v63);
					v108 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v105));
					v113 = lda_u32(add64(a1, cat_w(add_r(v108, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 2]))), v99);
					v116 = bsl_r(v99, and_r(R(core::array::from_fn(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v96);
					v119 = bsl_r(v99, and_r(R(core::array::from_fn(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32)), v86);
					v121 = bsl_r(v99, R(core::array::from_fn(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((20u32 as u32) % 32) as i32))))), splat(528u32 as u32));
					v123 = and_r(R(core::array::from_fn(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v126 = and_r(v88, clt_r(v123, splat(2u32 as u32)));
					v127 = bic_r(v99, v126);
					v130 = bsl_r(v99, bsl_r(v127, v123, sub_r(splat(1u32 as u32), v123)), v86);
					(v133, v134, v135, v136) = (v119, v116, v121, v130);
					break 'b12;
				} else {
					(v133, v134, v135, v136) = (v86, v96, splat(528u32 as u32), v86);
					break 'b12;
				}
			}
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v83, splat(9u32 as u32));
			v146 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v146, v83, (lo::<2, 4>(v45)));
			v153 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
			v154 = add_r(v133, splat(1u32 as u32));
			sta_u32(v153, v83, v154);
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v83, v134);
			v166 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v166, v83, (lo::<2, 4>(v42)));
			v173 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v173, v83, (lo::<2, 4>(v44)));
			v180 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v180, v83, splat(4294967295u32 as u32));
			v186 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v186, v83, splat(0u32 as u32));
			(v189, v190, v191, v192, v193, v194) = (v83, 0u32, splat(4294967295u32 as u32), v82, v81, splat(0u32 as u32));
			'l13: loop {
				'b18: {
					v195 = any(&v189);
					if v195 {
						v205 = cle_r(splat(v190 as u32), v133);
						v206 = and_r(v189, v205);
						v207 = any(&v206);
						if v207 {
							'b25: {
								v210 = add_r(a3, splat(8u32 as u32));
								v211 = 4u32.wrapping_mul(v190);
								v212 = add_r(v210, splat(v211 as u32));
								v216 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v212)), R([vdupq_n_u32(0); 2])));
								sta_u32(v216, v206, splat(0u32 as u32));
								v219 = ceq_r(splat(v190 as u32), v133);
								v220 = bic_r(v206, v219);
								v223 = bsl_r(v220, and_r(R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((v211 as u32) % 32) as i32))))), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v224 = fla((cx.fp as u64).wrapping_add(15104), 8);
								{ let i = words2(iota(0)); stj_u64(v206, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v227 = cne_r(v223, splat(15u32 as u32));
								v228 = and_r(v206, v227);
								v229 = any(&v228);
								if v229 {
									'b28: {
										v232 = bic_r(v228, v219);
										v233 = any(&v232);
										if v233 {
											'b31: {
												v244 = ceq_r(v223, splat(14u32 as u32));
												v245 = bic_r(v232, v244);
												v246 = any(&v245);
												if v246 {
													v260 = and_r(v88, clt_r(v223, splat(2u32 as u32)));
													v261 = bic_r(v245, v260);
													v264 = bsl_r(v245, bsl_r(v261, v223, sub_r(splat(1u32 as u32), v223)), v86);
													v267 = v264;
													break 'b31;
												} else {
													v267 = v86;
													break 'b31;
												}
											}
											v268 = bsl_r(v232, v267, v136);
											v249 = v268;
											break 'b28;
										} else {
											v249 = v136;
											break 'b28;
										}
									}
									v250 = i0d9a7c75ee379ba1(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v228, a0, a1, a4, a5, a6, a7, a8, a9, v249, v224);
									v251 = bsl_r(v228, v250, splat(7u32 as u32));
									v253 = ceq_r(v251, splat(254u32 as u32));
									v254 = and_r(v228, v253);
									v255 = bsl_r(v254, splat(0u32 as u32), v251);
									{ let i = words2(iota(0)); stj_u64(v254, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v236 = v255;
									break 'b25;
								} else {
									v236 = splat(7u32 as u32);
									break 'b25;
								}
							}
							'b34: {
								v238 = ceq_r(v236, splat(1u32 as u32));
								v239 = and_r(v206, v238);
								v240 = bic_r(v206, v238);
								v241 = any(&v239);
								if v241 {
									v270 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
									v271 = id867a7affe1def07(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v239, a1, a2, v212, v270);
									v273 = cne_r(v271, splat(4294967295u32 as u32));
									v274 = and_r(v239, v273);
									v275 = bic_r(v239, v273);
									v276 = bsl_r(v274, splat(2u32 as u32), v236);
									v282 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v271, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v274);
									v283 = bsl_r(v274, v282, splat(0u32 as u32));
									v284 = any(&v275);
									if v284 {
										'b39: {
											v309 = and_r(v275, v219);
											v310 = bic_r(v275, v219);
											v311 = any(&v309);
											if v311 {
												v314 = lda_u32(a10, v309);
												v315 = bsl_r(v309, v314, v191);
												v316 = lda_u32(a10, v309);
												sta_u32(a10, v309, add_r(v316, splat(1u32 as u32)));
												v321 = bsl_r(v309, orr_r(orr_r(v315, splat(64768u32 as u32)), splat(0u32 as u32)), v283);
												(v324, v325) = (v321, v315);
												break 'b39;
											} else {
												(v324, v325) = (v283, v191);
												break 'b39;
											}
										}
										v326 = bsl_r(v310, splat(11u32 as u32), v192);
										v327 = orr_r(v193, v310);
										(v287, v288, v289, v290, v291) = (v276, v326, v327, v324, v325);
										break 'b34;
									} else {
										(v287, v288, v289, v290, v291) = (v276, v192, v193, v283, v191);
										break 'b34;
									}
								} else {
									(v287, v288, v289, v290, v291) = (v236, v192, v193, splat(0u32 as u32), v191);
									break 'b34;
								}
							}
							'b40: {
								v293 = ceq_r(v287, splat(6u32 as u32));
								v294 = and_r(v240, v293);
								v295 = bic_r(v240, v293);
								v297 = cne_r(splat(v190 as u32), v133);
								v298 = and_r(v294, v297);
								v299 = bsl_r(v298, splat(11u32 as u32), v288);
								v300 = orr_r(v289, v298);
								v302 = ceq_r(v287, splat(0u32 as u32));
								v303 = and_r(v295, v302);
								v304 = bsl_r(v303, splat(8u32 as u32), v299);
								v305 = orr_r(v300, v303);
								v306 = bic_r(v206, v305);
								v307 = any(&v306);
								if v307 {
									v329 = ceq_r(v287, splat(2u32 as u32));
									v331 = orr_r(v329, ceq_r(v287, splat(4u32 as u32)));
									v333 = orr_r(v331, ceq_r(v287, splat(5u32 as u32)));
									v336 = orr_r(v333, ceq_r(v287, splat(7u32 as u32)));
									v337 = and_r(v306, v336);
									v340 = bsl_r(v337, orr_r(v194, splat(1u32.wrapping_shl(v190 as u32) as u32)), v194);
									sta_u32(v216, v306, v287);
									sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v212, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v306, v290);
									v352 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v212, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v353 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
									sta_u32(v352, v306, (lo::<2, 4>(v353)));
									v360 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v212, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v361 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
									sta_u32(v360, v306, (lo::<2, 4>(shr64(v361, (32u64 as u32) % 64))));
									v368 = v340;
									break 'b40;
								} else {
									v368 = v194;
									break 'b40;
								}
							}
							if v307 {
								v370 = v190.wrapping_add(1u32);
								(v189, v190, v191, v192, v193, v194) = (v306, v370, v291, v304, v305, v368);
								continue 'l13;
							} else {
								(v197, v198, v199, v200) = (v305, v291, v368, v304);
								break 'b18;
							}
						} else {
							(v197, v198, v199, v200) = (v193, v191, v194, v192);
							break 'b18;
						}
					} else {
						(v197, v198, v199, v200) = (v193, v191, v194, v192);
						break 'b18;
					}
				}
				v201 = bic_r(v83, v197);
				v202 = any(&v201);
				if v202 {
					sta_u32(v180, v201, v198);
					sta_u32(v186, v201, v199);
					v375 = add_r(a3, splat(8u32 as u32));
					sta_u32(a11, v201, add_r(v375, mul_r(splat(4u32 as u32), v154)));
					v379 = bsl_r(v201, splat(0u32 as u32), v200);
					v103 = v379;
					break 'b11;
				} else {
					v103 = v200;
					break 'b11;
				}
			}
		} else {
			v103 = v82;
			break 'b11;
		}
	}
	return v103;
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i802477b4cda94e39(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) {
	let mut v3: R<2>;
	let mut v13: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 2])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 2]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<2, 4>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<2, 4>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 2]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<2, 4>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<2, 4>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `rr_lang_name`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8033b2ea833f4286(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (cx.fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (cx.fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (cx.fp as u64).wrapping_add(1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (cx.fp as u64).wrapping_add(1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (cx.fp as u64).wrapping_add(2560);
	core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 24);
	return ;
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i803aa747e981cb81(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `wave_seed_open_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i804baece538ea169(cx: Cx) {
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
	id1d3b58fe8d4c325(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80773521b250bf55(cx: Cx, k: R<2>, a0: R<4>, a1: u64) -> R<4> {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v2 = k;
	v7 = shr64(a0, (32u64 as u32) % 64);
	v8 = and_r(a0, splat64(4294967295u64 as u64));
	v9 = a1.wrapping_shr(32u64 as u32);
	v10 = (a1 & 4294967295u64);
	v11 = ne64(v7, splat64(0u64 as u64));
	v14 = and_r(v11, splat(if ((v9 != 0u64)) { u32::MAX } else { 0 }));
	v15 = and_r(v2, v14);
	v16 = bic_r(v2, v15);
	v17 = mul64(v7, splat64(v10 as u64));
	v19 = add64(v17, mul64(v8, splat64(v9 as u64)));
	v21 = lt64(splat64(4294967295u64 as u64), v19);
	v22 = and_r(v16, v21);
	v23 = orr_r(v15, v22);
	v24 = bic_r(v16, v23);
	v25 = mul64(v8, splat64(v10 as u64));
	v27 = add64(v25, shl64(v19, (32u64 as u32) % 64));
	v29 = lt64(v27, v25);
	v30 = bic_r(v24, v29);
	return bsl_w(v24, bsl_w(v30, v27, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `wv_ends_here`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80a15448b62f637f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: bool;
	let mut v27: bool;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = ida31f755c971c697(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 6u32);
		if v24 {
			v29 = v24;
			break 'b3;
		} else {
			v27 = (v23 == 8u32);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `cache_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80dbb8799c706199(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i2a9d3e5bddec47bb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = idb1fe969baa08339(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

