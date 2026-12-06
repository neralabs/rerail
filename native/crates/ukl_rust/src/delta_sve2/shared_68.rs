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
pub(super) unsafe fn idd582532a6baac49(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v27: R<2>;
	let mut v58: R<2>;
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
	let mut v128: R<2>;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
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
	let mut v164: R<2>;
	let mut v165: u32;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v236: R<2>;
	let mut v237: u32;
	let mut v175: u32;
	let mut v178: u32;
	let mut v182: u32;
	let mut v186: u32;
	let mut v187: bool;
	let mut v238: bool;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v288: R<2>;
	let mut v289: u32;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v247: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v253: bool;
	let mut v290: bool;
	let mut v203: u32;
	let mut v207: u32;
	let mut v208: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v214: R<2>;
	let mut v258: u32;
	let mut v263: u32;
	let mut v267: u32;
	let mut v268: bool;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v338: R<2>;
	let mut v339: u32;
	let mut v226: bool;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: u32;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v299: u32;
	let mut v303: u32;
	let mut v304: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v310: u32;
	let mut v312: bool;
	let mut v340: bool;
	let mut v231: R<2>;
	let mut v233: u32;
	let mut v277: u32;
	let mut v315: bool;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v373: R<2>;
	let mut v374: u32;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v349: u32;
	let mut v353: u32;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v380: bool;
	let mut v285: u32;
	let mut v326: u64;
	let mut v327: u32;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v395: u32;
	let mut v398: u32;
	let mut v402: u32;
	let mut v406: u32;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v335: u32;
	let mut v370: u32;
	let mut v415: bool;
	let mut v426: R<2>;
	let mut v427: u32;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v555: u32;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v433: bool;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v568: bool;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v543: u32;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: bool;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v446: u32;
	let mut v450: u32;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v464: u32;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v470: u32;
	let mut v585: u32;
	let mut v588: u32;
	let mut v592: u32;
	let mut v596: u32;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: bool;
	let mut v604: R<2>;
	let mut v605: i64;
	let mut v606: i32;
	let mut v607: i64;
	let mut v608: u32;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v913: u64;
	let mut v914: u32;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: bool;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v632: bool;
	let mut v646: R<2>;
	let mut v647: u32;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v955: u64;
	let mut v957: u32;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: bool;
	let mut v540: u32;
	let mut v491: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v656: bool;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v499: bool;
	let mut v502: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: bool;
	let mut v910: u32;
	let mut v516: u32;
	let mut v520: u32;
	let mut v521: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v527: R<2>;
	let mut v507: R<2>;
	let mut v510: R<2>;
	let mut v664: u32;
	let mut v669: u32;
	let mut v673: u32;
	let mut v674: u32;
	let mut v678: u32;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v692: u32;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v698: u32;
	let mut v533: bool;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v538: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: bool;
	let mut v720: u64;
	let mut v721: u32;
	let mut v724: R<2>;
	let mut v725: u32;
	let mut v726: R<2>;
	let mut v907: u32;
	let mut v727: bool;
	let mut v755: bool;
	let mut v729: R<2>;
	let mut v759: R<2>;
	let mut v762: R<2>;
	let mut v730: R<2>;
	let mut v735: R<2>;
	let mut v736: bool;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v741: R<2>;
	let mut v744: u64;
	let mut v745: u32;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: u32;
	let mut v750: R<2>;
	let mut v751: u32;
	let mut v753: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: bool;
	let mut v791: R<2>;
	let mut v793: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v767: bool;
	let mut v870: R<2>;
	let mut v871: u32;
	let mut v872: R<2>;
	let mut v807: R<2>;
	let mut v809: R<2>;
	let mut v814: bool;
	let mut v775: u32;
	let mut v777: R<2>;
	let mut v780: R<2>;
	let mut v873: bool;
	let mut v819: u32;
	let mut v820: u32;
	let mut v821: bool;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: bool;
	let mut v827: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: bool;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v875: R<2>;
	let mut v833: bool;
	let mut v834: R<2>;
	let mut v837: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: bool;
	let mut v787: u32;
	let mut v883: R<2>;
	let mut v886: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v838: R<2>;
	let mut v841: R<2>;
	let mut v843: R<2>;
	let mut v849: R<2>;
	let mut v896: u32;
	let mut v899: R<2>;
	let mut v901: R<4>;
	let mut v902: R<2>;
	let mut v850: bool;
	let mut v855: R<2>;
	let mut v857: R<2>;
	let mut v863: R<2>;
	let mut v865: R<2>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 2]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (fp as u64).wrapping_add(7936);
	v89 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(44544), v27);
	v91 = (fp as u64).wrapping_add(61440);
	core::ptr::copy((v91 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v94 = ia215259217eebe44(cx, fp.wrapping_add(44544), v27, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = i6506bd37c82c5674(cx, fp.wrapping_add(44544), v27, v94);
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
					i42a04ba904ef2a7c(cx, fp.wrapping_add(44544), v144, v88, v105);
					v150 = (fp as u64).wrapping_add(59392);
					core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 216);
					v153 = (((v148.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v155 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v156 = if4d177b29973b08b(cx, fp.wrapping_add(44544), v144, v88, v155);
					v157 = iec780672dc8ebec8(cx, fp.wrapping_add(44544), v144, v88, v105);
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
													v226 = ia0b503ca5bd77804(cx, fp.wrapping_add(44544), v210, v156, v203);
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
									v221 = (words2(bsl_r(v219, splat(0u32 as u32), splat(1u32 as u32)))[first(&v170) & 7] as u32);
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
												v268 = iead967f395f65526(cx, fp.wrapping_add(46592), v242, v156, v157, v159, v267, v267);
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
													v315 = i139f53d07ee1c1c1(cx, fp.wrapping_add(44544), v294, v156, v157, v159, v289);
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
															v415 = i452a6225912f6590(cx, fp.wrapping_add(44544), v411, v156, v157, v159, v374);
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
																				v470 = (words2(bsl_r(v460, bsl_r(v467, splat(2u32 as u32), splat(1u32 as u32)), v458))[first(&v437) & 7] as u32);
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
																								v533 = iead967f395f65526(cx, fp.wrapping_add(46592), v523, v156, v157, v159, v516, v520);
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
																	v605 = iaa33cbbb694f45ab(cx, fp.wrapping_add(44544), v599, v88, v153, v555, 0u32);
																	v606 = (v605 as i32);
																	v607 = iaa33cbbb694f45ab(cx, fp.wrapping_add(44544), v599, v88, v153, v555, 1u32);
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
																	v632 = i452a6225912f6590(cx, fp.wrapping_add(44544), v629, v156, v157, v159, v555);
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
																						v698 = (words2(bsl_r(v688, bsl_r(v695, splat(2u32 as u32), splat(1u32 as u32)), v686))[first(&v660) & 7] as u32);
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
																								if any(&v730) { (((v156.wrapping_add(((v669.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v729)[last(&v730)] as u32)); }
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
																								v751 = i970536bf45044709(cx, fp.wrapping_add(44544), v730, v156, v669);
																								v753 = bsl_r(v730, add_r(v650, splat(v751 as u32)), v650);
																								if v736 {
																									v791 = bsl_r(v730, add_r(v651, splat(1u32 as u32)), v651);
																									v793 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v651));
																									{ let i = words2(v793); stj_u32(v730, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v800, v801, v802, v803, v804) = (v791, v652, v653, v654, v655);
																									break 'b152;
																								} else {
																									if ((v698 == 1u32)) {
																										v807 = bsl_r(v730, add_r(v652, splat(1u32 as u32)), v652);
																										v809 = add_r(v547, mul_r(splat(4u32 as u32), v652));
																										{ let i = words2(v809); stj_u32(v730, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																														v833 = iead967f395f65526(cx, fp.wrapping_add(46592), v823, v156, v157, v159, v819, v820);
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
																												{ let i = words2(v843); stj_u32(v829, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																												{ let i = words2(v857); stj_u32(v830, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v800, v801, v802, v803, v804) = (v651, v652, v849, v855, v655);
																												break 'b152;
																											} else {
																												v863 = bsl_r(v830, add_r(v655, splat(1u32 as u32)), v655);
																												v865 = add_r(v551, mul_r(splat(4u32 as u32), v655));
																												{ let i = words2(v865); stj_u32(v830, splat(v664 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																									v901 = add64(splat64(v156 as u64), cat_w(v899, R([vdupq_n_u32(0); 2])));
																									v902 = ld_u32(base_on(&v730, 0u64.wrapping_add((v156 as u64))), ix_on(v730, v899), 1);
																									{ let i = words2(v899); stj_u32(v730, orr_r(v902, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
														v914 = i39fc7e589ebd9b88(cx, fp.wrapping_add(44544), v144, v156, v157);
														(((v913 as u64)) as *mut u32).write_unaligned(v914);
														(((v156.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v570)[last(&v144)] as u32));
														(((v156.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v571)[last(&v144)] as u32));
														(((v156.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v382)[last(&v144)] as u32));
														(((v160 as u64)) as *mut u32).write_unaligned(v161);
														(((v156.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v383)[last(&v144)] as u32));
														(((v156.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v547)[last(&v144)] as u32));
														(((v156.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v384)[last(&v144)] as u32));
														(((v156.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v549)[last(&v144)] as u32));
														(((v156.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v386)[last(&v144)] as u32));
														(((v156.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v551)[last(&v144)] as u32));
														(((v156.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v572)[last(&v144)] as u32));
														(((v156.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v385)[last(&v144)] as u32));
														(((v156.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v573)[last(&v144)] as u32));
														v942 = cne_r(v574, splat(0u32 as u32));
														v943 = and_r(v144, v942);
														v944 = any(&v943);
														if v944 {
															(((v156.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v574)[last(&v943)] as u32));
															(((v156.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v575)[last(&v943)] as i32));
															(((v156.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v576)[last(&v943)] as u32));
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
														(((v114 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v574))[last(&v962)] as u32));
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

/// `k0_start`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idd8bf9cadbe4e4aa(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 436u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), a3), splat(a4 as u32))));
			v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `plan_lines_fold_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idd97a178c2c11e41(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v8: R<2>;
	let mut v43: u32;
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
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v8);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v8, v56);
	v58 = bic_r(v8, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v141 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v46)) {
									v79 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idd9ecbafd2b48b67(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = ia9f5e7a7dbac6f2f(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `part_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idd9fb9cca88e0473(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v31: R<4>;
	'b3: {
		v2 = k;
		v11 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
		v13 = lda_u32_o(add64(v11, splat64(4u64 as u64)), v2);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u64(a1, v16);
			v21 = lda_u32(add64(a1, splat64(36u64 as u64)), v16);
			v26 = lda_u32_o(add64(v19, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v16);
			v27 = ib4a1c2e0b1c93b8c(cx, fp.wrapping_add(10240), v16, a0, v26, v13);
			v28 = bsl_w(v16, v27, splat64((0i64 as i64) as u64));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v31;
}

/// `wv_xknown`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idded296bebfcee05(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v23 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a3)));
		v24 = add_r(a2, splat(v23 as u32));
		v26 = add64(splat64(v18 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
		v27 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v1, v24), 1);
		v29 = ceq_r(v27, splat(1u32 as u32));
		v30 = and_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = ia4acbf4f7a113539(cx, fp.wrapping_add(10752), v30, a0, a1, a3);
			v34 = (v33 != 4294967295u32);
			(v37, v38) = (v30, v34);
			break 'b3;
		} else {
			(v37, v38) = (v6, v12);
			break 'b3;
		}
	}
	'b8: {
		v39 = bic_r(v1, v37);
		v40 = any(&v39);
		if v40 {
			v42 = ceq_r(v27, splat(2u32 as u32));
			v43 = v42;
			v44 = and_r(v39, v43);
			v45 = add_r(v24, splat(4u32 as u32));
			v48 = ldg_u32_o(base_on(&v44, 0u64.wrapping_add((v18 as u64))), ix_on(v44, v45), 1);
			v52 = and_r(v42, ceq_r(and_r(v48, splat(255u32 as u32)), splat(v20 as u32)));
			v53 = and_r(v39, v52);
			v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), splat(if v38 { u32::MAX } else { 0 }));
			v55 = orr_r(v37, v53);
			v56 = bic_r(v39, v55);
			v57 = any(&v56);
			if v57 {
				v62 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v56, v24), 1);
				v63 = ceq_r(v62, splat(2u32 as u32));
				v65 = orr_r(v63, ceq_r(v62, splat(4u32 as u32)));
				v68 = bsl_r(v56, orr_r(v65, ceq_r(v62, splat(5u32 as u32))), v54);
				v60 = v68;
				break 'b8;
			} else {
				v60 = v54;
				break 'b8;
			}
		} else {
			v60 = splat(if v38 { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v60;
}

/// `phase_encplan`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iddfc8cd6b967f085(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v18: R<2>;
	let mut v36: u32;
	let mut v46: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v74: bool;
	let mut v76: u32;
	let mut v86: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v100: bool;
	let mut v118: u32;
	let mut v121: i64;
	let mut v124: i32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v102: u32;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v247: R<2>;
	let mut v158: u32;
	let mut v161: i64;
	let mut v164: i32;
	let mut v168: u32;
	let mut v244: u32;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v110: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v208: R<2>;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v273: u32;
	let mut v274: u64;
	let mut v276: u64;
	let mut v278: u32;
	let mut v280: u32;
	let mut v281: u32;
	let mut v291: u32;
	let mut v292: u64;
	let mut v294: u64;
	let mut v298: u32;
	let mut v299: R<2>;
	let mut v300: u32;
	let mut v301: u32;
	let mut v302: bool;
	let mut v304: bool;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v308: u32;
	let mut v319: u64;
	let mut v320: u64;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v331: u32;
	let mut v332: u64;
	let mut v334: u64;
	let mut v336: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v342: u64;
	let mut v344: u64;
	let mut v346: u64;
	let mut v349: u64;
	let mut v351: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v364: u64;
	let mut v367: i64;
	let mut v369: i64;
	let mut v370: R<4>;
	let mut v371: R<4>;
	let mut v372: u32;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v229: u32;
	let mut v377: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v721: R<2>;
	let mut v722: u32;
	let mut v723: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v312: u32;
	let mut v380: R<4>;
	let mut v384: bool;
	let mut v433: bool;
	let mut v711: u32;
	let mut v725: u32;
	let mut v726: u32;
	let mut v727: u64;
	let mut v729: u64;
	let mut v730: u32;
	let mut v731: u32;
	let mut v734: u32;
	let mut v735: u64;
	let mut v737: u64;
	let mut v739: u64;
	let mut v741: u64;
	let mut v743: u64;
	let mut v745: u64;
	let mut v747: u64;
	let mut v749: u64;
	let mut v751: bool;
	let mut v221: u32;
	let mut v313: bool;
	let mut v387: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v394: u64;
	let mut v397: u64;
	let mut v399: u64;
	let mut v402: u32;
	let mut v403: u32;
	let mut v409: u32;
	let mut v410: u64;
	let mut v412: u64;
	let mut v414: u64;
	let mut v416: u64;
	let mut v418: u64;
	let mut v420: u64;
	let mut v422: u64;
	let mut v424: u32;
	let mut v682: u32;
	let mut v683: u32;
	let mut v684: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v758: R<2>;
	let mut v762: R<2>;
	let mut v760: bool;
	let mut v316: R<2>;
	let mut v443: u64;
	let mut v436: u64;
	let mut v437: u64;
	let mut v438: u64;
	let mut v439: u64;
	let mut v441: u64;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: bool;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v766: u32;
	let mut v768: u32;
	let mut v779: u64;
	let mut v781: bool;
	let mut v444: u64;
	let mut v445: bool;
	let mut v699: u32;
	let mut v700: u32;
	let mut v701: R<2>;
	let mut v703: R<2>;
	let mut v706: R<2>;
	let mut v818: u32;
	let mut v785: R<2>;
	let mut v447: bool;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v788: u32;
	let mut v790: u32;
	let mut v792: u64;
	let mut v793: u32;
	let mut v794: u64;
	let mut v795: u32;
	let mut v809: u64;
	let mut v811: bool;
	let mut v815: R<2>;
	let mut v453: R<2>;
	let mut v454: u32;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v459: R<2>;
	let mut v457: bool;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v566: u32;
	let mut v567: u32;
	let mut v577: u32;
	let mut v578: bool;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v591: u64;
	let mut v594: R<4>;
	let mut v595: R<2>;
	let mut v597: u32;
	let mut v598: u32;
	let mut v605: u32;
	let mut v613: u64;
	let mut v616: u64;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v475: R<2>;
	let mut v478: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: u32;
	let mut v626: u32;
	let mut v633: u32;
	let mut v641: u64;
	let mut v643: R<4>;
	let mut v646: R<4>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v649: bool;
	let mut v650: u64;
	let mut v651: u64;
	let mut v488: u64;
	let mut v490: u32;
	let mut v493: R<4>;
	let mut v494: R<2>;
	let mut v657: u32;
	let mut v658: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v663: u32;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v670: u32;
	let mut v671: R<2>;
	let mut v529: u64;
	let mut v530: u32;
	let mut v522: u64;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v498: u32;
	let mut v499: u64;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<4>;
	let mut v527: R<2>;
	let mut v557: u32;
	let mut v501: u32;
	let mut v502: u32;
	let mut v508: u32;
	let mut v509: u64;
	let mut v512: u64;
	let mut v515: u64;
	let mut v519: u32;
	let mut v544: u64;
	let mut v537: u64;
	let mut v538: u64;
	let mut v539: u64;
	let mut v540: u64;
	let mut v542: u64;
	let mut v546: u64;
	let mut v548: u32;
	let mut v551: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v46 = 0i64;
		v50 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v51 = a0.wrapping_add(248u64);
		v52 = (((v51 as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v52.wrapping_add(((v54 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v52.wrapping_add(((v54.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v74 = (0u32 < v56);
		if v74 {
			v76 = 0u32;
			'l3: loop {
				v86 = 0u32;
				'l5: loop {
					'b16: {
						v87 = (fp as u64).wrapping_add(12800);
						iabb2b5a35ac03a09(cx, fp.wrapping_add(57856), v9, v51, v76, v86);
						v89 = (fp as u64).wrapping_add(62976);
						core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
						v91 = (fp as u64).wrapping_add(57856);
						core::ptr::copy((v51 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
						v93 = (fp as u64).wrapping_add(57904);
						v94 = (((v93 as u64)) as *const u32).read_unaligned();
						idfab4989c613a1a5(cx, fp.wrapping_add(57856), v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v76).wrapping_add(v86).wrapping_mul(128u32)));
						v100 = any(&v9);
						if v100 {
							v102 = v86.wrapping_add(1u32);
							if v100 {
								if ((v102 < 2u32)) {
									v86 = v102;
									continue 'l5;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					if v100 {
						v110 = v76.wrapping_add(1u32);
						if v100 {
							if ((v110 < v56)) {
								v76 = v110;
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
			}
		} else {
			break 'b4;
		}
	}
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v58 == 2u32)) {
		v118 = v80.wrapping_add(8u32);
		v121 = (((v118 & ((!3u32)))) as i64);
		v124 = (((a1.wrapping_add(((v118 as u64))) as u64)) as *const i32).read_unaligned();
		v128 = (v121.wrapping_add((((v124 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v60)) {
			(v154, v155) = (0u32, v18);
			'l17: loop {
				'b33: {
					v158 = v128.wrapping_add(v154.wrapping_mul(24u32)).wrapping_add(16u32);
					v161 = (((v158 & ((!7u32)))) as i64);
					v164 = (((a1.wrapping_add(((v158 as u64))) as u64)) as *const i32).read_unaligned();
					v168 = (v161.wrapping_add((((v164 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v62)) {
						(v173, v174) = (0u32, v155);
						'l32: loop {
							'b52: {
								v176 = v168.wrapping_add(v173.wrapping_mul(64u32));
								v177 = (fp as u64).wrapping_add(57856);
								core::ptr::copy((v51 as u64) as *const u8, (v177 as u64) as *mut u8, 104);
								v179 = (fp as u64).wrapping_add(57896);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v181 = (fp as u64).wrapping_add(57952);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v188 = v180.wrapping_add(v154.wrapping_mul(v182).wrapping_add(v173).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v189 = (fp as u64).wrapping_add(68352);
								i1d883aace61a611d(cx, fp.wrapping_add(73216), v9, v52, v188);
								v191 = (fp as u64).wrapping_add(76800);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 88);
								v193 = (fp as u64).wrapping_add(60416);
								ie6e38139017c7d1e(cx, fp.wrapping_add(73216), v9, v189, 4294967295u32);
								v195 = (fp as u64).wrapping_add(88576);
								core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 248);
								v197 = (fp as u64).wrapping_add(58368);
								i286b97a27bdc97c8(cx, fp.wrapping_add(73216), v9, v193);
								v199 = (fp as u64).wrapping_add(86016);
								core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v201 = (fp as u64).wrapping_add(71168);
								core::ptr::copy((v199 as u64) as *const u8, (v201 as u64) as *mut u8, 64);
								v203 = (fp as u64).wrapping_add(13568);
								core::ptr::copy((v199 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = i32fbcb15808b13c1(cx, fp.wrapping_add(57856), v9, a1, v51, v176, v203, 0u32, v154, 0u32, v173, a2);
								if ((!v205)) {
									v214 = orr_r(v174, v9);
									v217 = v214;
									break 'b52;
								} else {
									v217 = v174;
									break 'b52;
								}
							}
							v218 = bic_r(v9, v217);
							v219 = any(&v218);
							if v219 {
								v221 = v173.wrapping_add(1u32);
								if v219 {
									if ((v221 < v62)) {
										(v173, v174) = (v221, v217);
										continue 'l32;
									} else {
										v208 = v217;
										break 'b33;
									}
								} else {
									v208 = v217;
									break 'b33;
								}
							} else {
								v208 = v217;
								break 'b33;
							}
						}
					} else {
						v208 = v155;
						break 'b33;
					}
				}
				v209 = bic_r(v9, v208);
				v210 = any(&v209);
				if v210 {
					v229 = v154.wrapping_add(1u32);
					if v210 {
						if ((v229 < v60)) {
							(v154, v155) = (v229, v208);
							continue 'l17;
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
		'b19: {
			v131 = v80.wrapping_add(32u32);
			v132 = (!7u32);
			v134 = (((v131 & v132)) as i64);
			v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
			v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v142 = v80.wrapping_add(40u32);
			v144 = (((v142 & v132)) as i64);
			v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
			v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v60)) {
				(v237, v238, v239, v240, v241, v242) = (v9, 0u32, splat(v36 as u32), v18, splat64(v46 as u64), splat64(v46 as u64));
				'l18: loop {
					'b49: {
						v244 = v141.wrapping_add(v238.wrapping_mul(136u32));
						if ((v58 == 3u32)) {
							'b46: {
								v260 = v56.wrapping_add(v238);
								v261 = (fp as u64).wrapping_add(13824);
								v262 = (fp as u64).wrapping_add(57856);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v262 as u64) as *mut u8, 104); }
								v264 = (fp as u64).wrapping_add(57896);
								v265 = (((base_on(&v237, (v264 as u64)) as u64)) as *const u32).read_unaligned();
								v266 = (fp as u64).wrapping_add(57952);
								v267 = (((base_on(&v237, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v273 = v265.wrapping_add(v238.wrapping_mul(v267).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v274 = (fp as u64).wrapping_add(17920);
								i1d883aace61a611d(cx, fp.wrapping_add(57856), v237, v52, v273);
								v276 = (fp as u64).wrapping_add(61440);
								if any(&v237) { core::ptr::copy((v276 as u64) as *const u8, (v274 as u64) as *mut u8, 88); }
								v278 = v60.wrapping_add(v260);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v262 as u64) as *mut u8, 104); }
								v280 = (((base_on(&v237, (v264 as u64)) as u64)) as *const u32).read_unaligned();
								v281 = (((base_on(&v237, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v291 = (((base_on(&v237, (v52.wrapping_add(((v280.wrapping_add(v278.wrapping_mul(v281).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v292 = (fp as u64).wrapping_add(15872);
								i4c62510e6da9abfe(cx, fp.wrapping_add(57856), v237, v274, v291);
								v294 = (fp as u64).wrapping_add(81408);
								if any(&v237) { core::ptr::copy((v294 as u64) as *const u8, (v292 as u64) as *mut u8, 64); }
								if any(&v237) { core::ptr::copy((v294 as u64) as *const u8, (v261 as u64) as *mut u8, 64); }
								v298 = (((base_on(&v237, (v292.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v299 = bsl_r(v237, splat(v298 as u32), v239);
								v300 = v244.wrapping_add(8u32);
								v301 = v298;
								v302 = (v301 == 5u32);
								if v302 {
									v308 = 2u32;
									break 'b46;
								} else {
									v308 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v302 {
									v312 = v260;
									break 'b67;
								} else {
									v312 = 0u32;
									break 'b67;
								}
							}
							v313 = i32fbcb15808b13c1(cx, fp.wrapping_add(57856), v237, a1, v51, v300, v261, v308, v238, v312, 0u32, a2);
							if ((!v313)) {
								v316 = orr_r(v240, v237);
								(v253, v254, v255, v256) = (v316, v299, v241, v242);
								break 'b49;
							} else {
								(v253, v254, v255, v256) = (v240, v299, v241, v242);
								break 'b49;
							}
						} else {
							v304 = any(&v237);
							if v304 {
								'b59: {
									v319 = (fp as u64).wrapping_add(13568);
									v320 = (fp as u64).wrapping_add(57856);
									core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v322 = (fp as u64).wrapping_add(57896);
									v323 = (((v322 as u64)) as *const u32).read_unaligned();
									v324 = (fp as u64).wrapping_add(57952);
									v325 = (((v324 as u64)) as *const u32).read_unaligned();
									v331 = v323.wrapping_add(v238.wrapping_mul(v325).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v332 = (fp as u64).wrapping_add(68352);
									i1d883aace61a611d(cx, fp.wrapping_add(73216), v237, v52, v331);
									v334 = (fp as u64).wrapping_add(76800);
									core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
									v336 = (fp as u64).wrapping_add(60416);
									ie6e38139017c7d1e(cx, fp.wrapping_add(73216), v237, v332, 4294967295u32);
									v338 = (fp as u64).wrapping_add(88576);
									core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
									v340 = (fp as u64).wrapping_add(58368);
									i286b97a27bdc97c8(cx, fp.wrapping_add(73216), v237, v336);
									v342 = (fp as u64).wrapping_add(86016);
									core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
									v344 = (fp as u64).wrapping_add(71168);
									core::ptr::copy((v342 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
									v346 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v342 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
									core::ptr::copy((v342 as u64) as *const u8, (v319 as u64) as *mut u8, 64);
									v349 = (fp as u64).wrapping_add(17664);
									core::ptr::copy((v342 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
									v351 = (fp as u64).wrapping_add(19712);
									core::ptr::copy((v319 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
									core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v354 = (((v322 as u64)) as *const u32).read_unaligned();
									v355 = (((v324 as u64)) as *const u32).read_unaligned();
									v361 = v354.wrapping_add(v238.wrapping_mul(v355).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v362 = (fp as u64).wrapping_add(25600);
									i1d883aace61a611d(cx, fp.wrapping_add(57856), v237, v52, v361);
									v364 = (fp as u64).wrapping_add(61440);
									core::ptr::copy((v364 as u64) as *const u8, (v362 as u64) as *mut u8, 88);
									v367 = (((v362.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v369 = (((v362.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v370 = bsl_w(v237, splat64(v367 as u64), v241);
									v371 = bsl_w(v237, splat64(v369 as u64), v242);
									v372 = idab9d5e364062d6e(cx, fp.wrapping_add(57856), v237, v50, v60, v238);
									if ((v64 > 16u32)) {
										v377 = (words2(ge64s(v371, v370))[first(&v237) & 7] != 0);
										if v377 {
											v380 = v371;
											v384 = (words2(ge64(sub64(v380, v370), splat64(262144u64 as u64)))[first(&v237) & 7] != 0);
											if v384 {
												'b91: {
													v387 = (fp as u64).wrapping_add(29184);
													core::ptr::write_bytes((v387 as u64) as *mut u8, 0, 12);
													(((v387 as u64)) as *mut u32).write_unaligned(1u32);
													v390 = (fp as u64).wrapping_add(29188);
													(((v390 as u64)) as *mut u32).write_unaligned(3u32);
													v392 = (fp as u64).wrapping_add(29192);
													(((v392 as u64)) as *mut u32).write_unaligned(4u32);
													v394 = (fp as u64).wrapping_add(29696);
													core::ptr::write_bytes((v394 as u64) as *mut u8, 0, 12);
													(((v394 as u64)) as *mut u32).write_unaligned(3u32);
													v397 = (fp as u64).wrapping_add(29700);
													(((v397 as u64)) as *mut u32).write_unaligned(4u32);
													v399 = (fp as u64).wrapping_add(29704);
													(((v399 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v402 = (((v322 as u64)) as *const u32).read_unaligned();
													v403 = (((v324 as u64)) as *const u32).read_unaligned();
													v409 = v402.wrapping_add(v238.wrapping_mul(v403).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v410 = (fp as u64).wrapping_add(40448);
													i0b71eaf2365df0ea(cx, fp.wrapping_add(57856), v237, a0, v238, 0u32, v64, v409);
													v412 = (fp as u64).wrapping_add(80896);
													core::ptr::copy((v412 as u64) as *const u8, (v410 as u64) as *mut u8, 88);
													v414 = (fp as u64).wrapping_add(32512);
													ie6e38139017c7d1e(cx, fp.wrapping_add(57856), v237, v410, 4294967295u32);
													v416 = (fp as u64).wrapping_add(73216);
													core::ptr::copy((v416 as u64) as *const u8, (v414 as u64) as *mut u8, 248);
													v418 = (fp as u64).wrapping_add(30464);
													i286b97a27bdc97c8(cx, fp.wrapping_add(57856), v237, v414);
													v420 = (fp as u64).wrapping_add(70656);
													v422 = (fp as u64).wrapping_add(57856);
													core::ptr::copy((v420 as u64) as *const u8, (v422 as u64) as *mut u8, 64);
													v424 = (((v422 as u64)) as *const u32).read_unaligned();
													if ((v424 == 0u32)) {
														v443 = 0u64;
														break 'b91;
													} else {
														v436 = (fp as u64).wrapping_add(57904);
														v437 = (((v436 as u64)) as *const u64).read_unaligned();
														v438 = (fp as u64).wrapping_add(57912);
														v439 = (((v438 as u64)) as *const u64).read_unaligned();
														v441 = 8u64.wrapping_mul(v437.wrapping_add(v439));
														v443 = v441;
														break 'b91;
													}
												}
												'b105: {
													v444 = v443.wrapping_add(128u64);
													v445 = (v372 != 0u32);
													if v445 {
														v447 = i5f03b557e0a17bf3(cx, fp.wrapping_add(57856), v237, a0, v238, v64);
														v448 = bsl_r(v237, splat(if v447 { u32::MAX } else { 0 }), splat(if v445 { u32::MAX } else { 0 }));
														v451 = v448;
														break 'b105;
													} else {
														v451 = splat(if v445 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v304 {
														(v453, v454, v455, v456) = (v237, 0u32, splat64(v444 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v457 = (v454 > 0u32);
																if v457 {
																	v466 = bsl_r(v453, splat(if ((v372 == 0u32)) { u32::MAX } else { 0 }), splat(if v457 { u32::MAX } else { 0 }));
																	v469 = v466;
																	break 'b118;
																} else {
																	v469 = splat(if v457 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v470 = v469;
																v471 = bic_r(v453, v470);
																v472 = (v454 == 1u32);
																if v472 {
																	v475 = bsl_r(v471, splat(if ((v372 != 2u32)) { u32::MAX } else { 0 }), splat(if v472 { u32::MAX } else { 0 }));
																	v478 = v475;
																	break 'b125;
																} else {
																	v478 = splat(if v472 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v481 = orr_r(v469, and_r(v478, v451));
																v482 = and_r(v453, v481);
																v483 = bic_r(v453, v482);
																v484 = bic_r(v483, v240);
																v485 = any(&v484);
																if v485 {
																	'b136: {
																		v488 = ((v454 as u64)).wrapping_mul(4u64);
																		v490 = (((v387.wrapping_add(v488) as u64)) as *const u32).read_unaligned();
																		if v485 {
																			v529 = v394.wrapping_add(v488);
																			v530 = (((v529 as u64)) as *const u32).read_unaligned();
																			if ((v490 < v530)) {
																				(v498, v499) = (v490, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																						v501 = (((v322 as u64)) as *const u32).read_unaligned();
																						v502 = (((v324 as u64)) as *const u32).read_unaligned();
																						v508 = v501.wrapping_add(v238.wrapping_mul(v502).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v498).wrapping_mul(128u32));
																						v509 = (fp as u64).wrapping_add(54272);
																						i0b71eaf2365df0ea(cx, fp.wrapping_add(57856), v484, a0, v238, v498, v64, v508);
																						core::ptr::copy((v412 as u64) as *const u8, (v509 as u64) as *mut u8, 88);
																						v512 = (fp as u64).wrapping_add(46336);
																						ie6e38139017c7d1e(cx, fp.wrapping_add(57856), v484, v509, 4294967295u32);
																						core::ptr::copy((v416 as u64) as *const u8, (v512 as u64) as *mut u8, 248);
																						v515 = (fp as u64).wrapping_add(44288);
																						i286b97a27bdc97c8(cx, fp.wrapping_add(57856), v484, v512);
																						core::ptr::copy((v420 as u64) as *const u8, (v515 as u64) as *mut u8, 64);
																						core::ptr::copy((v420 as u64) as *const u8, (v422 as u64) as *mut u8, 64);
																						v519 = (((v422 as u64)) as *const u32).read_unaligned();
																						if ((v519 == 0u32)) {
																							v544 = 0u64;
																							break 'b146;
																						} else {
																							v537 = (fp as u64).wrapping_add(57904);
																							v538 = (((v537 as u64)) as *const u64).read_unaligned();
																							v539 = (fp as u64).wrapping_add(57912);
																							v540 = (((v539 as u64)) as *const u64).read_unaligned();
																							v542 = 8u64.wrapping_mul(v538.wrapping_add(v540));
																							v544 = v542;
																							break 'b146;
																						}
																					}
																					v546 = v499.wrapping_add(v544.wrapping_add(128u64));
																					if v485 {
																						v548 = v498.wrapping_add(1u32);
																						if v485 {
																							v551 = (((v529 as u64)) as *const u32).read_unaligned();
																							if ((v548 < v551)) {
																								(v498, v499) = (v548, v546);
																								continue 'l139;
																							} else {
																								v522 = v546;
																								break 'b136;
																							}
																						} else {
																							v522 = v546;
																							break 'b136;
																						}
																					} else {
																						v522 = v546;
																						break 'b136;
																					}
																				}
																			} else {
																				v522 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v522 = 0u64;
																			break 'b136;
																		}
																	}
																	v524 = lt64(splat64(v522 as u64), v455);
																	v525 = and_r(v484, v524);
																	v526 = bsl_w(v525, splat64(v522 as u64), v455);
																	v527 = bsl_r(v525, splat(v454 as u32), v456);
																	(v493, v494) = (v526, v527);
																	break 'b133;
																} else {
																	(v493, v494) = (v455, v456);
																	break 'b133;
																}
															}
															v495 = bic_r(v453, v240);
															v496 = any(&v495);
															if v496 {
																v557 = v454.wrapping_add(1u32);
																if v496 {
																	if ((v557 < 3u32)) {
																		(v453, v454, v455, v456) = (v495, v557, v493, v494);
																		continue 'l112;
																	} else {
																		v459 = v494;
																		break 'b113;
																	}
																} else {
																	v459 = v494;
																	break 'b113;
																}
															} else {
																v459 = v494;
																break 'b113;
															}
														}
													} else {
														v459 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v460 = bic_r(v237, v240);
												v461 = any(&v460);
												if v461 {
													core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v566 = (((v322 as u64)) as *const u32).read_unaligned();
													v567 = (((v324 as u64)) as *const u32).read_unaligned();
													v577 = (((v52.wrapping_add(((v566.wrapping_add(v238.wrapping_mul(v567).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v578 = (v577 != 0u32);
													v579 = clt_r(v459, splat(3u32 as u32));
													v580 = ceq_r(v459, splat(1u32 as u32));
													v586 = and_r(v579, ceq_r(and_r(and_r(v580, splat(if ((v372 != 2u32)) { u32::MAX } else { 0 })), splat(if v578 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v587 = and_r(v460, v586);
													v588 = any(&v587);
													if v588 {
														'b126: {
															v591 = (fp as u64).wrapping_add(43776);
															v594 = add64(splat64(v387 as u64), mul64(cat_w(v459, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v595 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v387 as u64))) as *const u32, v459.0[r], v587.0[r])));
															core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
															v597 = (((v322 as u64)) as *const u32).read_unaligned();
															v598 = (((v324 as u64)) as *const u32).read_unaligned();
															v605 = (words2(add_r(splat(v597 as u32), mul_r(add_r(splat(v238.wrapping_mul(v598).wrapping_add(0u32).wrapping_mul(6u32) as u32), v595), splat(128u32 as u32))))[first(&v587) & 7] as u32);
															i1d883aace61a611d(cx, fp.wrapping_add(73216), v587, v52, v605);
															core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
															ie6e38139017c7d1e(cx, fp.wrapping_add(73216), v587, v332, 4294967295u32);
															core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
															i286b97a27bdc97c8(cx, fp.wrapping_add(73216), v587, v336);
															core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
															core::ptr::copy((v342 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
															v613 = (fp as u64).wrapping_add(45824);
															core::ptr::copy((v342 as u64) as *const u8, (v613 as u64) as *mut u8, 64);
															core::ptr::copy((v342 as u64) as *const u8, (v591 as u64) as *mut u8, 64);
															v616 = (fp as u64).wrapping_add(47872);
															v617 = v580;
															v618 = bic_r(v587, v617);
															v619 = any(&v618);
															if v619 {
																v622 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v387 as u64))) as *const u32, v459.0[r], v618.0[r])));
																v623 = add_r(v622, splat(1u32 as u32));
																core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																v625 = (((v322 as u64)) as *const u32).read_unaligned();
																v626 = (((v324 as u64)) as *const u32).read_unaligned();
																v633 = (words2(add_r(splat(v625 as u32), mul_r(add_r(splat(v238.wrapping_mul(v626).wrapping_add(0u32).wrapping_mul(6u32) as u32), v623), splat(128u32 as u32))))[first(&v618) & 7] as u32);
																i1d883aace61a611d(cx, fp.wrapping_add(73216), v618, v52, v633);
																core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
																ie6e38139017c7d1e(cx, fp.wrapping_add(73216), v618, v332, 4294967295u32);
																core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
																i286b97a27bdc97c8(cx, fp.wrapping_add(73216), v618, v336);
																core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
																core::ptr::copy((v342 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
																v641 = (fp as u64).wrapping_add(49920);
																core::ptr::copy((v342 as u64) as *const u8, (v641 as u64) as *mut u8, 64);
																v643 = bsl_w(v618, splat64(v641 as u64), splat64(v591 as u64));
																v646 = v643;
																break 'b126;
															} else {
																v646 = splat64(v591 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v646); core::ptr::copy(f[first(&v587) & 7] as *const u8, (v616 as u64) as *mut u8, 64); }
														v649 = (words2(cne_r(v459, splat(1u32 as u32)))[first(&v587) & 7] != 0);
														v650 = icaee0a00f115a97c(cx, fp.wrapping_add(57856), v587, v591, v616, v649);
														v651 = icaee0a00f115a97c(cx, fp.wrapping_add(57856), v587, v319, v319, false);
														if ((v650 < v651)) {
															core::ptr::copy((v591 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
															core::ptr::copy((v616 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
															v657 = (words2(bsl_r(v618, splat(18u32 as u32), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v658 = bsl_r(v587, splat(v657 as u32), splat(0u32 as u32));
															v660 = ceq_r(v459, splat(0u32 as u32));
															v661 = bic_r(v587, v660);
															v663 = (words2(bsl_r(v661, splat(1u32 as u32), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v664 = bsl_r(v587, splat(v663 as u32), splat(0u32 as u32));
															v665 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v387 as u64))) as *const u32, v459.0[r], v587.0[r])));
															v666 = bsl_r(v587, v665, splat(0u32 as u32));
															v667 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v387 as u64))) as *const u32, v459.0[r], v618.0[r])));
															v670 = (words2(bsl_r(v618, add_r(v667, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v671 = bsl_r(v587, splat(v670 as u32), splat(0u32 as u32));
															(v428, v429, v430, v431, v432) = (v460, v658, v664, v666, v671);
															break 'b59;
														} else {
															(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v433 = any(&v428);
								if v433 {
									(((a1.wrapping_add(((v244.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v429)[last(&v428)] as u32));
									(((a1.wrapping_add(((v244.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v430)[last(&v428)] as u32));
									v682 = v244.wrapping_add(8u32);
									v683 = (words2(v431)[first(&v428) & 7] as u32);
									v684 = i399ef750f50500c0(cx, fp.wrapping_add(57856), v428, a1, v51, v682, v349, 0u32, v238, v683, 0u32, a2);
									v686 = ceq_r(v684, R([vdupq_n_u32(0); 2]));
									v687 = and_r(v428, v686);
									v688 = orr_r(v240, v687);
									v689 = bic_r(v428, v688);
									v690 = any(&v689);
									if v690 {
										'b100: {
											v693 = cne_r(v429, splat(0u32 as u32));
											v694 = v693;
											v695 = and_r(v689, v694);
											v696 = any(&v695);
											if v696 {
												v699 = v244.wrapping_add(72u32);
												v700 = (words2(v432)[first(&v695) & 7] as u32);
												v701 = i399ef750f50500c0(cx, fp.wrapping_add(57856), v695, a1, v51, v699, v351, 0u32, v238, v700, 0u32, a2);
												v703 = bsl_r(v695, ceq_r(v701, R([vdupq_n_u32(0); 2])), v693);
												v706 = v703;
												break 'b100;
											} else {
												v706 = v693;
												break 'b100;
											}
										}
										v707 = v706;
										v708 = and_r(v689, v707);
										v709 = orr_r(v688, v708);
										(v253, v254, v255, v256) = (v709, v239, v370, v371);
										break 'b49;
									} else {
										(v253, v254, v255, v256) = (v688, v239, v370, v371);
										break 'b49;
									}
								} else {
									(v253, v254, v255, v256) = (v240, v239, v370, v371);
									break 'b49;
								}
							} else {
								(v253, v254, v255, v256) = (v240, v239, v241, v242);
								break 'b49;
							}
						}
					}
					v257 = bic_r(v237, v253);
					v258 = any(&v257);
					if v258 {
						v711 = v238.wrapping_add(1u32);
						if v258 {
							if ((v711 < v60)) {
								(v237, v238, v239, v240, v241, v242) = (v257, v711, v254, v253, v255, v256);
								continue 'l18;
							} else {
								v247 = v253;
								break 'b19;
							}
						} else {
							v247 = v253;
							break 'b19;
						}
					} else {
						v247 = v253;
						break 'b19;
					}
				}
			} else {
				v247 = v18;
				break 'b19;
			}
		}
		v248 = bic_r(v9, v247);
		v249 = any(&v248);
		if v249 {
			if v249 {
				if v74 {
					(v721, v722, v723) = (v248, 0u32, v247);
					'l62: loop {
						'b86: {
							v725 = v151.wrapping_add(v722.wrapping_mul(200u32));
							v726 = v725.wrapping_add(8u32);
							v727 = (fp as u64).wrapping_add(57856);
							if any(&v721) { core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104); }
							v729 = (fp as u64).wrapping_add(57904);
							v730 = (((base_on(&v721, (v729 as u64)) as u64)) as *const u32).read_unaligned();
							v731 = 2u32.wrapping_mul(v722);
							v734 = v730.wrapping_add(v731.wrapping_add(0u32).wrapping_mul(128u32));
							v735 = (fp as u64).wrapping_add(68352);
							i1d883aace61a611d(cx, fp.wrapping_add(73216), v721, v52, v734);
							v737 = (fp as u64).wrapping_add(76800);
							if any(&v721) { core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88); }
							v739 = (fp as u64).wrapping_add(60416);
							ie6e38139017c7d1e(cx, fp.wrapping_add(73216), v721, v735, 4294967295u32);
							v741 = (fp as u64).wrapping_add(88576);
							if any(&v721) { core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248); }
							v743 = (fp as u64).wrapping_add(58368);
							i286b97a27bdc97c8(cx, fp.wrapping_add(73216), v721, v739);
							v745 = (fp as u64).wrapping_add(86016);
							if any(&v721) { core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64); }
							v747 = (fp as u64).wrapping_add(71168);
							if any(&v721) { core::ptr::copy((v745 as u64) as *const u8, (v747 as u64) as *mut u8, 64); }
							v749 = (fp as u64).wrapping_add(13568);
							if any(&v721) { core::ptr::copy((v745 as u64) as *const u8, (v749 as u64) as *mut u8, 64); }
							v751 = i32fbcb15808b13c1(cx, fp.wrapping_add(57856), v721, a1, v51, v726, v749, 1u32, v722, 0u32, 0u32, a2);
							if ((!v751)) {
								v758 = orr_r(v723, v721);
								v762 = v758;
								break 'b86;
							} else {
								v760 = any(&v721);
								if v760 {
									v766 = v725.wrapping_add(72u32);
									core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104);
									v768 = (((v729 as u64)) as *const u32).read_unaligned();
									i1d883aace61a611d(cx, fp.wrapping_add(73216), v721, v52, v768.wrapping_add(v731.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88);
									ie6e38139017c7d1e(cx, fp.wrapping_add(73216), v721, v735, 4294967295u32);
									core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248);
									i286b97a27bdc97c8(cx, fp.wrapping_add(73216), v721, v739);
									core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
									core::ptr::copy((v745 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
									v779 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v745 as u64) as *const u8, (v779 as u64) as *mut u8, 64);
									v781 = i32fbcb15808b13c1(cx, fp.wrapping_add(57856), v721, a1, v51, v766, v779, 1u32, v722, 1u32, 0u32, a2);
									if ((!v781)) {
										v785 = orr_r(v723, v721);
										v762 = v785;
										break 'b86;
									} else {
										if v760 {
											v788 = v725.wrapping_add(136u32);
											v790 = v60.wrapping_add(v66).wrapping_add(v722);
											core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104);
											v792 = (fp as u64).wrapping_add(57896);
											v793 = (((v792 as u64)) as *const u32).read_unaligned();
											v794 = (fp as u64).wrapping_add(57952);
											v795 = (((v794 as u64)) as *const u32).read_unaligned();
											i1d883aace61a611d(cx, fp.wrapping_add(73216), v721, v52, v793.wrapping_add(v790.wrapping_mul(v795).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88);
											ie6e38139017c7d1e(cx, fp.wrapping_add(73216), v721, v735, 4294967295u32);
											core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248);
											i286b97a27bdc97c8(cx, fp.wrapping_add(73216), v721, v739);
											core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
											core::ptr::copy((v745 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
											v809 = (fp as u64).wrapping_add(17664);
											core::ptr::copy((v745 as u64) as *const u8, (v809 as u64) as *mut u8, 64);
											v811 = i32fbcb15808b13c1(cx, fp.wrapping_add(57856), v721, a1, v51, v788, v809, 0u32, v790, 0u32, 0u32, a2);
											if ((!v811)) {
												v815 = orr_r(v723, v721);
												v762 = v815;
												break 'b86;
											} else {
												v762 = v723;
												break 'b86;
											}
										} else {
											v762 = v723;
											break 'b86;
										}
									}
								} else {
									v762 = v723;
									break 'b86;
								}
							}
						}
						v763 = bic_r(v721, v762);
						v764 = any(&v763);
						if v764 {
							v818 = v722.wrapping_add(1u32);
							if v764 {
								if ((v818 < v56)) {
									(v721, v722, v723) = (v763, v818, v762);
									continue 'l62;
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
		} else {
			return ;
		}
	}
}

