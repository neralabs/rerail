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
pub(super) unsafe fn i6990371c44206e97(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v59: R<1>;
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
	let mut v119: R<1>;
	let mut v124: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v147: R<1>;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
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
	let mut v174: R<1>;
	let mut v175: u32;
	let mut v176: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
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
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v262: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v322: R<1>;
	let mut v323: u32;
	let mut v227: u32;
	let mut v231: u32;
	let mut v232: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v271: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v277: bool;
	let mut v324: bool;
	let mut v250: bool;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v241: u64;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: u32;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v281: u64;
	let mut v282: u32;
	let mut v287: u32;
	let mut v291: u32;
	let mut v292: u32;
	let mut v297: u32;
	let mut v301: u32;
	let mut v302: bool;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v255: R<1>;
	let mut v257: u32;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v333: u32;
	let mut v337: u32;
	let mut v338: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v344: u32;
	let mut v346: bool;
	let mut v374: bool;
	let mut v311: u32;
	let mut v349: bool;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v385: u32;
	let mut v389: u32;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v409: R<1>;
	let mut v410: u32;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v319: u32;
	let mut v360: u64;
	let mut v361: u32;
	let mut v416: bool;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v369: u32;
	let mut v406: u32;
	let mut v431: u32;
	let mut v434: u32;
	let mut v438: u32;
	let mut v442: u32;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v451: bool;
	let mut v462: R<1>;
	let mut v463: u32;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v594: R<1>;
	let mut v596: R<1>;
	let mut v598: R<1>;
	let mut v601: R<1>;
	let mut v602: u32;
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
	let mut v469: bool;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v615: bool;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v590: u32;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v482: u32;
	let mut v486: u32;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v500: u32;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v506: u32;
	let mut v632: u32;
	let mut v635: u32;
	let mut v639: u32;
	let mut v643: u32;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v651: R<1>;
	let mut v652: i64;
	let mut v653: i32;
	let mut v654: i64;
	let mut v655: u32;
	let mut v656: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v972: u64;
	let mut v973: u32;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: bool;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v679: bool;
	let mut v693: R<1>;
	let mut v694: u32;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v1014: u64;
	let mut v1015: u32;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: bool;
	let mut v587: u32;
	let mut v527: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v703: bool;
	let mut v690: R<1>;
	let mut v691: bool;
	let mut v1023: u64;
	let mut v535: bool;
	let mut v538: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v969: u32;
	let mut v548: u64;
	let mut v550: u32;
	let mut v551: u64;
	let mut v555: u32;
	let mut v556: u64;
	let mut v560: u32;
	let mut v561: bool;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v567: R<1>;
	let mut v543: R<1>;
	let mut v546: R<1>;
	let mut v711: u32;
	let mut v716: u32;
	let mut v720: u32;
	let mut v721: u32;
	let mut v725: u32;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v739: u32;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v745: u32;
	let mut v573: u64;
	let mut v577: u32;
	let mut v580: bool;
	let mut v581: R<1>;
	let mut v584: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v585: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v766: u64;
	let mut v768: u32;
	let mut v771: R<1>;
	let mut v772: u32;
	let mut v773: R<1>;
	let mut v966: u32;
	let mut v774: bool;
	let mut v802: bool;
	let mut v776: R<1>;
	let mut v806: R<1>;
	let mut v809: R<1>;
	let mut v777: R<1>;
	let mut v782: R<1>;
	let mut v783: bool;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v788: R<1>;
	let mut v791: u64;
	let mut v792: u32;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: u32;
	let mut v797: R<1>;
	let mut v798: u32;
	let mut v800: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: bool;
	let mut v838: R<1>;
	let mut v840: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v814: bool;
	let mut v929: R<1>;
	let mut v930: u32;
	let mut v931: R<1>;
	let mut v854: R<1>;
	let mut v856: R<1>;
	let mut v861: bool;
	let mut v822: u32;
	let mut v824: R<1>;
	let mut v827: R<1>;
	let mut v932: bool;
	let mut v863: u64;
	let mut v865: u64;
	let mut v869: u32;
	let mut v870: u64;
	let mut v872: u32;
	let mut v873: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v879: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: bool;
	let mut v934: R<1>;
	let mut v885: u64;
	let mut v889: u32;
	let mut v892: bool;
	let mut v893: R<1>;
	let mut v896: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: bool;
	let mut v834: u32;
	let mut v942: R<1>;
	let mut v945: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: bool;
	let mut v897: R<1>;
	let mut v900: R<1>;
	let mut v902: R<1>;
	let mut v908: R<1>;
	let mut v955: u32;
	let mut v958: R<1>;
	let mut v960: R<2>;
	let mut v961: R<1>;
	let mut v909: bool;
	let mut v914: R<1>;
	let mut v916: R<1>;
	let mut v922: R<1>;
	let mut v924: R<1>;
	v28 = k;
	v59 = R([vdupq_n_u32(0); 1]);
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (cx.fp as u64).wrapping_add(7936);
	v92 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v94 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v94 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	core::ptr::copy((v92 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v97 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a5, a3, a27);
	if ((v97 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v101 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a5, a3, v97);
			v105 = a1.wrapping_add((((v97.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v108 = a2.wrapping_add(((v97.wrapping_mul(v89) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = a4.wrapping_add(v114);
			v116 = a5.wrapping_add(v114);
			v119 = add_r(splat(a27.wrapping_sub(v101).wrapping_mul(16u32) as u32), a28);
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
				i23d41abef7242429(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v108);
				v160 = (cx.fp as u64).wrapping_add(60928);
				core::ptr::copy((v160 as u64) as *const u8, (v158 as u64) as *mut u8, 216);
				v163 = (((v158.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
				v165 = (((v105.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v166 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v165);
				v167 = i1b13a94c2819e747(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v108);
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
												v250 = i60b4b677527393b4(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v234, v166, v227);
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
								v245 = (words1(bsl_r(v243, splat(0u32 as u32), splat(1u32 as u32)))[first(&v194) & 15] as u32);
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
					i1429161c57f8772f(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v166, v167, v169, v184);
					v187 = (cx.fp as u64).wrapping_add(49152);
					core::ptr::copy((v187 as u64) as *const u8, (v185 as u64) as *mut u8, 24);
					core::ptr::copy((v185 as u64) as *const u8, (v178 as u64) as *mut u8, 24);
					i2f46d883f015e274(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v178);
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
											v302 = iab5dcb02e75059ca(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v266, v178, v291, v301, true);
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
												v349 = idf2ffc6c4e2bafd4(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v328, v178, v323);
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
								i2f46d883f015e274(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v178);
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
														v451 = i672d181d4df797fa(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v447, v178, v410);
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
																			v506 = (words1(bsl_r(v496, bsl_r(v503, splat(2u32 as u32), splat(1u32 as u32)), v494))[first(&v473) & 15] as u32);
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
																							v580 = iab5dcb02e75059ca(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v563, v548, v555, v560, ((((v577 & 255u32)) == 255u32)));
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
																v652 = i6027fdf6d4b2e561(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v646, v91, v163, v602, 0u32);
																v653 = (v652 as i32);
																v654 = i6027fdf6d4b2e561(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v646, v91, v163, v602, 1u32);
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
																v679 = i672d181d4df797fa(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v676, v178, v602);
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
																					v745 = (words1(bsl_r(v735, bsl_r(v742, splat(2u32 as u32), splat(1u32 as u32)), v733))[first(&v707) & 15] as u32);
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
																							if any(&v777) { (((v166.wrapping_add(((v716.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v776)[last(&v777)] as u32)); }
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
																							v798 = i0c617d972c27c76f(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v777, v166, v716);
																							v800 = bsl_r(v777, add_r(v697, splat(v798 as u32)), v697);
																							if v783 {
																								v838 = bsl_r(v777, add_r(v698, splat(1u32 as u32)), v698);
																								v840 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v698));
																								{ let i = words1(v840); stj_u32(v777, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v847, v848, v849, v850, v851) = (v838, v699, v700, v701, v702);
																								break 'b155;
																							} else {
																								if ((v745 == 1u32)) {
																									v854 = bsl_r(v777, add_r(v699, splat(1u32 as u32)), v699);
																									v856 = add_r(v594, mul_r(splat(4u32 as u32), v699));
																									{ let i = words1(v856); stj_u32(v777, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																													v892 = iab5dcb02e75059ca(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v875, v863, v869, v872, ((((v889 & 255u32)) == 255u32)));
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
																											{ let i = words1(v902); stj_u32(v881, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																											{ let i = words1(v916); stj_u32(v882, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v847, v848, v849, v850, v851) = (v698, v699, v908, v914, v702);
																											break 'b155;
																										} else {
																											v922 = bsl_r(v882, add_r(v702, splat(1u32 as u32)), v702);
																											v924 = add_r(v598, mul_r(splat(4u32 as u32), v702));
																											{ let i = words1(v924); stj_u32(v882, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																								v960 = add64(splat64(v166 as u64), cat_w(v958, R([vdupq_n_u32(0); 1])));
																								v961 = ld_u32(base_on(&v777, 0u64.wrapping_add((v166 as u64))), ix_on(v777, v958), 1);
																								{ let i = words1(v958); stj_u32(v777, orr_r(v961, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													v973 = i787030129e3e8133(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v166, v167);
													(((v972 as u64)) as *mut u32).write_unaligned(v973);
													(((v166.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v617)[last(&v154)] as u32));
													(((v166.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v618)[last(&v154)] as u32));
													(((v166.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v418)[last(&v154)] as u32));
													(((v170 as u64)) as *mut u32).write_unaligned(v171);
													(((v166.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v419)[last(&v154)] as u32));
													(((v166.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v594)[last(&v154)] as u32));
													(((v166.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v154)] as u32));
													(((v166.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v596)[last(&v154)] as u32));
													(((v166.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v422)[last(&v154)] as u32));
													(((v166.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v598)[last(&v154)] as u32));
													(((v166.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v619)[last(&v154)] as u32));
													(((v166.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v154)] as u32));
													(((v166.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v620)[last(&v154)] as u32));
													v1001 = cne_r(v621, splat(0u32 as u32));
													v1002 = and_r(v154, v1001);
													v1003 = any(&v1002);
													if v1003 {
														(((v166.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v621)[last(&v1002)] as u32));
														(((v166.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v622)[last(&v1002)] as i32));
														(((v166.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v623)[last(&v1002)] as u32));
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
													(((v1023 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v621))[last(&v1020)] as u32));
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

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69ba9fbf46d6675c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = ib29bb11ad35caf33(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i969aaf1e63f2b345(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, a3, a4, v20);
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
						v44 = i6f82782de47f6863(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let i = words1(iota(0)); stj_u64(v31, v44, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
			v53 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v54 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v55 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v56 = i951cafb6df7ba5a2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, splat64(a0 as u64), splat(v53 as u32), v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v76 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v75);
				v77 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v78 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v82 = lda_u32(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 1])), v60);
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

/// `wave_join_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69baec95078a7f21(cx: Cx) {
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
	if8e0d15550f95c55(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_lower_fn`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69dc28d55f12da5b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<2>, a11: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: R<1>;
	let mut v21: u32;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v146: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v166: R<2>;
	let mut v173: R<2>;
	let mut v180: R<2>;
	let mut v186: R<2>;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v210: R<1>;
	let mut v211: u32;
	let mut v212: R<1>;
	let mut v216: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<1>;
	let mut v375: R<1>;
	let mut v379: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v249: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v268: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v368: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v370: u32;
	'b3: {
		v3 = k;
		v16 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v40 = add64(a0, splat64(180u64 as u64));
		v41 = lda_u32(v40, v3);
		v42 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v3, a0, v41, a9, splat(2u32 as u32));
		v43 = lda_u32(v40, v3);
		v44 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v3, a0, v43, a9, splat(3u32 as u32));
		v45 = ib08b8117edb3fdd8(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v3, a0, a6, a7, a8, a9);
		v46 = if6fc159dd49c13a6(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v3, a0, a4, a5, a6, a7, a8, a9);
		v47 = fla((cx.fp as u64).wrapping_add(11264), 4);
		{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v49 = fla((cx.fp as u64).wrapping_add(10752), 4);
		v50 = fla((cx.fp as u64).wrapping_add(11008), 4);
		v51 = i7afa0f00af6be3c1(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v3, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, v46, v49, v50);
		v52 = v51;
		v53 = and_r(v3, v52);
		v54 = bic_r(v3, v52);
		v55 = any(&v53);
		if v55 {
			v57 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
			v58 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11008)) as *const u32).add(16 * r))));
			v59 = i81e3de12b61ed2c1(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v53, a1, v45, v46, v57, v58, v47);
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
			v74 = ibebbcfe7652c3bed(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v66, a1, v45, bsl_r(v71, sub_r(v46, splat(1u32 as u32)), splat(0u32 as u32)));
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
				v87 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(16 * r))));
				v88 = i60209e486a40856e(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v83, a1, v87);
				v89 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(16 * r))));
				v95 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v89)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v83);
				v96 = and_r(v95, splat(255u32 as u32));
				v98 = cne_r(v63, splat(0u32 as u32));
				v99 = and_r(v83, v98);
				v100 = any(&v99);
				if v100 {
					v105 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(16 * r))));
					v106 = add_r(splat(1u32 as u32), v63);
					v108 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v105));
					v113 = lda_u32(add64(a1, cat_w(add_r(v108, mul_r(splat(4u32 as u32), v106)), R([vdupq_n_u32(0); 1]))), v99);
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
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v83, splat(9u32 as u32));
			v146 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v146, v83, (lo::<1, 2>(v45)));
			v153 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v154 = add_r(v133, splat(1u32 as u32));
			sta_u32(v153, v83, v154);
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v83, v134);
			v166 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v166, v83, (lo::<1, 2>(v42)));
			v173 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v173, v83, (lo::<1, 2>(v44)));
			v180 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v180, v83, splat(4294967295u32 as u32));
			v186 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1])));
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
								v216 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v212)), R([vdupq_n_u32(0); 1])));
								sta_u32(v216, v206, splat(0u32 as u32));
								v219 = ceq_r(splat(v190 as u32), v133);
								v220 = bic_r(v206, v219);
								v223 = bsl_r(v220, and_r(R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((v211 as u32) % 32) as i32))))), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v224 = fla((cx.fp as u64).wrapping_add(15104), 8);
								{ let i = words1(iota(0)); stj_u64(v206, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
									v250 = i26e40f68b04ec694(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v228, a0, a1, a4, a5, a6, a7, a8, a9, v249, v224);
									v251 = bsl_r(v228, v250, splat(7u32 as u32));
									v253 = ceq_r(v251, splat(254u32 as u32));
									v254 = and_r(v228, v253);
									v255 = bsl_r(v254, splat(0u32 as u32), v251);
									{ let i = words1(iota(0)); stj_u64(v254, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
									v271 = i14f37b582d2034fc(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v239, a1, a2, v212, v270);
									v273 = cne_r(v271, splat(4294967295u32 as u32));
									v274 = and_r(v239, v273);
									v275 = bic_r(v239, v273);
									v276 = bsl_r(v274, splat(2u32 as u32), v236);
									v282 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v271, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v274);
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
									sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v212, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v306, v290);
									v352 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v212, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
									v353 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
									sta_u32(v352, v306, (lo::<1, 2>(v353)));
									v360 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v212, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
									v361 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
									sta_u32(v360, v306, (lo::<1, 2>(shr64(v361, (32u64 as u32) % 64))));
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

/// `consolidate_ixplaces_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a00195022302ea3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ib318b209bee3bbb0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a053a667bfa0966(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: i32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v30: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b5: {
		v3 = k;
		v13 = 0i32;
		v14 = 0u32;
		v16 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v17 = id51bdd7ac8ed395a(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 1]));
		v20 = and_r(v3, v19);
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				if ((v16 == 4294967295u32)) {
					v32 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v30 = i80860005638c8526(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v21, a3, a4, v16);
					v32 = v30;
					break 'b6;
				}
			}
			(v34, v35, v36, v37, v38) = (v21, splat(a1 as u32), splat(v14 as u32), splat(if false { u32::MAX } else { 0 }), v20);
			'l7: loop {
				'b12: {
					v39 = any(&v34);
					if v39 {
						v45 = cne_r(v35, splat(a2 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((cx.fp as u64).wrapping_add(9472), 80);
								v51 = fla((cx.fp as u64).wrapping_add(12032), 80);
								i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v46, a0, v35);
								v53 = fla((cx.fp as u64).wrapping_add(24064), 80);
								cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v46, 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v46, 80);
								v57 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v58 = bsl_r(v46, v57, v36);
								v59 = fla((cx.fp as u64).wrapping_add(15360), 80);
								cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(9472), &v46, 80);
								v61 = fla((cx.fp as u64).wrapping_add(15424), 80);
								v62 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v63 = v62;
								v64 = and_r(v46, v63);
								v65 = bic_r(v46, v63);
								v66 = any(&v64);
								if v66 {
									v69 = i5596223dbb4b2f30(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v64, v59, splat64(a3 as u64), a4);
									v71 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v69.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v74 = v71;
									break 'b15;
								} else {
									v74 = splat(v13 as u32);
									break 'b15;
								}
							}
							'b18: {
								v75 = any(&v65);
								if v75 {
									v77 = i8499cdad2a733b00(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v65, v59, v32, a4);
									v79 = bsl_r(v65, and_r(v77, splat(1)), v74);
									v82 = v79;
									break 'b18;
								} else {
									v82 = v74;
									break 'b18;
								}
							}
							v84 = cne_r(v82, R([vdupq_n_u32(0); 1]));
							v85 = and_r(v46, v84);
							v86 = bsl_r(v85, splat(if false { u32::MAX } else { 0 }), v37);
							v87 = orr_r(v38, v85);
							v88 = bic_r(v46, v87);
							v89 = bsl_r(v88, v58, v35);
							(v34, v35, v36, v37, v38) = (v88, v89, v58, v86, v87);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v41 = bic_r(v21, v38);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v37);
				v27 = v42;
				break 'b5;
			}
		} else {
			v27 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v27;
}

/// `consolidate_places`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a46fe897c3a4ade(cx: Cx) {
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
	i254bda8bfec1b75a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_encwords`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a610b04acacb6ba(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<2>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	v2 = k;
	v21 = add64(a0, splat64(248u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(308u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 1]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v91 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v92 = and_r(v29, v91);
				v93 = any(&v92);
				if v93 {
					v97 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v98 = lda_u64(v21, v92);
					v99 = lda_u32(v23, v92);
					v100 = add_r(v99, splat(64u32 as u32));
					v106 = lda_u32(add64(v98, cat_w(add_r(add_r(v100, mul_r(v97, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
					v108 = cle_r(v106, a2);
					v109 = and_r(v92, v108);
					v110 = bic_r(v92, v108);
					v111 = bsl_r(v109, v97, v31);
					v112 = bsl_r(v110, v97, v30);
					(v29, v30, v31) = (v92, v112, v111);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 1]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v72 = sub_r(a2, v71);
			v73 = fla((cx.fp as u64).wrapping_add(14592), 32);
			v75 = ceq_r(v51, splat(1u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = bsl_r(v76, v56, splat(0u32 as u32));
			v79 = ceq_r(v51, splat(2u32 as u32));
			v80 = bic_r(v2, v79);
			v81 = bsl_r(v80, v61, splat(0u32 as u32));
			v82 = fla((cx.fp as u64).wrapping_add(15616), 32);
			v83 = (l64(v21)[first(&v2) & 15] as u64);
			v85 = eq64(v21, splat64(v83 as u64));
			v86 = bic_r(v2, v85);
			v87 = any(&v86);
			if v87 {
				i3218fb40e1b0df12(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v21, v77, v81, v66);
				v116 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			} else {
				i21473683f88fe1eb(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v83, v77, v81, v66);
				v120 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			}
		}
		'b14: {
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(15616), &v2, 32);
			v124 = and_r(v2, v75);
			v125 = any(&v124);
			if v125 {
				'b15: {
					v127 = fla((cx.fp as u64).wrapping_add(16640), 32);
					v128 = (l64(v21)[first(&v124) & 15] as u64);
					v130 = eq64(v21, splat64(v128 as u64));
					v131 = bic_r(v124, v130);
					v132 = any(&v131);
					if v132 {
						i85ab33a4522ca0b9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v21, v56, v61);
						v159 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					} else {
						id254b4cdb2b9054c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v128, v56, v61);
						v163 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(16640), &v124, 32);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v136 = ceq_r(v46, splat(0u32 as u32));
		v137 = bic_r(v2, v136);
		v139 = add_r(v41, bsl_r(v137, splat(56u32 as u32), splat(48u32 as u32)));
		v142 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v145 = lda_u32(add64(a1, cat_w(v139, R([vdupq_n_u32(0); 1]))), v2);
		v149 = lo::<1, 2>(add64(v142, mul64(sx64(v145), splat64((8i64 as i64) as u64))));
		v153 = add64(a1, cat_w(add_r(v149, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 1])));
		v155 = i8e4f970eb4b26d57(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, a1, v41, v73, v46, bsl_r(v80, splat(0u32 as u32), v61), v72);
		sta_u64(v153, v2, v155);
		return ;
	}
}

/// `desc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a63324b6036d8cc(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = R(core::array::from_fn(|r| vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1))));
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a86a97d96b48a31(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	'b3: {
		v4 = k;
		v20 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = (v20.wrapping_shr(12u32 as u32) & 15u32);
		v24 = ic95df2d0dbd20655(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, a1, a2, 4u32, a3.wrapping_shr(7u32 as u32));
		v29 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a0, v24, (((a3 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32))).wrapping_mul(v22)), 8u32);
		if ((v22 >= 8u32)) {
			v32 = (!0u64);
			v39 = v32;
			break 'b3;
		} else {
			v37 = 1u64.wrapping_shl(((v22.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v39 = v37;
			break 'b3;
		}
	}
	return ((v29 & v39));
}

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6aa2ab7866f0e128(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: u64) {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v34: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v51: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: u64;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v97: u32;
	v3 = k;
	v15 = and_r(a1, splat(15));
	v16 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-4))));
	v17 = a2.checked_div(16u32).unwrap_or(0);
	(v19, v20) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v21 = id2959aa9ba3f16ed(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, v19, v20);
			v23 = cge_r(v15, splat(v20 as u32));
			v24 = and_r(v3, v23);
			v26 = bsl_w(v24, add64(v19, v21), v19);
			v27 = any(&v3);
			if v27 {
				v34 = v20.wrapping_shl(1u32 as u32);
				if v27 {
					if ((v34 < 16u32)) {
						(v19, v20) = (v26, v34);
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
		'b11: {
			v30 = ceq_r(v15, splat(15u32 as u32));
			v31 = and_r(v3, v30);
			v32 = any(&v31);
			if v32 {
				v42 = mul_r(splat(2u32 as u32), v16);
				v45 = add64(splat64(a3 as u64), mul64(cat_w(v42, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v42); stj_u32(v31, (lo::<1, 2>(v26)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v48 = add_r(v42, splat(1u32 as u32));
				v51 = add64(splat64(a3 as u64), mul64(cat_w(v48, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v48); stj_u32(v31, (lo::<1, 2>(shr64(v26, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v17)) {
				(v60, v61, v62) = (0u32, splat64(0u64 as u64), 0u64);
				'l14: loop {
					v63 = 2u32.wrapping_mul(v60);
					v68 = (((a3.wrapping_add((((v63.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v70 = ((v68 as u64)).wrapping_shl(32u64 as u32);
					v74 = (((a3.wrapping_add((((v63 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v70 | ((v74 as u64)));
					v78 = clt_r(splat(v60 as u32), v16);
					v79 = bic_r(v3, v78);
					v81 = add64(v61, bsl_w(v79, splat64(0u64 as u64), splat64(v76 as u64)));
					v82 = v62.wrapping_add(v76);
					if v27 {
						v97 = v60.wrapping_add(1u32);
						if v27 {
							if ((v97 < v17)) {
								(v60, v61, v62) = (v97, v81, v82);
								continue 'l14;
							} else {
								(v84, v85) = (v81, v82);
								break 'b15;
							}
						} else {
							(v84, v85) = (v81, v82);
							break 'b15;
						}
					} else {
						(v84, v85) = (v81, v82);
						break 'b15;
					}
				}
			} else {
				(v84, v85) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v88 = sub64(add64(v84, v26), a0);
		v89 = fla((cx.fp as u64).wrapping_add(3072), 16);
		{ let i = words1(iota(0)); stj_u64(v3, v88, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v3, splat64(v85 as u64), |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		return ;
	}
}

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b614f4243af3f9c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v74: R<2>;
	let mut v78: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: R<2>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	v6 = k;
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(82432);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i7ba4b6e0ce22ac45(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v6, a5, a3, a27);
	v57 = ceq_r(v55, splat(4294967295u32 as u32));
	v58 = and_r(v6, v57);
	v59 = bic_r(v6, v58);
	v60 = any(&v59);
	if v60 {
		'b5: {
			v62 = (words1(v55)[first(&v59) & 15] as u32);
			v63 = if1262ca77a0d9f08(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v59, a5, a3, v62);
			v65 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
			v66 = mul_r(v55, v65);
			v69 = add64(splat64(a1 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v71 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
			v74 = add64(splat64(a2 as u64), cat_w(mul_r(v55, v71), R([vdupq_n_u32(0); 1])));
			v78 = mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
			v80 = mul64(cat_w(v78, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
			v81 = add64(splat64(a4 as u64), v80);
			v82 = add64(splat64(a5 as u64), v80);
			v85 = add_r(mul_r(sub_r(splat(a27 as u32), v63), splat(16u32 as u32)), a28);
			v86 = lda_u32(a3, v59);
			v91 = lda_u32(add64(v81, mul64(cat_w(add_r(splat(0u32 as u32), v86), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
			v92 = cge_r(v85, v91);
			v93 = v92;
			v94 = bic_r(v59, v93);
			v95 = any(&v94);
			if v95 {
				v99 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v94, v78), 4);
				v100 = cne_r(v99, splat(0u32 as u32));
				v101 = v100;
				v102 = bic_r(v94, v101);
				v104 = ld_u32(base_on(&v102, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v102, v78), 4);
				v107 = bsl_r(v94, orr_r(v100, cne_r(v104, splat(0u32 as u32))), v92);
				v110 = v107;
				break 'b5;
			} else {
				v110 = v92;
				break 'b5;
			}
		}
		v111 = v110;
		v112 = and_r(v59, v111);
		v113 = orr_r(v58, v112);
		v114 = bic_r(v59, v113);
		v115 = any(&v114);
		if v115 {
			'b10: {
				v117 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v118 = fla((cx.fp as u64).wrapping_add(26880), 216);
				v119 = (l64(v69)[first(&v114) & 15] as u64);
				v120 = (l64(v74)[first(&v114) & 15] as u64);
				i730500f4f1d11f52(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v114, v49, v119, v120, true);
				v122 = fla((cx.fp as u64).wrapping_add(85504), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(85504), &v114, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v114, 216);
				v126 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v127 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v128 = add64(v69, splat64(4u64 as u64));
				v129 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v114, v66), 4);
				v130 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v114, v49, v129);
				v131 = fla((cx.fp as u64).wrapping_add(35840), 64);
				v132 = (l64(v130)[first(&v114) & 15] as u64);
				v134 = eq64(v130, splat64(v132 as u64));
				v135 = bic_r(v114, v134);
				v136 = any(&v135);
				if v136 {
					i3d8abdb320c73441(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v114, v130, v126);
					v140 = fla((cx.fp as u64).wrapping_add(68608), 64);
					cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(68608), &v114, 64);
					break 'b10;
				} else {
					i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v114, v132, v126);
					v144 = fla((cx.fp as u64).wrapping_add(68608), 64);
					cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(68608), &v114, 64);
					break 'b10;
				}
			}
			'b13: {
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v114, 64);
				v149 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v150 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v114, v66), 4);
				v151 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v114, v49, v150);
				v152 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v154 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v114, v66), 4);
				v155 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v114, v49, v154);
				v156 = fla((cx.fp as u64).wrapping_add(65536), 64);
				cpyb((cx.fp as u64).wrapping_add(65536), (cx.fp as u64).wrapping_add(33792), &v114, 64);
				v158 = ld_u64(((cx.fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
				v160 = lda_u32(add64(v158, splat64(4u64 as u64)), v114);
				v161 = fla((cx.fp as u64).wrapping_add(41472), 104);
				ifc44fb08a716a83f(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v114, v155, v117, v160);
				v163 = fla((cx.fp as u64).wrapping_add(79360), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(79360), &v114, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v114, 104);
				v167 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v169 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v170 = fla((cx.fp as u64).wrapping_add(65536), 216);
				cpyb((cx.fp as u64).wrapping_add(65536), (cx.fp as u64).wrapping_add(19968), &v114, 216);
				v172 = fla((cx.fp as u64).wrapping_add(65720), 216);
				v173 = ld_u64(((cx.fp as u64).wrapping_add(65720)) as *const u8, iota(0), 216);
				v175 = lda_u32(add64(v173, splat64(0u64 as u64)), v114);
				v178 = clt_r(v85, add_r(v175, splat(8u32 as u32)));
				v179 = and_r(v114, v178);
				v180 = any(&v179);
				if v180 {
					v182 = fla((cx.fp as u64).wrapping_add(44800), 288);
					i9a2b019e3e499a70(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v179, v117, v151);
					v184 = fla((cx.fp as u64).wrapping_add(90624), 288);
					cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(90624), &v179, 288);
					ie60df3f5a338c45d(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v179, v151, v152, v182, v85);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v189 = fla((cx.fp as u64).wrapping_add(54016), 20);
			if41c3c1c951951e5(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v114, v117);
			v191 = fla((cx.fp as u64).wrapping_add(75264), 20);
			cpyb((cx.fp as u64).wrapping_add(54016), (cx.fp as u64).wrapping_add(75264), &v114, 20);
			v193 = ld_u32(((cx.fp as u64).wrapping_add(54016)) as *const u8, iota(0), 20);
			v194 = fla((cx.fp as u64).wrapping_add(54784), 20);
			if41c3c1c951951e5(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v114, v117);
			cpyb((cx.fp as u64).wrapping_add(54784), (cx.fp as u64).wrapping_add(75264), &v114, 20);
			v198 = ld_u32(((cx.fp as u64).wrapping_add(54784).wrapping_add(8u64)) as *const u8, iota(0), 20);
			v199 = add_r(v193, v198);
			cpyb((cx.fp as u64).wrapping_add(65536), (cx.fp as u64).wrapping_add(33792), &v114, 64);
			v201 = ld_u64(((cx.fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
			v203 = lda_u32(add64(v201, splat64(4u64 as u64)), v114);
			v206 = clt_r(v85, mul_r(v199, v203));
			v207 = and_r(v114, v206);
			v208 = any(&v207);
			if v208 {
				v210 = fla((cx.fp as u64).wrapping_add(55552), 288);
				ie6a86294bb4a5e8c(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v207, v117, v151);
				v212 = fla((cx.fp as u64).wrapping_add(90624), 288);
				cpyb((cx.fp as u64).wrapping_add(55552), (cx.fp as u64).wrapping_add(90624), &v207, 288);
				v215 = lda_u32(add64(v149, splat64(36u64 as u64)), v207);
				v217 = cne_r(v215, splat(0u32 as u32));
				v218 = bic_r(v207, v217);
				i5690dbca535c4846(Cx { fp: cx.fp.wrapping_add(65536), ..cx }, v207, v151, v152, v210, bsl_r(v218, v167, v169), v85);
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
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b6218236ca4bc53(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: bool, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	'b3: {
		v1 = k;
		if a3 {
			v12 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v16 = v12;
			break 'b3;
		} else {
			v14 = lda_u32(a1, v1);
			v16 = v14;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v18 = lda_u32(a1, v1);
			v23 = v18;
			break 'b6;
		} else {
			v21 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v23 = v21;
			break 'b6;
		}
	}
	'b9: {
		v24 = i0d79113a791c869e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v16, a4);
		v25 = ceq_r(v24, R([vdupq_n_u32(0); 1]));
		v26 = v25;
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = i0d79113a791c869e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v27, a0, v23, a4);
			v31 = bsl_r(v27, v30, v25);
			v34 = v31;
			break 'b9;
		} else {
			v34 = v25;
			break 'b9;
		}
	}
	'b14: {
		v35 = v34;
		v36 = and_r(v1, v35);
		v37 = bic_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			'b15: {
				v40 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v37, a0, v16, a4, splat(a2 as u32));
				sta_u64(a5, v37, v40);
				v42 = lda_u64(a5, v37);
				v43 = (words1(v23)[first(&v37) & 15] as u32);
				v44 = i76a222cd9d40d4e7(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v37, a0, v43, a2, v42);
				v46 = ceq_r(cne_r(v44, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 1]));
				v47 = v46;
				v48 = and_r(v37, v47);
				v49 = any(&v48);
				if v49 {
					v54 = lda_u64(a5, v48);
					v55 = (words1(v16)[first(&v48) & 15] as u32);
					v56 = i76a222cd9d40d4e7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v48, a0, v55, a2, v54);
					v58 = bsl_r(v48, ceq_r(v56, a4), v46);
					v61 = v58;
					break 'b15;
				} else {
					v61 = v46;
					break 'b15;
				}
			}
			v62 = bsl_r(v37, v61, splat(if false { u32::MAX } else { 0 }));
			v52 = v62;
			break 'b14;
		} else {
			v52 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v52;
}

/// `layer_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b94e8ae66fa8f3c(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v18: i64;
	let mut v20: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v31: u64;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v3);
			v15 = lda_u64(a0, v3);
			v18 = (((112u32 & ((!7u32)))) as i64);
			v20 = lda_u32(add64(v15, splat64(112u64 as u64)), v3);
			v26 = add64(v14, cat_w((lo::<1, 2>(add64(splat64(v18 as u64), mul64(sx64(v20), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v29 = add64(v26, splat64(((a1.wrapping_mul(120u32) as u64)) as u64));
			v33 = v29;
			break 'b3;
		} else {
			v31 = i78833929ffe65c23(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, a1);
			v33 = splat64(v31 as u64);
			break 'b3;
		}
	}
	return v33;
}

