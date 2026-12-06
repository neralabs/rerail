//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i431129cb00b2d471(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v27: R<1>;
	let mut v58: R<1>;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: bool;
	let mut v123: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: R<1>;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v148: u64;
	let mut v150: u64;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v164: R<1>;
	let mut v165: u32;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v236: R<1>;
	let mut v237: u32;
	let mut v175: u32;
	let mut v178: u32;
	let mut v182: u32;
	let mut v186: u32;
	let mut v187: bool;
	let mut v238: bool;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v288: R<1>;
	let mut v289: u32;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v247: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v253: bool;
	let mut v290: bool;
	let mut v203: u32;
	let mut v207: u32;
	let mut v208: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<1>;
	let mut v258: u32;
	let mut v263: u32;
	let mut v267: u32;
	let mut v268: bool;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v338: R<1>;
	let mut v339: u32;
	let mut v226: bool;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: u32;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v299: u32;
	let mut v303: u32;
	let mut v304: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v310: u32;
	let mut v312: bool;
	let mut v340: bool;
	let mut v231: R<1>;
	let mut v233: u32;
	let mut v277: u32;
	let mut v315: bool;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v373: R<1>;
	let mut v374: u32;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v349: u32;
	let mut v353: u32;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v380: bool;
	let mut v285: u32;
	let mut v326: u64;
	let mut v327: u32;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v395: u32;
	let mut v398: u32;
	let mut v402: u32;
	let mut v406: u32;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v335: u32;
	let mut v370: u32;
	let mut v415: bool;
	let mut v426: R<1>;
	let mut v427: u32;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v551: R<1>;
	let mut v554: R<1>;
	let mut v555: u32;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v433: bool;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v568: bool;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v543: u32;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v446: u32;
	let mut v450: u32;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v464: u32;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v470: u32;
	let mut v585: u32;
	let mut v588: u32;
	let mut v592: u32;
	let mut v596: u32;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v604: R<1>;
	let mut v605: i64;
	let mut v606: i32;
	let mut v607: i64;
	let mut v608: u32;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v913: u64;
	let mut v914: u32;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: bool;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v632: bool;
	let mut v646: R<1>;
	let mut v647: u32;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v955: u64;
	let mut v957: u32;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: bool;
	let mut v540: u32;
	let mut v491: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v656: bool;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v499: bool;
	let mut v502: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v910: u32;
	let mut v516: u32;
	let mut v520: u32;
	let mut v521: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v527: R<1>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v664: u32;
	let mut v669: u32;
	let mut v673: u32;
	let mut v674: u32;
	let mut v678: u32;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v692: u32;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v698: u32;
	let mut v533: bool;
	let mut v534: R<1>;
	let mut v537: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v538: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: bool;
	let mut v720: u64;
	let mut v721: u32;
	let mut v724: R<1>;
	let mut v725: u32;
	let mut v726: R<1>;
	let mut v907: u32;
	let mut v727: bool;
	let mut v755: bool;
	let mut v729: R<1>;
	let mut v759: R<1>;
	let mut v762: R<1>;
	let mut v730: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v741: R<1>;
	let mut v744: u64;
	let mut v745: u32;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: u32;
	let mut v750: R<1>;
	let mut v751: u32;
	let mut v753: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: bool;
	let mut v791: R<1>;
	let mut v793: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v767: bool;
	let mut v870: R<1>;
	let mut v871: u32;
	let mut v872: R<1>;
	let mut v807: R<1>;
	let mut v809: R<1>;
	let mut v814: bool;
	let mut v775: u32;
	let mut v777: R<1>;
	let mut v780: R<1>;
	let mut v873: bool;
	let mut v819: u32;
	let mut v820: u32;
	let mut v821: bool;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: bool;
	let mut v827: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: bool;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v875: R<1>;
	let mut v833: bool;
	let mut v834: R<1>;
	let mut v837: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v787: u32;
	let mut v883: R<1>;
	let mut v886: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v838: R<1>;
	let mut v841: R<1>;
	let mut v843: R<1>;
	let mut v849: R<1>;
	let mut v896: u32;
	let mut v899: R<1>;
	let mut v901: R<2>;
	let mut v902: R<1>;
	let mut v850: bool;
	let mut v855: R<1>;
	let mut v857: R<1>;
	let mut v863: R<1>;
	let mut v865: R<1>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 1]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (fp as u64).wrapping_add(7936);
	v89 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(44544), v27);
	v91 = (fp as u64).wrapping_add(61440);
	core::ptr::copy((v91 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v94 = i1589d6829c219f01(cx, fp.wrapping_add(44544), v27, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = i31c96e1c255d59d3(cx, fp.wrapping_add(44544), v27, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v86) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v114 = v113.wrapping_add(360u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = (v115 != 0u32);
			if v116 {
				v123 = v116;
				break 'b5;
			} else {
				v120 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v121 = (v120 != 0u32);
				v123 = v121;
				break 'b5;
			}
		}
		if v123 {
			return ;
		} else {
			v128 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(8u32) as u32), a28);
			v133 = (((v112.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v135 = cge_r(v128, splat(v133 as u32));
			v136 = and_r(v27, v135);
			v137 = bic_r(v27, v136);
			v138 = any(&v137);
			if v138 {
				v141 = cne_r(v128, splat(0u32 as u32));
				v142 = and_r(v137, v141);
				v143 = orr_r(v136, v142);
				v144 = bic_r(v137, v143);
				v145 = any(&v144);
				if v145 {
					v148 = (fp as u64).wrapping_add(26880);
					i144cdde0eb2c3645(cx, fp.wrapping_add(44544), v144, v88, v105);
					v150 = (fp as u64).wrapping_add(59392);
					core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 216);
					v153 = (((v148.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v155 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v156 = i3da52405010071fc(cx, fp.wrapping_add(44544), v144, v88, v155);
					v157 = if02c3fdb2beef035(cx, fp.wrapping_add(44544), v144, v88, v105);
					v159 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v160 = v156.wrapping_add(504u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					(v164, v165) = (v144, 0u32);
					'l12: loop {
						'b17: {
							v166 = any(&v164);
							if v166 {
								v169 = splat(if ((v165 < v157)) { u32::MAX } else { 0 });
								v170 = and_r(v164, v169);
								v171 = any(&v170);
								if v171 {
									'b22: {
										v175 = 2784u32.wrapping_add(16u32.wrapping_mul(v165));
										v178 = (((v156.wrapping_add(((v175 as u64))) as u64)) as *const u32).read_unaligned();
										v182 = (((v156.wrapping_add(((v175.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v186 = (((v156.wrapping_add(((v175.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v187 = (v186 == 0u32);
										if v187 {
											v191 = bsl_r(v170, splat(if ((v182 > 0u32)) { u32::MAX } else { 0 }), splat(if v187 { u32::MAX } else { 0 }));
											v194 = v191;
											break 'b22;
										} else {
											v194 = splat(if v187 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									'b34: {
										v195 = v194;
										v196 = and_r(v170, v195);
										v197 = any(&v196);
										if v197 {
											'b39: {
												v203 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v178)) as u64))) as u64)) as *const u32).read_unaligned();
												v207 = (((v156.wrapping_add(((v203.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												v208 = (v207 != 0u32);
												v209 = splat(if v208 { u32::MAX } else { 0 });
												v210 = and_r(v196, v209);
												v211 = any(&v210);
												if v211 {
													v226 = i3ce3ad7665636a95(cx, fp.wrapping_add(44544), v210, v156, v203);
													v227 = bsl_r(v210, splat(if v226 { u32::MAX } else { 0 }), splat(if v208 { u32::MAX } else { 0 }));
													v230 = v227;
													break 'b39;
												} else {
													v230 = splat(if v208 { u32::MAX } else { 0 });
													break 'b39;
												}
											}
											v231 = bsl_r(v196, v230, splat(if false { u32::MAX } else { 0 }));
											v214 = v231;
											break 'b34;
										} else {
											v214 = splat(if false { u32::MAX } else { 0 });
											break 'b34;
										}
									}
									v217 = v156.wrapping_add(((v175.wrapping_add(8u32) as u64)));
									v218 = v214;
									v219 = bic_r(v170, v218);
									v221 = (words1(bsl_r(v219, splat(0u32 as u32), splat(1u32 as u32)))[first(&v170) & 7] as u32);
									(((v217 as u64)) as *mut u32).write_unaligned(v221);
									v223 = bic_r(v170, v143);
									v224 = any(&v223);
									if v224 {
										v233 = v165.wrapping_add(1u32);
										(v164, v165) = (v223, v233);
										continue 'l12;
									} else {
										(v236, v237) = (v144, 0u32);
										break 'b17;
									}
								} else {
									(v236, v237) = (v144, 0u32);
									break 'b17;
								}
							} else {
								(v236, v237) = (v144, 0u32);
								break 'b17;
							}
						}
						'l17: loop {
							'b25: {
								v238 = any(&v236);
								if v238 {
									v241 = splat(if ((v237 < v157)) { u32::MAX } else { 0 });
									v242 = and_r(v236, v241);
									v243 = any(&v242);
									if v243 {
										'b35: {
											v247 = 2784u32.wrapping_add(16u32.wrapping_mul(v237));
											v250 = v156.wrapping_add(((v247.wrapping_add(8u32) as u64)));
											v251 = (((v250 as u64)) as *const u32).read_unaligned();
											v253 = (((v251 & 1u32)) != 0u32);
											if v253 {
												v258 = (((v156.wrapping_add(((v247 as u64))) as u64)) as *const u32).read_unaligned();
												v263 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v258)) as u64))) as u64)) as *const u32).read_unaligned();
												v267 = (((v156.wrapping_add(((v263.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v268 = i8cad702fbca140eb(cx, fp.wrapping_add(46592), v242, v156, v157, v159, v267, v267);
												v269 = bsl_r(v242, splat(if v268 { u32::MAX } else { 0 }), splat(if v253 { u32::MAX } else { 0 }));
												v272 = v269;
												break 'b35;
											} else {
												v272 = splat(if v253 { u32::MAX } else { 0 });
												break 'b35;
											}
										}
										'b48: {
											v273 = v272;
											v274 = and_r(v242, v273);
											v275 = any(&v274);
											if v275 {
												v277 = (((v250 as u64)) as *const u32).read_unaligned();
												(((v250 as u64)) as *mut u32).write_unaligned(((v277 | 2u32)));
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v282 = bic_r(v242, v143);
										v283 = any(&v282);
										if v283 {
											v285 = v237.wrapping_add(1u32);
											(v236, v237) = (v282, v285);
											continue 'l17;
										} else {
											(v288, v289) = (v144, 0u32);
											break 'b25;
										}
									} else {
										(v288, v289) = (v144, 0u32);
										break 'b25;
									}
								} else {
									(v288, v289) = (v144, 0u32);
									break 'b25;
								}
							}
							'l25: loop {
								'b38: {
									v290 = any(&v288);
									if v290 {
										v293 = splat(if ((v289 < v157)) { u32::MAX } else { 0 });
										v294 = and_r(v288, v293);
										v295 = any(&v294);
										if v295 {
											'b49: {
												v299 = 2784u32.wrapping_add(16u32.wrapping_mul(v289));
												v303 = (((v156.wrapping_add(((v299.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v304 = (v303 == 0u32);
												v305 = splat(if v304 { u32::MAX } else { 0 });
												v306 = and_r(v294, v305);
												v310 = (((base_on(&v306, (v156.wrapping_add(((v299.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v312 = (v304 & ((v310 > 0u32)));
												if v312 {
													v315 = i802d95419415ae6a(cx, fp.wrapping_add(44544), v294, v156, v157, v159, v289);
													v316 = bsl_r(v294, splat(if v315 { u32::MAX } else { 0 }), splat(if v312 { u32::MAX } else { 0 }));
													v319 = v316;
													break 'b49;
												} else {
													v319 = splat(if v312 { u32::MAX } else { 0 });
													break 'b49;
												}
											}
											'b61: {
												v320 = v319;
												v321 = and_r(v294, v320);
												v322 = any(&v321);
												if v322 {
													v326 = v156.wrapping_add(((v299.wrapping_add(8u32) as u64)));
													v327 = (((v326 as u64)) as *const u32).read_unaligned();
													(((v326 as u64)) as *mut u32).write_unaligned(((v327 | 8u32)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v332 = bic_r(v294, v143);
											v333 = any(&v332);
											if v333 {
												v335 = v289.wrapping_add(1u32);
												(v288, v289) = (v332, v335);
												continue 'l25;
											} else {
												(v338, v339) = (v144, 0u32);
												break 'b38;
											}
										} else {
											(v338, v339) = (v144, 0u32);
											break 'b38;
										}
									} else {
										(v338, v339) = (v144, 0u32);
										break 'b38;
									}
								}
								'l38: loop {
									'b52: {
										v340 = any(&v338);
										if v340 {
											v343 = splat(if ((v339 < v157)) { u32::MAX } else { 0 });
											v344 = and_r(v338, v343);
											v345 = any(&v344);
											if v345 {
												'b62: {
													v349 = 2784u32.wrapping_add(16u32.wrapping_mul(v339));
													v353 = (((v156.wrapping_add(((v349.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v356 = splat(if ((((v353 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
													v357 = and_r(v344, v356);
													v358 = any(&v357);
													if v358 {
														(((v156.wrapping_add(((v349.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v367 = bic_r(v344, v143);
												v368 = any(&v367);
												if v368 {
													v370 = v339.wrapping_add(1u32);
													(v338, v339) = (v367, v370);
													continue 'l38;
												} else {
													(v373, v374, v375, v376, v377, v378, v379) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v373, v374, v375, v376, v377, v378, v379) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v373, v374, v375, v376, v377, v378, v379) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b52;
										}
									}
									'l52: loop {
										'b65: {
											v380 = any(&v373);
											if v380 {
												v389 = splat(if ((v374 < v157)) { u32::MAX } else { 0 });
												v390 = and_r(v373, v389);
												v391 = any(&v390);
												if v391 {
													'b75: {
														v395 = 2784u32.wrapping_add(16u32.wrapping_mul(v374));
														v398 = (((v156.wrapping_add(((v395 as u64))) as u64)) as *const u32).read_unaligned();
														v402 = (((v156.wrapping_add(((v395.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														v406 = (((v156.wrapping_add(((v395.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v408 = splat(if ((v406 != 0u32)) { u32::MAX } else { 0 });
														v409 = and_r(v390, v408);
														v410 = bic_r(v390, v409);
														v411 = bic_r(v410, v143);
														v412 = any(&v411);
														if v412 {
															v415 = i0a1d411ed3c061bd(cx, fp.wrapping_add(44544), v411, v156, v157, v159, v374);
															(v426, v427, v428, v429, v430, v431, v432) = (v411, 0u32, v375, v376, v377, v378, v379);
															'l74: loop {
																v433 = any(&v426);
																if v433 {
																	v436 = splat(if ((v427 < v402)) { u32::MAX } else { 0 });
																	v437 = and_r(v426, v436);
																	v438 = any(&v437);
																	if v438 {
																		'b100: {
																			'b96: {
																				v446 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v398.wrapping_add(v427))) as u64))) as u64)) as *const u32).read_unaligned();
																				v450 = (((v156.wrapping_add(((v446.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v452 = splat(if ((v450 == 0u32)) { u32::MAX } else { 0 });
																				v453 = and_r(v437, v452);
																				v454 = bic_r(v437, v453);
																				v456 = splat(if ((v450 == 2u32)) { u32::MAX } else { 0 });
																				v457 = and_r(v454, v456);
																				v458 = bsl_r(v457, splat(3u32 as u32), splat(0u32 as u32));
																				v459 = orr_r(v453, v457);
																				v460 = bic_r(v454, v459);
																				v464 = (((base_on(&v460, (v156.wrapping_add(((v446.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				v466 = splat(if ((v464 == 4294967295u32)) { u32::MAX } else { 0 });
																				v467 = bic_r(v460, v466);
																				v470 = (words1(bsl_r(v460, bsl_r(v467, splat(2u32 as u32), splat(1u32 as u32)), v458))[first(&v437) & 7] as u32);
																				if v415 {
																					if ((v470 == 3u32)) {
																						(v479, v480, v481, v482, v483) = (v428, v429, v430, v431, v432);
																						break 'b100;
																					} else {
																						break 'b96;
																					}
																				} else {
																					break 'b96;
																				}
																			}
																			if v438 {
																				'b114: {
																					if ((v470 == 0u32)) {
																						v491 = bsl_r(v437, add_r(v428, splat(1u32 as u32)), v428);
																						(v495, v496, v497, v498) = (v491, v429, v430, v431);
																						break 'b114;
																					} else {
																						if ((v470 == 1u32)) {
																							v502 = bsl_r(v437, add_r(v429, splat(1u32 as u32)), v429);
																							(v495, v496, v497, v498) = (v428, v502, v430, v431);
																							break 'b114;
																						} else {
																							if ((v470 == 2u32)) {
																								v507 = bsl_r(v437, add_r(v430, splat(1u32 as u32)), v430);
																								(v495, v496, v497, v498) = (v428, v429, v507, v431);
																								break 'b114;
																							} else {
																								v510 = bsl_r(v437, add_r(v431, splat(1u32 as u32)), v431);
																								(v495, v496, v497, v498) = (v428, v429, v430, v510);
																								break 'b114;
																							}
																						}
																					}
																				}
																				'b129: {
																					v499 = (v470 == 2u32);
																					if v499 {
																						'b132: {
																							v516 = (((v156.wrapping_add(((v446.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v520 = (((v156.wrapping_add(((v446.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v521 = (v516 == v520);
																							v522 = splat(if v521 { u32::MAX } else { 0 });
																							v523 = bic_r(v437, v522);
																							v524 = any(&v523);
																							if v524 {
																								v533 = i8cad702fbca140eb(cx, fp.wrapping_add(46592), v523, v156, v157, v159, v516, v520);
																								v534 = bsl_r(v523, splat(if v533 { u32::MAX } else { 0 }), splat(if v521 { u32::MAX } else { 0 }));
																								v537 = v534;
																								break 'b132;
																							} else {
																								v537 = splat(if v521 { u32::MAX } else { 0 });
																								break 'b132;
																							}
																						}
																						v538 = bsl_r(v437, v537, splat(if v499 { u32::MAX } else { 0 }));
																						v527 = v538;
																						break 'b129;
																					} else {
																						v527 = splat(if v499 { u32::MAX } else { 0 });
																						break 'b129;
																					}
																				}
																				v528 = v527;
																				v529 = and_r(v437, v528);
																				v531 = bsl_r(v529, add_r(v432, splat(1u32 as u32)), v432);
																				(v479, v480, v481, v482, v483) = (v495, v496, v497, v498, v531);
																				break 'b100;
																			} else {
																				(v479, v480, v481, v482, v483) = (v428, v429, v430, v431, v432);
																				break 'b100;
																			}
																		}
																		v484 = bic_r(v437, v143);
																		v485 = any(&v484);
																		if v485 {
																			v540 = v427.wrapping_add(1u32);
																			(v426, v427, v428, v429, v430, v431, v432) = (v484, v540, v479, v480, v481, v482, v483);
																			continue 'l74;
																		} else {
																			(v418, v419, v420, v421, v422) = (v479, v480, v481, v482, v483);
																			break 'b75;
																		}
																	} else {
																		(v418, v419, v420, v421, v422) = (v428, v429, v430, v431, v432);
																		break 'b75;
																	}
																} else {
																	(v418, v419, v420, v421, v422) = (v428, v429, v430, v431, v432);
																	break 'b75;
																}
															}
														} else {
															(v418, v419, v420, v421, v422) = (v375, v376, v377, v378, v379);
															break 'b75;
														}
													}
													v423 = bic_r(v390, v143);
													v424 = any(&v423);
													if v424 {
														v543 = v374.wrapping_add(1u32);
														(v373, v374, v375, v376, v377, v378, v379) = (v423, v543, v418, v419, v420, v421, v422);
														continue 'l52;
													} else {
														(v382, v383, v384, v385, v386) = (v418, v419, v420, v422, v421);
														break 'b65;
													}
												} else {
													(v382, v383, v384, v385, v386) = (v375, v376, v377, v379, v378);
													break 'b65;
												}
											} else {
												(v382, v383, v384, v385, v386) = (v375, v376, v377, v379, v378);
												break 'b65;
											}
										}
										if v145 {
											v547 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v382));
											v549 = add_r(v547, mul_r(splat(4u32 as u32), v383));
											v551 = add_r(v549, mul_r(splat(4u32 as u32), v384));
											(v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v385, splat(0u32 as u32));
											'l76: loop {
												'b87: {
													v568 = any(&v554);
													if v568 {
														v579 = splat(if ((v555 < v157)) { u32::MAX } else { 0 });
														v580 = and_r(v554, v579);
														v581 = any(&v580);
														if v581 {
															'b97: {
																v585 = 2784u32.wrapping_add(16u32.wrapping_mul(v555));
																v588 = (((v156.wrapping_add(((v585 as u64))) as u64)) as *const u32).read_unaligned();
																v592 = (((v156.wrapping_add(((v585.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v596 = (((v156.wrapping_add(((v585.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v598 = splat(if ((v596 != 0u32)) { u32::MAX } else { 0 });
																v599 = and_r(v580, v598);
																v600 = any(&v599);
																if v600 {
																	v604 = bsl_r(v599, add_r(v556, splat(1u32 as u32)), v556);
																	v605 = i5806d272adc688ee(cx, fp.wrapping_add(44544), v599, v88, v153, v555, 0u32);
																	v606 = (v605 as i32);
																	v607 = i5806d272adc688ee(cx, fp.wrapping_add(44544), v599, v88, v153, v555, 1u32);
																	v608 = (v607 as u32);
																	v609 = ceq_r(v557, splat(0u32 as u32));
																	v611 = orr_r(v609, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v606 as u32).0[r]), vreinterpretq_s32_u32(v558.0[r])))));
																	v612 = ceq_r(splat(v606 as u32), v558);
																	v616 = orr_r(v611, and_r(v612, clt_r(splat(v608 as u32), v559)));
																	v617 = and_r(v599, v616);
																	v618 = bsl_r(v617, splat(v606 as u32), v558);
																	v619 = bsl_r(v617, splat(v608 as u32), v559);
																	v620 = bsl_r(v617, splat(v596 as u32), v557);
																	(v623, v624, v625, v626, v627) = (v599, v604, v620, v618, v619);
																	break 'b97;
																} else {
																	(v623, v624, v625, v626, v627) = (v58, v556, v557, v558, v559);
																	break 'b97;
																}
															}
															'b111: {
																v628 = bic_r(v580, v623);
																v629 = bic_r(v628, v143);
																v630 = any(&v629);
																if v630 {
																	v632 = i0a1d411ed3c061bd(cx, fp.wrapping_add(44544), v629, v156, v157, v159, v555);
																	(v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v629, 0u32, v560, v561, v562, v563, v564, v565, v566, v567);
																	'l110: loop {
																		v656 = any(&v646);
																		if v656 {
																			v659 = splat(if ((v647 < v592)) { u32::MAX } else { 0 });
																			v660 = and_r(v646, v659);
																			v661 = any(&v660);
																			if v661 {
																				'b136: {
																					'b135: {
																						v664 = v588.wrapping_add(v647);
																						v669 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v664)) as u64))) as u64)) as *const u32).read_unaligned();
																						v673 = (((v156.wrapping_add(((v669.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v674 = v669.wrapping_add(48u32);
																						v678 = (((v156.wrapping_add(((v669.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v680 = splat(if ((v678 == 0u32)) { u32::MAX } else { 0 });
																						v681 = and_r(v660, v680);
																						v682 = bic_r(v660, v681);
																						v684 = splat(if ((v678 == 2u32)) { u32::MAX } else { 0 });
																						v685 = and_r(v682, v684);
																						v686 = bsl_r(v685, splat(3u32 as u32), splat(0u32 as u32));
																						v687 = orr_r(v681, v685);
																						v688 = bic_r(v682, v687);
																						v692 = (((base_on(&v688, (v156.wrapping_add(((v669.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v694 = splat(if ((v692 == 4294967295u32)) { u32::MAX } else { 0 });
																						v695 = bic_r(v688, v694);
																						v698 = (words1(bsl_r(v688, bsl_r(v695, splat(2u32 as u32), splat(1u32 as u32)), v686))[first(&v660) & 7] as u32);
																						if v632 {
																							if ((v698 == 3u32)) {
																								(v707, v708, v709, v710, v711, v712, v713, v714) = (v648, v649, v650, v651, v652, v653, v654, v655);
																								break 'b136;
																							} else {
																								break 'b135;
																							}
																						} else {
																							break 'b135;
																						}
																					}
																					if v661 {
																						v720 = v156.wrapping_add(((v669.wrapping_add(8u32) as u64)));
																						v721 = (((v720 as u64)) as *const u32).read_unaligned();
																						(v724, v725, v726) = (v660, 0u32, splat(4294967295u32 as u32));
																						'l141: loop {
																							'b146: {
																								v727 = any(&v724);
																								if v727 {
																									'b147: {
																										v755 = (v725 < 8u32);
																										if v755 {
																											v759 = bsl_r(v724, ceq_r(v726, splat(4294967295u32 as u32)), splat(if v755 { u32::MAX } else { 0 }));
																											v762 = v759;
																											break 'b147;
																										} else {
																											v762 = splat(if v755 { u32::MAX } else { 0 });
																											break 'b147;
																										}
																									}
																									v763 = v762;
																									v764 = and_r(v724, v763);
																									v765 = any(&v764);
																									if v765 {
																										'b160: {
																											v767 = (v721 != 0u32);
																											if v767 {
																												v775 = (((v156.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v725))) as u64))) as u64)) as *const u32).read_unaligned();
																												v777 = bsl_r(v764, splat(if ((v775 == v721)) { u32::MAX } else { 0 }), splat(if v767 { u32::MAX } else { 0 }));
																												v780 = v777;
																												break 'b160;
																											} else {
																												v780 = splat(if v767 { u32::MAX } else { 0 });
																												break 'b160;
																											}
																										}
																										v781 = v780;
																										v782 = and_r(v764, v781);
																										v783 = bsl_r(v782, splat(v725 as u32), v726);
																										v784 = bic_r(v764, v143);
																										v785 = any(&v784);
																										if v785 {
																											v787 = v725.wrapping_add(1u32);
																											(v724, v725, v726) = (v784, v787, v783);
																											continue 'l141;
																										} else {
																											v729 = v783;
																											break 'b146;
																										}
																									} else {
																										v729 = v726;
																										break 'b146;
																									}
																								} else {
																									v729 = v726;
																									break 'b146;
																								}
																							}
																							'b152: {
																								v730 = bic_r(v660, v143);
																								if any(&v730) { (((v156.wrapping_add(((v669.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v729)[last(&v730)] as u32)); }
																								v735 = ceq_r(v729, splat(4294967295u32 as u32));
																								v736 = (v698 == 0u32);
																								v738 = and_r(v735, splat(if v736 { u32::MAX } else { 0 }));
																								v739 = and_r(v730, v738);
																								v741 = bsl_r(v739, add_r(v648, splat(1u32 as u32)), v648);
																								v744 = v156.wrapping_add(((v669.wrapping_add(28u32) as u64)));
																								v745 = (((base_on(&v730, (v744 as u64)) as u64)) as *const u32).read_unaligned();
																								v747 = cgt_r(splat(v745 as u32), v649);
																								v748 = and_r(v730, v747);
																								v749 = (((base_on(&v748, (v744 as u64)) as u64)) as *const u32).read_unaligned();
																								v750 = bsl_r(v748, splat(v749 as u32), v649);
																								v751 = ib66b28ff471ff25e(cx, fp.wrapping_add(44544), v730, v156, v669);
																								v753 = bsl_r(v730, add_r(v650, splat(v751 as u32)), v650);
																								if v736 {
																									v791 = bsl_r(v730, add_r(v651, splat(1u32 as u32)), v651);
																									v793 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v651));
																									{ let i = words1(v793); stj_u32(v730, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v800, v801, v802, v803, v804) = (v791, v652, v653, v654, v655);
																									break 'b152;
																								} else {
																									if ((v698 == 1u32)) {
																										v807 = bsl_r(v730, add_r(v652, splat(1u32 as u32)), v652);
																										v809 = add_r(v547, mul_r(splat(4u32 as u32), v652));
																										{ let i = words1(v809); stj_u32(v730, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v800, v801, v802, v803, v804) = (v651, v807, v653, v654, v655);
																										break 'b152;
																									} else {
																										'b165: {
																											v814 = (v698 == 2u32);
																											if v814 {
																												'b171: {
																													v819 = (((base_on(&v730, (v156.wrapping_add(((v674.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																													v820 = (((base_on(&v730, (v720 as u64)) as u64)) as *const u32).read_unaligned();
																													v821 = (v819 == v820);
																													v822 = splat(if v821 { u32::MAX } else { 0 });
																													v823 = bic_r(v730, v822);
																													v824 = any(&v823);
																													if v824 {
																														v833 = i8cad702fbca140eb(cx, fp.wrapping_add(46592), v823, v156, v157, v159, v819, v820);
																														v834 = bsl_r(v823, splat(if v833 { u32::MAX } else { 0 }), splat(if v821 { u32::MAX } else { 0 }));
																														v837 = v834;
																														break 'b171;
																													} else {
																														v837 = splat(if v821 { u32::MAX } else { 0 });
																														break 'b171;
																													}
																												}
																												v838 = bsl_r(v730, v837, splat(if v814 { u32::MAX } else { 0 }));
																												v827 = v838;
																												break 'b165;
																											} else {
																												v827 = splat(if v814 { u32::MAX } else { 0 });
																												break 'b165;
																											}
																										}
																										'b178: {
																											v828 = v827;
																											v829 = and_r(v730, v828);
																											v830 = bic_r(v730, v828);
																											v831 = any(&v829);
																											if v831 {
																												v841 = bsl_r(v829, add_r(v653, splat(1u32 as u32)), v653);
																												v843 = add_r(v549, mul_r(splat(4u32 as u32), v653));
																												{ let i = words1(v843); stj_u32(v829, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v849 = v841;
																												break 'b178;
																											} else {
																												v849 = v653;
																												break 'b178;
																											}
																										}
																										v850 = any(&v830);
																										if v850 {
																											if v814 {
																												v855 = bsl_r(v830, add_r(v654, splat(1u32 as u32)), v654);
																												v857 = add_r(v549, mul_r(splat(4u32 as u32), v654));
																												{ let i = words1(v857); stj_u32(v830, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v800, v801, v802, v803, v804) = (v651, v652, v849, v855, v655);
																												break 'b152;
																											} else {
																												v863 = bsl_r(v830, add_r(v655, splat(1u32 as u32)), v655);
																												v865 = add_r(v551, mul_r(splat(4u32 as u32), v655));
																												{ let i = words1(v865); stj_u32(v830, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v800, v801, v802, v803, v804) = (v651, v652, v849, v654, v863);
																												break 'b152;
																											}
																										} else {
																											(v800, v801, v802, v803, v804) = (v651, v652, v849, v654, v655);
																											break 'b152;
																										}
																									}
																								}
																							}
																							(v870, v871, v872) = (v730, 0u32, splat(v674 as u32));
																							'l157: loop {
																								'b170: {
																									v873 = any(&v870);
																									if v873 {
																										v878 = splat(if ((v871 < v673)) { u32::MAX } else { 0 });
																										v879 = and_r(v870, v878);
																										v880 = any(&v879);
																										if v880 {
																											v883 = add_r(v872, splat(8u32 as u32));
																											v886 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v879, v883), 1);
																											v891 = bsl_r(v879, add_r(v872, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v886)))), v872);
																											v892 = bic_r(v879, v143);
																											v893 = any(&v892);
																											if v893 {
																												v896 = v871.wrapping_add(1u32);
																												(v870, v871, v872) = (v892, v896, v891);
																												continue 'l157;
																											} else {
																												v875 = v891;
																												break 'b170;
																											}
																										} else {
																											v875 = v872;
																											break 'b170;
																										}
																									} else {
																										v875 = v872;
																										break 'b170;
																									}
																								}
																								if v632 {
																									v899 = add_r(v875, splat(12u32 as u32));
																									v901 = add64(splat64(v156 as u64), cat_w(v899, R([vdupq_n_u32(0); 1])));
																									v902 = ld_u32(base_on(&v730, 0u64.wrapping_add((v156 as u64))), ix_on(v730, v899), 1);
																									{ let i = words1(v899); stj_u32(v730, orr_r(v902, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v707, v708, v709, v710, v711, v712, v713, v714) = (v741, v750, v753, v800, v801, v802, v803, v804);
																									break 'b136;
																								} else {
																									(v707, v708, v709, v710, v711, v712, v713, v714) = (v741, v750, v753, v800, v801, v802, v803, v804);
																									break 'b136;
																								}
																							}
																						}
																					} else {
																						(v707, v708, v709, v710, v711, v712, v713, v714) = (v648, v649, v650, v651, v652, v653, v654, v655);
																						break 'b136;
																					}
																				}
																				v715 = bic_r(v660, v143);
																				v716 = any(&v715);
																				if v716 {
																					v907 = v647.wrapping_add(1u32);
																					(v646, v647, v648, v649, v650, v651, v652, v653, v654, v655) = (v715, v907, v707, v708, v709, v710, v711, v712, v713, v714);
																					continue 'l110;
																				} else {
																					(v635, v636, v637, v638, v639, v640, v641, v642) = (v707, v708, v709, v710, v711, v712, v713, v714);
																					break 'b111;
																				}
																			} else {
																				(v635, v636, v637, v638, v639, v640, v641, v642) = (v648, v649, v650, v651, v652, v653, v654, v655);
																				break 'b111;
																			}
																		} else {
																			(v635, v636, v637, v638, v639, v640, v641, v642) = (v648, v649, v650, v651, v652, v653, v654, v655);
																			break 'b111;
																		}
																	}
																} else {
																	(v635, v636, v637, v638, v639, v640, v641, v642) = (v560, v561, v562, v563, v564, v565, v566, v567);
																	break 'b111;
																}
															}
															v643 = bic_r(v580, v143);
															v644 = any(&v643);
															if v644 {
																v910 = v555.wrapping_add(1u32);
																(v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567) = (v643, v910, v624, v625, v626, v627, v635, v636, v637, v638, v639, v640, v641, v642);
																continue 'l76;
															} else {
																(v570, v571, v572, v573, v574, v575, v576) = (v624, v636, v635, v637, v625, v626, v627);
																break 'b87;
															}
														} else {
															(v570, v571, v572, v573, v574, v575, v576) = (v556, v561, v560, v562, v557, v558, v559);
															break 'b87;
														}
													} else {
														(v570, v571, v572, v573, v574, v575, v576) = (v556, v561, v560, v562, v557, v558, v559);
														break 'b87;
													}
												}
												if v145 {
													'b105: {
														v913 = v156.wrapping_add(476u64);
														v914 = i6c1821f58bd264af(cx, fp.wrapping_add(44544), v144, v156, v157);
														(((v913 as u64)) as *mut u32).write_unaligned(v914);
														(((v156.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v570)[last(&v144)] as u32));
														(((v156.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v571)[last(&v144)] as u32));
														(((v156.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v382)[last(&v144)] as u32));
														(((v160 as u64)) as *mut u32).write_unaligned(v161);
														(((v156.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v383)[last(&v144)] as u32));
														(((v156.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v547)[last(&v144)] as u32));
														(((v156.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v384)[last(&v144)] as u32));
														(((v156.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v549)[last(&v144)] as u32));
														(((v156.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v386)[last(&v144)] as u32));
														(((v156.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v551)[last(&v144)] as u32));
														(((v156.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v572)[last(&v144)] as u32));
														(((v156.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v385)[last(&v144)] as u32));
														(((v156.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v573)[last(&v144)] as u32));
														v942 = cne_r(v574, splat(0u32 as u32));
														v943 = and_r(v144, v942);
														v944 = any(&v943);
														if v944 {
															(((v156.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v574)[last(&v943)] as u32));
															(((v156.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v575)[last(&v943)] as i32));
															(((v156.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v576)[last(&v943)] as u32));
															break 'b105;
														} else {
															break 'b105;
														}
													}
													v955 = v113.wrapping_add(412u64);
													v957 = (((v156.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
													(((v955 as u64)) as *mut u32).write_unaligned(v957.wrapping_sub(320u32));
													v961 = cne_r(v570, splat(0u32 as u32));
													v962 = and_r(v144, v961);
													v963 = any(&v962);
													if v963 {
														(((v114 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v574))[last(&v962)] as u32));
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
}

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4340669c4a25ad1d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v46: u32;
	let mut v20: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v44: u32;
	'b3: {
		v1 = k;
		v15 = i35286750c3990ac5(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
		if ((v15 == 4294967295u32)) {
			v46 = 4294967295u32;
			break 'b3;
		} else {
			v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = if32143b614476747(cx, fp.wrapping_add(2048), v1, a0, v27, a4);
			v32 = (((a0.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((!((((v32 & 16777216u32)) != 0u32)))) {
				v46 = 4294967295u32;
				break 'b3;
			} else {
				v44 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v15).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v46 = v44;
				break 'b3;
			}
		}
	}
	return v46;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i434fd33f805898c3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4352c662d3ba7db7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let mut v1: R<1>;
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
		v20 = if32143b614476747(cx, fp.wrapping_add(1536), v1, a0, v19, a3);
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

/// `wave_source_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i435811c8545b120c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i61f0a2446ed8df6e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `atoms_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4365d63a99ed169a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v20: i32;
	let mut v23: i32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v55: u64;
	let mut v65: u32;
	'b4: {
		v3 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = v15.wrapping_add(80u32);
		v20 = (((v17 & ((!7u32)))) as i32);
		v23 = (((v16.wrapping_add(((v17 as u64))) as u64)) as *const i32).read_unaligned();
		v26 = (v20.wrapping_add(v23.wrapping_mul((8i64 as i32))) as u32);
		v30 = (((v16.wrapping_add(((v15.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a2 as u32)) & v30);
		v37 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v40 = v32;
			'l3: loop {
				v42 = (v40.wrapping_add(1u32) & v30);
				v43 = any(&v3);
				if v43 {
					v65 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v42)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 != 0u32)) {
						v40 = v42;
						continue 'l3;
					} else {
						v45 = v42;
						break 'b4;
					}
				} else {
					v45 = v42;
					break 'b4;
				}
			}
		} else {
			v45 = v32;
			break 'b4;
		}
	}
	v47 = v26.wrapping_add(8u32.wrapping_mul(v45));
	v50 = v16.wrapping_add(((v47.wrapping_add(4u32) as u64)));
	(((v50 as u64)) as *mut u32).write_unaligned(((a2.wrapping_shr(32u64 as u32) as u32)));
	v55 = v16.wrapping_add(((v47 as u64)));
	(((v55 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(1u32));
	return ;
}

/// `own_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43713dc4239d2a98(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v53: bool;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: i64;
	let mut v86: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v77: R<1>;
	let mut v119: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v121: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v189: bool;
	let mut v146: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v191: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v207: R<1>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v220: R<1>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v217: u32;
	let mut v224: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v231: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v239: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v181: R<1>;
	let mut v253: u32;
	'b5: {
		v8 = k;
		v20 = add64(a1, splat64(48u64 as u64));
		v21 = lda_u32(v20, v8);
		v22 = add64(a1, splat64(44u64 as u64));
		v23 = lda_u32(v22, v8);
		v25 = ceq_r(v21, v23);
		v26 = and_r(v8, v25);
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v30 = lda_u64(a1, v27);
				v32 = lda_u32_o(add64(v30, splat64(36u64 as u64)), v27);
				v34 = ceq_r(v32, splat(0u32 as u32));
				v35 = and_r(v27, v34);
				v36 = any(&v35);
				if v36 {
					v41 = lda_u32(v22, v35);
					(v49, v50, v51, v52) = (v35, v41, splat(4294967295u32 as u32), v26);
					'l6: loop {
						'b14: {
							v53 = any(&v49);
							if v53 {
								v61 = lda_u32(v20, v49);
								v63 = clt_r(v50, v61);
								v64 = and_r(v49, v63);
								v65 = any(&v64);
								if v65 {
									v68 = i4886ef535234e0ed(cx, fp.wrapping_add(12288), v64, a0, a1, v50, a2);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v77 = add_r(v50, splat(1u32 as u32));
										(v49, v50, v51, v52) = (v73, v77, v71, v72);
										continue 'l6;
									} else {
										(v55, v56) = (v72, v71);
										break 'b14;
									}
								} else {
									(v55, v56) = (v52, v51);
									break 'b14;
								}
							} else {
								(v55, v56) = (v52, v51);
								break 'b14;
							}
						}
						v57 = bic_r(v35, v55);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v56);
						v59 = orr_r(v55, v57);
						(v44, v45) = (v59, v58);
						break 'b7;
					}
				} else {
					(v44, v45) = (v26, splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			v46 = bic_r(v27, v44);
			v47 = any(&v46);
			if v47 {
				'b20: {
					v80 = lda_u64(a1, v46);
					v81 = lda_u64(a1, v46);
					v84 = (((112u32 & ((!7u32)))) as i64);
					v86 = lda_u32_o(add64(v81, splat64(112u64 as u64)), v46);
					v92 = add64(v80, cat_w((lo::<1, 2>(add64(splat64(v84 as u64), mul64(sx64(v86), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
					v94 = lda_u32(add64(v92, splat64(0u64 as u64)), v46);
					v96 = lda_u32(add64(v92, splat64(4u64 as u64)), v46);
					v98 = cne_r(v96, splat(0u32 as u32));
					v99 = and_r(v46, v98);
					v100 = any(&v99);
					if v100 {
						v104 = lda_u16(add64(v92, splat64(8u64 as u64)), v99);
						v105 = v104;
						v106 = iaf87570f2fbc4183(cx, fp.wrapping_add(12288), v99, a0, a2, v105);
						v107 = lda_u32(v22, v99);
						v108 = lda_u32(v20, v99);
						(v116, v117, v118) = (v99, v107, v108);
						'l19: loop {
							'b27: {
								v119 = any(&v116);
								if v119 {
									v124 = clt_r(v117, v118);
									v125 = and_r(v116, v124);
									v126 = any(&v125);
									if v126 {
										v130 = R(core::array::from_fn(|r| vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1))));
										v131 = i1e82e4c9d62ac2e7(cx, fp.wrapping_add(12288), v125, a1, v130, v105);
										v133 = lt64s(v131, v106);
										v134 = and_r(v125, v133);
										v135 = bic_r(v125, v133);
										v137 = bsl_r(v134, add_r(v130, splat(1u32 as u32)), v117);
										v138 = bsl_r(v135, v130, v118);
										v139 = bic_r(v125, v44);
										(v116, v117, v118) = (v139, v137, v138);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v121 = bic_r(v99, v44);
							(v142, v143, v144, v145) = (v121, v117, v45, v44);
							'l29: loop {
								'b39: {
									v146 = any(&v142);
									if v146 {
										'b43: {
											v154 = lda_u32(v20, v142);
											v155 = clt_r(v143, v154);
											v156 = v155;
											v157 = and_r(v142, v156);
											v158 = any(&v157);
											if v158 {
												v161 = i1e82e4c9d62ac2e7(cx, fp.wrapping_add(12288), v157, a1, v143, v105);
												v163 = bsl_r(v157, eq64(v161, v106), v155);
												v166 = v163;
												break 'b43;
											} else {
												v166 = v155;
												break 'b43;
											}
										}
										v167 = v166;
										v168 = and_r(v142, v167);
										v169 = any(&v168);
										if v169 {
											v171 = i4886ef535234e0ed(cx, fp.wrapping_add(12288), v168, a0, a1, v143, a2);
											v172 = v171;
											v173 = and_r(v168, v172);
											v174 = bsl_r(v173, v143, v144);
											v175 = orr_r(v145, v173);
											v176 = bic_r(v168, v175);
											v177 = any(&v176);
											if v177 {
												v181 = bsl_r(v176, add_r(v143, splat(1u32 as u32)), v143);
												(v142, v143, v144, v145) = (v176, v181, v174, v175);
												continue 'l29;
											} else {
												(v148, v149) = (v175, v174);
												break 'b39;
											}
										} else {
											(v148, v149) = (v145, v144);
											break 'b39;
										}
									} else {
										(v148, v149) = (v145, v144);
										break 'b39;
									}
								}
								v150 = bic_r(v121, v148);
								v151 = bsl_r(v150, splat(4294967295u32 as u32), v149);
								v152 = orr_r(v148, v150);
								(v111, v112) = (v152, v151);
								break 'b20;
							}
						}
					} else {
						(v111, v112) = (v44, v45);
						break 'b20;
					}
				}
				v113 = bic_r(v46, v111);
				v114 = any(&v113);
				if v114 {
					(v186, v187, v188) = (v113, 0u32, splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v189 = any(&v186);
							if v189 {
								v197 = clt_r(splat(v187 as u32), v94);
								v198 = and_r(v186, v197);
								v199 = any(&v198);
								if v199 {
									v202 = lda_u64(a1, v198);
									v203 = add64(v92, splat64(8u64 as u64));
									v207 = lda_u16(add64(v203, splat64(((2u32.wrapping_mul(v187) as u64)) as u64)), v198);
									v209 = iaf87570f2fbc4183(cx, fp.wrapping_add(12288), v198, a0, a2, v207);
									v211 = i012a78a01bd17e2d(cx, fp.wrapping_add(12288), v198, v202, 0u32, v188, v209);
									v212 = bsl_w(v198, v211, v188);
									v213 = bic_r(v198, v111);
									v214 = any(&v213);
									if v214 {
										v217 = v187.wrapping_add(1u32);
										(v186, v187, v188) = (v213, v217, v212);
										continue 'l28;
									} else {
										v191 = v212;
										break 'b36;
									}
								} else {
									v191 = v188;
									break 'b36;
								}
							} else {
								v191 = v188;
								break 'b36;
							}
						}
						v192 = lda_u64(a1, v113);
						v193 = i213ab523144c5cb2(cx, fp.wrapping_add(12288), v113, v192, 0u32, 0u32, v191);
						v194 = v193;
						(v220, v221, v222, v223) = (v113, 0u32, v112, v111);
						'l42: loop {
							'b50: {
								v224 = any(&v220);
								if v224 {
									v231 = v194;
									v234 = clt_r(splat(v221 as u32), (lo::<1, 2>(v231)));
									v235 = and_r(v220, v234);
									v236 = any(&v235);
									if v236 {
										v239 = lda_u64(a1, v235);
										v243 = i3989f82e6d21a7bd(cx, fp.wrapping_add(12288), v235, v239, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v231, (32u64 as u32) % 64))), splat(v221 as u32)));
										v244 = i4886ef535234e0ed(cx, fp.wrapping_add(12288), v235, a0, a1, v243, a2);
										v245 = v244;
										v246 = and_r(v235, v245);
										v247 = bsl_r(v246, v243, v222);
										v248 = orr_r(v223, v246);
										v249 = bic_r(v235, v248);
										v250 = any(&v249);
										if v250 {
											v253 = v221.wrapping_add(1u32);
											(v220, v221, v222, v223) = (v249, v253, v247, v248);
											continue 'l42;
										} else {
											(v226, v227) = (v248, v247);
											break 'b50;
										}
									} else {
										(v226, v227) = (v223, v222);
										break 'b50;
									}
								} else {
									(v226, v227) = (v223, v222);
									break 'b50;
								}
							}
							v228 = bic_r(v113, v226);
							v229 = bsl_r(v228, splat(4294967295u32 as u32), v227);
							v39 = v229;
							break 'b5;
						}
					}
				} else {
					v39 = v112;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v39 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v39;
}

/// `wv_level`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i437a17a93109d23c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v30: i64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v72: R<2>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v307: u32;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v168: u32;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v244: R<1>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v260: R<2>;
	let mut v266: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v280: bool;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: u32;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v18 = 0u32;
	v30 = 0i64;
	v31 = (((a3 as u64)) as *const u64).read_unaligned();
	v33 = (((a3.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v34 = a4.wrapping_add(324u64);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	v39 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v35 as u32), a5), splat(0u32 as u32))));
	v42 = ldg_u32_o((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v39), 1);
	v44 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v42));
	v49 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v46), 1);
	v50 = add_r(v49, splat(24u32 as u32));
	v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v50), 1);
	v54 = (fp as u64).wrapping_add(8960);
	v55 = (fp as u64).wrapping_add(37888);
	ie9a31444c9ff2e93(cx, fp.wrapping_add(56320), v5, a0, a1, a2, a4, a3, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
	v57 = (fp as u64).wrapping_add(75264);
	v59 = (fp as u64).wrapping_add(47104);
	v61 = (fp as u64).wrapping_add(17920);
	core::ptr::copy((v57 as u64) as *const u8, (v54 as u64) as *mut u8, 280);
	(v65, v66, v67, v68, v69) = (v5, 0u32, v13, splat64(v30 as u64), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v70 = any(&v65);
			if v70 {
				v76 = clt_r(splat(v66 as u32), v53);
				v77 = and_r(v65, v76);
				v78 = any(&v77);
				if v78 {
					'b11: {
						v81 = iea754ffa438d9f03(cx, fp.wrapping_add(29696), v77, a1, v42, v66);
						v83 = add64(splat64(a1 as u64), cat_w(v81, R([vdupq_n_u32(0); 1])));
						v84 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v77, v81), 1);
						v85 = ceq_r(v84, splat(6u32 as u32));
						v88 = orr_r(v85, ceq_r(v84, splat(8u32 as u32)));
						v89 = and_r(v77, v88);
						v90 = orr_r(v67, v89);
						v91 = bic_r(v77, v90);
						v92 = any(&v91);
						if v92 {
							'b12: {
								v95 = add_r(v81, splat(24u32 as u32));
								v97 = add64(splat64(a1 as u64), cat_w(v95, R([vdupq_n_u32(0); 1])));
								v98 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v91, v95), 1);
								v99 = ceq_r(v98, splat(4294967295u32 as u32));
								v100 = v99;
								v101 = bic_r(v91, v100);
								v102 = any(&v101);
								if v102 {
									v108 = add_r(v81, splat(12u32 as u32));
									v111 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v101, v108), 1);
									v114 = bsl_r(v101, cne_r(and_r(v111, splat(255u32 as u32)), splat(255u32 as u32)), v99);
									v117 = v114;
									break 'b12;
								} else {
									v117 = v99;
									break 'b12;
								}
							}
							'b17: {
								v118 = v117;
								v119 = bic_r(v91, v118);
								v120 = any(&v119);
								if v120 {
									v122 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v119, v81), 1);
									v124 = bsl_r(v119, ceq_r(v122, splat(7u32 as u32)), v117);
									v127 = v124;
									break 'b17;
								} else {
									v127 = v117;
									break 'b17;
								}
							}
							v128 = v127;
							v129 = and_r(v91, v128);
							v130 = bic_r(v91, v129);
							v131 = any(&v130);
							if v131 {
								'b22: {
									v133 = add_r(v81, splat(4u32 as u32));
									v136 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v130, v133), 1);
									v137 = i66bf22d8191d49a1(cx, fp.wrapping_add(29696), v130, a2, v136);
									v138 = ceq_r(v137, splat(4294967295u32 as u32));
									v139 = v138;
									v140 = bic_r(v130, v139);
									v141 = any(&v140);
									if v141 {
										v147 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v137), splat(4u32 as u32))));
										v150 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v140, v147), 1);
										v152 = bsl_r(v140, ceq_r(v150, splat(4294967295u32 as u32)), v138);
										v155 = v152;
										break 'b22;
									} else {
										v155 = v138;
										break 'b22;
									}
								}
								'b25: {
									v156 = v155;
									v157 = bic_r(v130, v156);
									v158 = any(&v157);
									if v158 {
										v163 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v137), splat(4u32 as u32))));
										v166 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v157, v163), 1);
										v168 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v171 = add_r(add_r(splat(v168 as u32), mul_r(splat(128u32 as u32), v166)), splat(8u32 as u32));
										v174 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v157, v171), 1);
										v177 = bsl_r(v157, ceq_r(cne_r(v174, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v155);
										v180 = v177;
										break 'b25;
									} else {
										v180 = v155;
										break 'b25;
									}
								}
								v181 = v180;
								v182 = and_r(v130, v181);
								v183 = orr_r(v129, v182);
								v184 = bic_r(v130, v90);
								v185 = bic_r(v184, v183);
								v186 = any(&v185);
								if v186 {
									'b30: {
										v188 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v185, v95), 1);
										v189 = add_r(splat(4u32 as u32), v188);
										v190 = (((v34 as u64)) as *const u32).read_unaligned();
										v194 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v190 as u32), a5), v189)));
										v197 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v185, v194), 1);
										v198 = add_r(v81, splat(12u32 as u32));
										v200 = add64(splat64(a1 as u64), cat_w(v198, R([vdupq_n_u32(0); 1])));
										v201 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v185, v198), 1);
										v205 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v201.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
										v206 = and_r(v185, v205);
										v207 = bic_r(v185, v205);
										v208 = any(&v206);
										if v208 {
											v211 = i88608ad1ad721209(cx, fp.wrapping_add(29696), v206, a2, a3, v137);
											v214 = v211;
											break 'b30;
										} else {
											v214 = splat(v18 as u32);
											break 'b30;
										}
									}
									'b33: {
										v215 = bsl_r(v207, splat(4294967295u32 as u32), v214);
										v216 = ceq_r(v215, splat(4294967295u32 as u32));
										v219 = and_r(v216, cne_r(and_r(v197, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v220 = v219;
										v221 = and_r(v185, v220);
										v222 = any(&v221);
										if v222 {
											v224 = iebdfdf19729ce018(cx, fp.wrapping_add(29696), v221, a2, a3, v137);
											v226 = bsl_r(v221, cne_r(v224, splat(4294967295u32 as u32)), v219);
											v229 = v226;
											break 'b33;
										} else {
											v229 = v219;
											break 'b33;
										}
									}
									'b36: {
										v230 = v229;
										v231 = and_r(v185, v230);
										v232 = bic_r(v185, v230);
										v233 = any(&v231);
										if v233 {
											v235 = iebdfdf19729ce018(cx, fp.wrapping_add(29696), v231, a2, a3, v137);
											v236 = iebdfdf19729ce018(cx, fp.wrapping_add(29696), v231, a2, a3, v137);
											v237 = add_r(splat(v33 as u32), v236);
											v241 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v237.0[r], v231.0[r])));
											v242 = i26aa269383ae28bc(cx, fp.wrapping_add(37888), v231, a0, v241);
											v244 = lda_u32(add64(v242, splat64(344u64 as u64)), v231);
											v246 = i7e20407fd938fa3a(cx, fp.wrapping_add(29696), v231, a0, a3, v235, v197, sub_r(v244, splat(1u32 as u32)));
											v247 = bsl_w(v231, v246, v68);
											v250 = v247;
											break 'b36;
										} else {
											v250 = v68;
											break 'b36;
										}
									}
									'b41: {
										v251 = any(&v232);
										if v251 {
											'b42: {
												v254 = cne_r(v215, splat(4294967295u32 as u32));
												v255 = and_r(v232, v254);
												v256 = bic_r(v232, v254);
												v257 = any(&v255);
												if v257 {
													v266 = add_r(splat(v33 as u32), v215);
													v270 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v266.0[r], v255.0[r])));
													v271 = i26aa269383ae28bc(cx, fp.wrapping_add(37888), v255, a0, v270);
													v273 = lda_u32(add64(v271, splat64(344u64 as u64)), v255);
													v275 = ic3769cb257134eb6(cx, fp.wrapping_add(29696), v255, v271, v197, sub_r(v273, splat(1u32 as u32)));
													v276 = bsl_w(v255, v275, v250);
													v279 = v276;
													break 'b42;
												} else {
													v279 = v250;
													break 'b42;
												}
											}
											v280 = any(&v256);
											if v280 {
												v282 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v256, v198), 1);
												v284 = and_r(R(core::array::from_fn(|r| vshlq_u32(v282.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
												v285 = (((v34 as u64)) as *const u32).read_unaligned();
												v289 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v285 as u32), a5), splat(2u32 as u32))));
												v292 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v256, v289), 1);
												v294 = i6566641b5ba1ac58(cx, fp.wrapping_add(29696), v256, v54, a5, v137, v284, v292);
												v298 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v137), splat(1u32 as u32))));
												v301 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v256, v298), 1);
												v303 = i71f9f898b0451e24(cx, fp.wrapping_add(29696), v256, a0, v294, v197, sub_r(v301, splat(1u32 as u32)));
												v304 = bsl_w(v256, v303, v279);
												v260 = v304;
												break 'b41;
											} else {
												v260 = v279;
												break 'b41;
											}
										} else {
											v260 = v250;
											break 'b41;
										}
									}
									v262 = lt64s(v69, v260);
									v263 = and_r(v185, v262);
									v264 = bsl_w(v263, v260, v69);
									(v105, v106) = (v260, v264);
									break 'b11;
								} else {
									(v105, v106) = (v68, v69);
									break 'b11;
								}
							} else {
								(v105, v106) = (v68, v69);
								break 'b11;
							}
						} else {
							(v105, v106) = (v68, v69);
							break 'b11;
						}
					}
					if v92 {
						v307 = v66.wrapping_add(1u32);
						(v65, v66, v67, v68, v69) = (v91, v307, v90, v105, v106);
						continue 'l1;
					} else {
						v72 = v106;
						break 'b6;
					}
				} else {
					v72 = v69;
					break 'b6;
				}
			} else {
				v72 = v69;
				break 'b6;
			}
		}
		return add64(v72, splat64((1i64 as i64) as u64));
	}
}

/// `k0_pass_docs_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43803dae5f7703c7(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v21: R<1>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v132: R<1>;
	let mut v129: u32;
	let mut v130: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v145: R<1>;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: u64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u64;
	let mut v167: bool;
	let mut v146: R<1>;
	let mut v171: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v180: R<2>;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v189: u32;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: u64;
	let mut v201: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u64;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v216: u64;
	let mut v218: u32;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: u64;
	let mut v233: u32;
	let mut v239: R<2>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v246: u64;
	let mut v248: u32;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v261: u64;
	let mut v263: u32;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v276: u64;
	let mut v278: u32;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: u64;
	let mut v293: u32;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v306: u64;
	let mut v308: u32;
	let mut v314: R<2>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v321: u64;
	let mut v323: u32;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v336: u64;
	let mut v338: u32;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v351: u64;
	let mut v353: u32;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v381: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v382: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	v21 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(8704);
	v81 = (fp as u64).wrapping_add(14336);
	i2a65e354c8445799(cx, fp.wrapping_add(34816), v21);
	v83 = (fp as u64).wrapping_add(51712);
	core::ptr::copy((v83 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = i1589d6829c219f01(cx, fp.wrapping_add(34816), v21, a29);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i31c96e1c255d59d3(cx, fp.wrapping_add(34816), v21, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v106 = a29.wrapping_sub(v90);
			v107 = ceq_r(a30, splat(0u32 as u32));
			v108 = v107;
			v109 = and_r(v21, v108);
			v110 = any(&v109);
			if v110 {
				'b8: {
					v112 = a27.wrapping_add(0u64);
					v117 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v118 = (v106 >= v117);
					if v118 {
						v132 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v129 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v130 = (v129 != 0u32);
							if v130 {
								v145 = splat(if v130 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v141 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v143 = bsl_r(v109, splat(if ((v141 != 0u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
								v145 = v143;
								break 'b13;
							}
						}
						v146 = bsl_r(v109, v145, splat(if v118 { u32::MAX } else { 0 }));
						v132 = v146;
						break 'b8;
					}
				}
				v133 = v132;
				v134 = bic_r(v109, v133);
				v136 = (words1(bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)))[first(&v109) & 7] as u32);
				(((v112 as u64)) as *mut u32).write_unaligned(v136);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v123 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v124 = (v123 != 0u32);
		if v124 {
			return ;
		} else {
			v150 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v151 = i3da52405010071fc(cx, fp.wrapping_add(34816), v21, v80, v150);
			v152 = (fp as u64).wrapping_add(34816);
			core::ptr::copy((v80 as u64) as *const u8, (v152 as u64) as *mut u8, 176);
			v154 = (((v97 as u64)) as *const u64).read_unaligned();
			v156 = i3da52405010071fc(cx, fp.wrapping_add(41472), v21, v152, ((v154 as u32)));
			v158 = (((v94.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v159 = i3da52405010071fc(cx, fp.wrapping_add(34816), v21, v80, v158);
			v161 = (((v156.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v167 = idcafb06b740162c5(cx, fp.wrapping_add(34816), v21, v105, 2u32, ((436u32.wrapping_add(4u32.wrapping_mul((((v161 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v167)) {
				return ;
			} else {
				'b18: {
					v171 = (v106 == 0u32);
					if v171 {
						v175 = v107;
						break 'b18;
					} else {
						v175 = splat(if v171 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b21: {
					v176 = v175;
					v177 = and_r(v21, v176);
					v178 = any(&v177);
					if v178 {
						v180 = fla((fp as u64).wrapping_add(22016), 16);
						v182 = (((v94.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v183 = i3da52405010071fc(cx, fp.wrapping_add(34816), v177, v80, v182);
						v184 = fla((fp as u64).wrapping_add(35072), 16);
						zrob((fp as u64).wrapping_add(35072), &v177, 16);
						stj_u64(v177, splat64(v183 as u64), |j| (((fp as u64).wrapping_add(35072)).wrapping_add(j as u64 * 16)) as *mut u8);
						v187 = fla((fp as u64).wrapping_add(35080), 16);
						v189 = (((v183.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						stj_u32(v177, splat(v189 as u32), |j| (((fp as u64).wrapping_add(35080)).wrapping_add(j as u64 * 16)) as *mut u8);
						v191 = fla((fp as u64).wrapping_add(35840), 16);
						cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(35072), &v177, 16);
						v193 = fla((fp as u64).wrapping_add(22528), 16);
						cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(35072), &v177, 16);
						cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(35072), &v177, 16);
						v196 = v151.wrapping_add(388u64);
						v197 = fla((fp as u64).wrapping_add(34816), 16);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(35072), &v177, 16);
						v199 = fla((fp as u64).wrapping_add(35840), 24);
						v200 = v159.wrapping_add(332u64);
						v201 = (((v200 as u64)) as *const u32).read_unaligned();
						v203 = v201.wrapping_sub(31u32).wrapping_add(27u32);
						v204 = (fp as u64).wrapping_add(36608);
						if8f9b17efa3d335f(cx, fp.wrapping_add(38400), v177, v159, v203);
						v206 = (fp as u64).wrapping_add(40960);
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v209 = i349cbcb92886e3b6(cx, fp.wrapping_add(38400), v177, v199);
						v210 = ie615ab0bc3c8988c(cx, fp.wrapping_add(38400), v177, v197, v199, v209);
						v212 = ceq_r(v210, splat(4294967295u32 as u32));
						v213 = bic_r(v177, v212);
						(((v196 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v213, v210, splat(0u32 as u32)))[last(&v177)] as u32));
						v216 = v151.wrapping_add(392u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v218 = (((v200 as u64)) as *const u32).read_unaligned();
						if8f9b17efa3d335f(cx, fp.wrapping_add(38400), v177, v159, v218.wrapping_sub(31u32).wrapping_add(28u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v224 = i349cbcb92886e3b6(cx, fp.wrapping_add(38400), v177, v199);
						v225 = ie615ab0bc3c8988c(cx, fp.wrapping_add(38400), v177, v197, v199, v224);
						v227 = ceq_r(v225, splat(4294967295u32 as u32));
						v228 = bic_r(v177, v227);
						(((v216 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v228, v225, splat(0u32 as u32)))[last(&v177)] as u32));
						v231 = v151.wrapping_add(396u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v233 = (((v200 as u64)) as *const u32).read_unaligned();
						if8f9b17efa3d335f(cx, fp.wrapping_add(38400), v177, v159, v233.wrapping_sub(31u32).wrapping_add(29u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v239 = i349cbcb92886e3b6(cx, fp.wrapping_add(38400), v177, v199);
						v240 = ie615ab0bc3c8988c(cx, fp.wrapping_add(38400), v177, v197, v199, v239);
						v242 = ceq_r(v240, splat(4294967295u32 as u32));
						v243 = bic_r(v177, v242);
						(((v231 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v243, v240, splat(0u32 as u32)))[last(&v177)] as u32));
						v246 = v151.wrapping_add(400u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v248 = (((v200 as u64)) as *const u32).read_unaligned();
						if8f9b17efa3d335f(cx, fp.wrapping_add(38400), v177, v159, v248.wrapping_sub(31u32).wrapping_add(21u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v254 = i349cbcb92886e3b6(cx, fp.wrapping_add(38400), v177, v199);
						v255 = ie615ab0bc3c8988c(cx, fp.wrapping_add(38400), v177, v197, v199, v254);
						v257 = ceq_r(v255, splat(4294967295u32 as u32));
						v258 = bic_r(v177, v257);
						(((v246 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v258, v255, splat(0u32 as u32)))[last(&v177)] as u32));
						v261 = v151.wrapping_add(404u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v263 = (((v200 as u64)) as *const u32).read_unaligned();
						if8f9b17efa3d335f(cx, fp.wrapping_add(38400), v177, v159, v263.wrapping_sub(31u32).wrapping_add(22u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v269 = i349cbcb92886e3b6(cx, fp.wrapping_add(38400), v177, v199);
						v270 = ie615ab0bc3c8988c(cx, fp.wrapping_add(38400), v177, v197, v199, v269);
						v272 = ceq_r(v270, splat(4294967295u32 as u32));
						v273 = bic_r(v177, v272);
						(((v261 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v273, v270, splat(0u32 as u32)))[last(&v177)] as u32));
						v276 = v151.wrapping_add(408u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v278 = (((v200 as u64)) as *const u32).read_unaligned();
						if8f9b17efa3d335f(cx, fp.wrapping_add(38400), v177, v159, v278.wrapping_sub(31u32).wrapping_add(23u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v284 = i349cbcb92886e3b6(cx, fp.wrapping_add(38400), v177, v199);
						v285 = ie615ab0bc3c8988c(cx, fp.wrapping_add(38400), v177, v197, v199, v284);
						v287 = ceq_r(v285, splat(4294967295u32 as u32));
						v288 = bic_r(v177, v287);
						(((v276 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v288, v285, splat(0u32 as u32)))[last(&v177)] as u32));
						v291 = v151.wrapping_add(412u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v293 = (((v200 as u64)) as *const u32).read_unaligned();
						if8f9b17efa3d335f(cx, fp.wrapping_add(38400), v177, v159, v293.wrapping_sub(31u32).wrapping_add(30u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v299 = i349cbcb92886e3b6(cx, fp.wrapping_add(38400), v177, v199);
						v300 = ie615ab0bc3c8988c(cx, fp.wrapping_add(38400), v177, v197, v199, v299);
						v302 = ceq_r(v300, splat(4294967295u32 as u32));
						v303 = bic_r(v177, v302);
						(((v291 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v303, v300, splat(0u32 as u32)))[last(&v177)] as u32));
						v306 = v151.wrapping_add(416u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v308 = (((v200 as u64)) as *const u32).read_unaligned();
						if8f9b17efa3d335f(cx, fp.wrapping_add(38400), v177, v159, v308.wrapping_sub(31u32).wrapping_add(7u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v314 = i349cbcb92886e3b6(cx, fp.wrapping_add(38400), v177, v199);
						v315 = ie615ab0bc3c8988c(cx, fp.wrapping_add(38400), v177, v197, v199, v314);
						v317 = ceq_r(v315, splat(4294967295u32 as u32));
						v318 = bic_r(v177, v317);
						(((v306 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v318, v315, splat(0u32 as u32)))[last(&v177)] as u32));
						v321 = v151.wrapping_add(420u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v323 = (((v200 as u64)) as *const u32).read_unaligned();
						if8f9b17efa3d335f(cx, fp.wrapping_add(38400), v177, v159, v323.wrapping_sub(31u32).wrapping_add(24u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v329 = i349cbcb92886e3b6(cx, fp.wrapping_add(38400), v177, v199);
						v330 = ie615ab0bc3c8988c(cx, fp.wrapping_add(38400), v177, v197, v199, v329);
						v332 = ceq_r(v330, splat(4294967295u32 as u32));
						v333 = bic_r(v177, v332);
						(((v321 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v333, v330, splat(0u32 as u32)))[last(&v177)] as u32));
						v336 = v151.wrapping_add(424u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v338 = (((v200 as u64)) as *const u32).read_unaligned();
						if8f9b17efa3d335f(cx, fp.wrapping_add(38400), v177, v159, v338.wrapping_sub(31u32).wrapping_add(25u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v344 = i349cbcb92886e3b6(cx, fp.wrapping_add(38400), v177, v199);
						v345 = ie615ab0bc3c8988c(cx, fp.wrapping_add(38400), v177, v197, v199, v344);
						v347 = ceq_r(v345, splat(4294967295u32 as u32));
						v348 = bic_r(v177, v347);
						(((v336 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v348, v345, splat(0u32 as u32)))[last(&v177)] as u32));
						v351 = v151.wrapping_add(428u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v353 = (((v200 as u64)) as *const u32).read_unaligned();
						if8f9b17efa3d335f(cx, fp.wrapping_add(38400), v177, v159, v353.wrapping_sub(31u32).wrapping_add(26u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v359 = i349cbcb92886e3b6(cx, fp.wrapping_add(38400), v177, v199);
						v360 = ie615ab0bc3c8988c(cx, fp.wrapping_add(38400), v177, v197, v199, v359);
						v362 = ceq_r(v360, splat(4294967295u32 as u32));
						v363 = bic_r(v177, v362);
						(((v351 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v363, v360, splat(0u32 as u32)))[last(&v177)] as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				v368 = fla((fp as u64).wrapping_add(22016), 176);
				v369 = fla((fp as u64).wrapping_add(27648), 4);
				i056d4a48fb9ad93d(cx, fp.wrapping_add(34816), v21, v80, v156, v159, v106);
				v371 = fla((fp as u64).wrapping_add(47104), 176);
				cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(47104), &v21, 176);
				v374 = i304c98c17590623b(cx, fp.wrapping_add(34816), v21, v80, v156, v106);
				(v376, v377, v378) = (v21, a30, splat(0u32 as u32));
				'l22: loop {
					'b27: {
						v379 = any(&v376);
						if v379 {
							v385 = clt_r(v377, splat(v374 as u32));
							v386 = and_r(v376, v385);
							v387 = any(&v386);
							if v387 {
								'b32: {
									v390 = cne_r(v377, splat(0u32 as u32));
									v391 = v390;
									v392 = and_r(v386, v391);
									v393 = any(&v392);
									if v393 {
										v396 = add64(v368, splat64(8u64 as u64));
										v397 = ld_u64(((fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v398 = add64(v368, splat64(40u64 as u64));
										v399 = ld_u64(((fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v400 = i4fdf7fdd67cc6dba(cx, fp.wrapping_add(35840), v392, v397, v398, v399, v377);
										v402 = bsl_r(v392, ceq_r(v400, splat(0u32 as u32)), v390);
										v405 = v402;
										break 'b32;
									} else {
										v405 = v390;
										break 'b32;
									}
								}
								'b35: {
									v406 = v405;
									v407 = and_r(v386, v406);
									v408 = any(&v407);
									if v408 {
										v410 = i1dd2f1734f6840b1(cx, fp.wrapping_add(35840), v407, v368, v377);
										v411 = bsl_r(v407, v410, v405);
										v414 = v411;
										break 'b35;
									} else {
										v414 = v405;
										break 'b35;
									}
								}
								v415 = v414;
								v416 = bic_r(v386, v415);
								v419 = bsl_r(v386, add_r(v378, bsl_r(v416, splat(0u32 as u32), splat(1u32 as u32))), v378);
								if v387 {
									v421 = add_r(v377, splat(a31 as u32));
									(v376, v377, v378) = (v386, v421, v419);
									continue 'l22;
								} else {
									v381 = v419;
									break 'b27;
								}
							} else {
								v381 = v378;
								break 'b27;
							}
						} else {
							v381 = v378;
							break 'b27;
						}
					}
					v382 = i2e80277ede116d37(cx, fp.wrapping_add(34816), v21, v381, a30, a31, a27);
					if v110 {
						(((v151.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v106)) as u64))) as u64)) as *mut u32).write_unaligned(v382);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

