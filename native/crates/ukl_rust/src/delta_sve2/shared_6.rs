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
pub(super) unsafe fn i0e732a8f4d29a4c6(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v32: R<2>;
	let mut v92: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v102: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: bool;
	let mut v131: bool;
	let mut v128: u32;
	let mut v129: bool;
	let mut v136: R<2>;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v150: u64;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v164: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u64;
	let mut v166: u32;
	let mut v169: u32;
	let mut v173: u32;
	let mut v177: u32;
	let mut v214: R<2>;
	let mut v235: u32;
	let mut v206: u32;
	let mut v210: u32;
	let mut v211: bool;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v237: u32;
	let mut v240: u64;
	let mut v241: u32;
	let mut v223: bool;
	let mut v224: R<2>;
	let mut v227: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v259: u32;
	let mut v263: u32;
	let mut v264: u32;
	let mut v269: u32;
	let mut v273: u32;
	let mut v274: bool;
	let mut v290: u32;
	let mut v277: u32;
	let mut v292: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: bool;
	let mut v282: u32;
	let mut v309: u32;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v377: u32;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u32;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v319: bool;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v400: u32;
	let mut v418: R<2>;
	let mut v419: u32;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v430: u32;
	let mut v433: u32;
	let mut v437: u32;
	let mut v441: u32;
	let mut v624: R<2>;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v630: R<2>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v330: u64;
	let mut v331: u32;
	let mut v410: u32;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v474: bool;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v336: u32;
	let mut v337: bool;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v476: bool;
	let mut v639: R<2>;
	let mut v640: u32;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v679: R<2>;
	let mut v680: bool;
	let mut v342: u32;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v615: u32;
	let mut v658: u32;
	let mut v661: u32;
	let mut v665: u32;
	let mut v669: u32;
	let mut v1051: u64;
	let mut v1052: R<2>;
	let mut v1079: u64;
	let mut v1084: u64;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1092: bool;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v479: R<2>;
	let mut v480: u32;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v707: R<2>;
	let mut v708: R<4>;
	let mut v709: R<2>;
	let mut v710: R<4>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v725: bool;
	let mut v352: bool;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v495: u32;
	let mut v496: u32;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v727: bool;
	let mut v1103: u64;
	let mut v1104: u32;
	let mut v1108: R<2>;
	let mut v1109: R<2>;
	let mut v1110: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v1043: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v520: bool;
	let mut v730: R<2>;
	let mut v731: u32;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v744: u32;
	let mut v749: u32;
	let mut v753: u32;
	let mut v754: u32;
	let mut v755: u32;
	let mut v369: u32;
	let mut v607: u32;
	let mut v526: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v541: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v782: bool;
	let mut v571: u64;
	let mut v573: u32;
	let mut v574: u64;
	let mut v578: u32;
	let mut v579: u64;
	let mut v583: u32;
	let mut v584: bool;
	let mut v587: R<2>;
	let mut v546: R<2>;
	let mut v774: R<2>;
	let mut v775: bool;
	let mut v785: u64;
	let mut v787: u32;
	let mut v790: R<2>;
	let mut v791: u32;
	let mut v792: R<2>;
	let mut v604: R<2>;
	let mut v594: u64;
	let mut v598: u32;
	let mut v601: bool;
	let mut v602: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v591: R<2>;
	let mut v551: R<2>;
	let mut v1035: u32;
	let mut v793: bool;
	let mut v605: R<2>;
	let mut v556: R<2>;
	let mut v821: bool;
	let mut v795: R<2>;
	let mut v561: R<2>;
	let mut v825: R<2>;
	let mut v828: R<2>;
	let mut v796: R<2>;
	let mut v801: R<2>;
	let mut v802: bool;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v807: R<2>;
	let mut v810: u64;
	let mut v811: u32;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: u32;
	let mut v816: R<2>;
	let mut v817: u32;
	let mut v819: R<2>;
	let mut v566: R<2>;
	let mut v569: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: bool;
	let mut v856: R<2>;
	let mut v858: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: bool;
	let mut v877: R<2>;
	let mut v879: R<2>;
	let mut v884: bool;
	let mut v841: u32;
	let mut v848: R<2>;
	let mut v1001: R<2>;
	let mut v886: u64;
	let mut v888: u64;
	let mut v892: u32;
	let mut v893: u64;
	let mut v895: u32;
	let mut v896: bool;
	let mut v899: R<2>;
	let mut v845: R<2>;
	let mut v849: R<2>;
	let mut v850: bool;
	let mut v989: R<2>;
	let mut v990: u32;
	let mut v916: R<2>;
	let mut v906: u64;
	let mut v910: u32;
	let mut v913: bool;
	let mut v914: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v852: u32;
	let mut v991: R<2>;
	let mut v994: R<2>;
	let mut v999: R<2>;
	let mut v917: R<2>;
	let mut v920: R<2>;
	let mut v922: R<2>;
	let mut v928: R<2>;
	let mut v1009: u32;
	let mut v929: bool;
	let mut v1017: R<2>;
	let mut v1019: R<4>;
	let mut v1020: R<2>;
	let mut v1030: bool;
	let mut v934: R<2>;
	let mut v936: R<2>;
	let mut v944: R<2>;
	let mut v946: R<2>;
	let mut v954: R<2>;
	let mut v956: R<2>;
	let mut v964: R<2>;
	let mut v966: R<2>;
	let mut v974: R<2>;
	let mut v976: R<2>;
	let mut v982: R<2>;
	let mut v984: R<2>;
	v32 = k;
	v92 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3 as u64)) as *const u32).read_unaligned();
	v96 = (fp as u64).wrapping_add(7936);
	v97 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(49152), v32);
	v99 = (fp as u64).wrapping_add(66048);
	core::ptr::copy((v99 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	core::ptr::copy((v97 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	v102 = ia215259217eebe44(cx, fp.wrapping_add(49152), v32, a27);
	if ((v102 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v106 = i6506bd37c82c5674(cx, fp.wrapping_add(49152), v32, v102);
			v110 = a1.wrapping_add((((v102.wrapping_mul(v92) as u64)).wrapping_mul(4u64)));
			v113 = a2.wrapping_add(((v102.wrapping_mul(v94) as u64)));
			v119 = ((v102.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v120 = a4.wrapping_add(v119);
			v121 = a5.wrapping_add(v119);
			v122 = v121.wrapping_add(360u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = (v123 != 0u32);
			if v124 {
				v131 = v124;
				break 'b5;
			} else {
				v128 = (((v121.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v129 = (v128 != 0u32);
				v131 = v129;
				break 'b5;
			}
		}
		if v131 {
			return ;
		} else {
			v136 = add_r(splat(a27.wrapping_sub(v106).wrapping_mul(8u32) as u32), a28);
			v141 = (((v120.wrapping_add((((0u32.wrapping_add(v95) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v143 = cge_r(v136, splat(v141 as u32));
			v144 = and_r(v32, v143);
			v145 = bic_r(v32, v144);
			v146 = any(&v145);
			if v146 {
				'b14: {
					v148 = (fp as u64).wrapping_add(26880);
					i42a04ba904ef2a7c(cx, fp.wrapping_add(49152), v145, v96, v113);
					v150 = (fp as u64).wrapping_add(64000);
					core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 216);
					v153 = (((v148.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v155 = (((v110.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v156 = if4d177b29973b08b(cx, fp.wrapping_add(49152), v145, v96, v155);
					v157 = iec780672dc8ebec8(cx, fp.wrapping_add(49152), v145, v96, v113);
					v159 = (((v156.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v160 = v156.wrapping_add(536u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					if v146 {
						if ((0u32 < v157)) {
							v164 = 0u32;
							'l15: loop {
								'b25: {
									v166 = 2560u32.wrapping_add(24u32.wrapping_mul(v164));
									v169 = (((v156.wrapping_add(((v166 as u64))) as u64)) as *const u32).read_unaligned();
									v173 = (((v156.wrapping_add(((v166.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v177 = (((v156.wrapping_add(((v166.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v177 == 0u32)) {
										if ((v173 > 0u32)) {
											v206 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v169)) as u64))) as u64)) as *const u32).read_unaligned();
											v210 = (((v156.wrapping_add(((v206.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v211 = (v210 != 0u32);
											if v211 {
												v223 = ia0b503ca5bd77804(cx, fp.wrapping_add(49152), v145, v156, v206);
												v224 = bsl_r(v145, splat(if v223 { u32::MAX } else { 0 }), splat(if v211 { u32::MAX } else { 0 }));
												v214 = v224;
												break 'b25;
											} else {
												v214 = splat(if v211 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v214 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v214 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v217 = v156.wrapping_add(((v166.wrapping_add(8u32) as u64)));
								v218 = v214;
								v219 = bic_r(v145, v218);
								(((v217 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v219, splat(0u32 as u32), splat(1u32 as u32)))[last(&v145)] as u32));
								if v146 {
									v227 = v164.wrapping_add(1u32);
									if v146 {
										if ((v227 < v157)) {
											v164 = v227;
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
					v180 = (fp as u64).wrapping_add(38912);
					v181 = v156.wrapping_add(524u64);
					v182 = (((v181 as u64)) as *const u32).read_unaligned();
					v183 = v182.wrapping_add(7u32);
					v186 = ((v183 & ((!7u32)))).wrapping_add(0u32);
					v187 = (fp as u64).wrapping_add(39680);
					i6d43e47980f5f230(cx, fp.wrapping_add(49152), v145, v156, v157, v159, v186);
					v189 = (fp as u64).wrapping_add(52224);
					core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 24);
					core::ptr::copy((v187 as u64) as *const u8, (v180 as u64) as *mut u8, 24);
					i9fb1345f477bf4af(cx, fp.wrapping_add(49152), v145, v180);
					if v146 {
						if ((0u32 < v157)) {
							v235 = 0u32;
							'l26: loop {
								'b42: {
									v237 = 2560u32.wrapping_add(24u32.wrapping_mul(v235));
									v240 = v156.wrapping_add(((v237.wrapping_add(8u32) as u64)));
									v241 = (((v240 as u64)) as *const u32).read_unaligned();
									if ((((v241 & 1u32)) != 0u32)) {
										v253 = v156.wrapping_add(((v237 as u64)));
										v254 = (((v253 as u64)) as *const u32).read_unaligned();
										v259 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v254)) as u64))) as u64)) as *const u32).read_unaligned();
										v263 = (((v156.wrapping_add(((v259.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v264 = (((v253 as u64)) as *const u32).read_unaligned();
										v269 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v264)) as u64))) as u64)) as *const u32).read_unaligned();
										v273 = (((v156.wrapping_add(((v269.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v274 = i453661539596c98c(cx, fp.wrapping_add(49152), v145, v180, v263, v273, true);
										if v274 {
											v277 = (((v240 as u64)) as *const u32).read_unaligned();
											(((v240 as u64)) as *mut u32).write_unaligned(((v277 | 2u32)));
											break 'b42;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
								if v146 {
									v282 = v235.wrapping_add(1u32);
									if v146 {
										if ((v282 < v157)) {
											v235 = v282;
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
					if v146 {
						if ((0u32 < v157)) {
							v290 = 0u32;
							'l43: loop {
								'b57: {
									v292 = 2560u32.wrapping_add(24u32.wrapping_mul(v290));
									v295 = v156.wrapping_add(((v292.wrapping_add(12u32) as u64)));
									v296 = (((v295 as u64)) as *const u32).read_unaligned();
									v297 = (v296 == 0u32);
									if v297 {
										v309 = (((v156.wrapping_add(((v292.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v311 = bsl_r(v145, splat(if ((v309 > 0u32)) { u32::MAX } else { 0 }), splat(if v297 { u32::MAX } else { 0 }));
										v314 = v311;
										break 'b57;
									} else {
										v314 = splat(if v297 { u32::MAX } else { 0 });
										break 'b57;
									}
								}
								'b70: {
									v315 = v314;
									v316 = and_r(v145, v315);
									v317 = any(&v316);
									if v317 {
										v319 = i59fa416376a0b9e8(cx, fp.wrapping_add(49152), v316, v180, v290);
										v320 = bsl_r(v316, splat(if v319 { u32::MAX } else { 0 }), v314);
										v323 = v320;
										break 'b70;
									} else {
										v323 = v314;
										break 'b70;
									}
								}
								'b85: {
									v324 = v323;
									v325 = and_r(v145, v324);
									v326 = any(&v325);
									if v326 {
										v330 = v156.wrapping_add(((v292.wrapping_add(8u32) as u64)));
										v331 = (((v330 as u64)) as *const u32).read_unaligned();
										(((v330 as u64)) as *mut u32).write_unaligned(((v331 | 8u32)));
										break 'b85;
									} else {
										break 'b85;
									}
								}
								'b105: {
									v336 = (((v295 as u64)) as *const u32).read_unaligned();
									v337 = (v336 == 0u32);
									if v337 {
										v342 = (((v156.wrapping_add(((v292.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v344 = bsl_r(v145, splat(if ((v342 > 0u32)) { u32::MAX } else { 0 }), splat(if v337 { u32::MAX } else { 0 }));
										v347 = v344;
										break 'b105;
									} else {
										v347 = splat(if v337 { u32::MAX } else { 0 });
										break 'b105;
									}
								}
								'b123: {
									v348 = v347;
									v349 = and_r(v145, v348);
									v350 = any(&v349);
									if v350 {
										v352 = ibab7167b8855b657(cx, fp.wrapping_add(49152), v349, v180, v290);
										v353 = bsl_r(v349, splat(if v352 { u32::MAX } else { 0 }), v347);
										v356 = v353;
										break 'b123;
									} else {
										v356 = v347;
										break 'b123;
									}
								}
								'b141: {
									v357 = v356;
									v358 = and_r(v145, v357);
									v359 = any(&v358);
									if v359 {
										v363 = v156.wrapping_add(((v292.wrapping_add(8u32) as u64)));
										v364 = (((v363 as u64)) as *const u32).read_unaligned();
										(((v363 as u64)) as *mut u32).write_unaligned(((v364 | 16u32)));
										break 'b141;
									} else {
										break 'b141;
									}
								}
								if v146 {
									v369 = v290.wrapping_add(1u32);
									if v146 {
										if ((v369 < v157)) {
											v290 = v369;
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
					if v146 {
						if ((0u32 < v157)) {
							v377 = 0u32;
							'l58: loop {
								'b71: {
									v379 = 2560u32.wrapping_add(24u32.wrapping_mul(v377));
									v382 = v156.wrapping_add(((v379.wrapping_add(8u32) as u64)));
									v383 = (((v382 as u64)) as *const u32).read_unaligned();
									if ((((v383 & 8u32)) != 0u32)) {
										(((v156.wrapping_add(((v379.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b71;
									} else {
										v400 = (((v382 as u64)) as *const u32).read_unaligned();
										if ((((v400 & 16u32)) != 0u32)) {
											(((v156.wrapping_add(((v379.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(12u32);
											break 'b71;
										} else {
											break 'b71;
										}
									}
								}
								if v146 {
									v410 = v377.wrapping_add(1u32);
									if v146 {
										if ((v410 < v157)) {
											v377 = v410;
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
					i9fb1345f477bf4af(cx, fp.wrapping_add(49152), v145, v180);
					if v146 {
						if ((0u32 < v157)) {
							(v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l74: loop {
								'b88: {
									v430 = 2560u32.wrapping_add(24u32.wrapping_mul(v419));
									v433 = (((base_on(&v418, (v156.wrapping_add(((v430 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v437 = (((base_on(&v418, (v156.wrapping_add(((v430.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v441 = (((base_on(&v418, (v156.wrapping_add(((v430.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v441 != 0u32)) {
										(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v420, v421, v422, v423, v424, v425, v426, v427, v428);
										break 'b88;
									} else {
										v474 = any(&v418);
										if v474 {
											v476 = ia9cdcd7d7eaffcb5(cx, fp.wrapping_add(49152), v418, v180, v419);
											if v474 {
												if ((0u32 < v437)) {
													(v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (v418, 0u32, v420, v421, v422, v423, v424, v425, v426, v427, v428);
													'l118: loop {
														'b142: {
															'b136: {
																v495 = (((base_on(&v479, (v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v433.wrapping_add(v480))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v496 = i2f101c090d7a5ba4(cx, fp.wrapping_add(49152), v479, v156, v495);
																if v476 {
																	if ((v496 == 3u32)) {
																		(v503, v504, v505, v506, v507, v508, v509, v510, v511) = (v481, v482, v483, v484, v485, v486, v487, v488, v489);
																		break 'b142;
																	} else {
																		break 'b136;
																	}
																} else {
																	break 'b136;
																}
															}
															v520 = any(&v479);
															if v520 {
																'b160: {
																	if ((v496 == 0u32)) {
																		v526 = bsl_r(v479, add_r(v481, splat(1u32 as u32)), v481);
																		(v530, v531, v532, v533, v534, v535, v536, v537) = (v526, v482, v483, v484, v485, v486, v487, v488);
																		break 'b160;
																	} else {
																		if ((v496 == 1u32)) {
																			v541 = bsl_r(v479, add_r(v482, splat(1u32 as u32)), v482);
																			(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v541, v483, v484, v485, v486, v487, v488);
																			break 'b160;
																		} else {
																			if ((v496 == 2u32)) {
																				v546 = bsl_r(v479, add_r(v483, splat(1u32 as u32)), v483);
																				(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v546, v484, v485, v486, v487, v488);
																				break 'b160;
																			} else {
																				if ((v496 == 3u32)) {
																					v551 = bsl_r(v479, add_r(v484, splat(1u32 as u32)), v484);
																					(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v551, v485, v486, v487, v488);
																					break 'b160;
																				} else {
																					if ((v496 == 4u32)) {
																						v556 = bsl_r(v479, add_r(v485, splat(1u32 as u32)), v485);
																						(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v484, v556, v486, v487, v488);
																						break 'b160;
																					} else {
																						if ((v496 == 5u32)) {
																							v561 = bsl_r(v479, add_r(v486, splat(1u32 as u32)), v486);
																							(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v484, v485, v561, v487, v488);
																							break 'b160;
																						} else {
																							if ((v496 == 6u32)) {
																								v566 = bsl_r(v479, add_r(v487, splat(1u32 as u32)), v487);
																								(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v484, v485, v486, v566, v488);
																								break 'b160;
																							} else {
																								v569 = bsl_r(v479, add_r(v488, splat(1u32 as u32)), v488);
																								(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v484, v485, v486, v487, v569);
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
																	v538 = (v496 == 2u32);
																	if v538 {
																		'b185: {
																			v571 = (fp as u64).wrapping_add(49152);
																			core::ptr::copy((v180 as u64) as *const u8, (v571 as u64) as *mut u8, 24);
																			v573 = v495.wrapping_add(48u32);
																			v574 = (((v571 as u64)) as *const u64).read_unaligned();
																			v578 = (((v574.wrapping_add(((v573.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v579 = (((v571 as u64)) as *const u64).read_unaligned();
																			v583 = (((v579.wrapping_add(((v495.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v584 = (v578 == v583);
																			if v584 {
																				v604 = splat(if v584 { u32::MAX } else { 0 });
																				break 'b185;
																			} else {
																				v594 = (((v571 as u64)) as *const u64).read_unaligned();
																				v598 = (((v594.wrapping_add(((v573.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v601 = i453661539596c98c(cx, fp.wrapping_add(51712), v479, v571, v578, v583, ((((v598 & 255u32)) == 255u32)));
																				v602 = bsl_r(v479, splat(if v601 { u32::MAX } else { 0 }), splat(if v584 { u32::MAX } else { 0 }));
																				v604 = v602;
																				break 'b185;
																			}
																		}
																		v605 = bsl_r(v479, v604, splat(if v538 { u32::MAX } else { 0 }));
																		v587 = v605;
																		break 'b179;
																	} else {
																		v587 = splat(if v538 { u32::MAX } else { 0 });
																		break 'b179;
																	}
																}
																v588 = v587;
																v589 = and_r(v479, v588);
																v591 = bsl_r(v589, add_r(v489, splat(1u32 as u32)), v489);
																(v503, v504, v505, v506, v507, v508, v509, v510, v511) = (v530, v531, v532, v533, v534, v535, v536, v537, v591);
																break 'b142;
															} else {
																(v503, v504, v505, v506, v507, v508, v509, v510, v511) = (v481, v482, v483, v484, v485, v486, v487, v488, v489);
																break 'b142;
															}
														}
														v512 = bic_r(v479, v144);
														v513 = any(&v512);
														if v513 {
															v607 = v480.wrapping_add(1u32);
															if v513 {
																if ((v607 < v437)) {
																	(v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (v512, v607, v503, v504, v505, v506, v507, v508, v509, v510, v511);
																	continue 'l118;
																} else {
																	(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v503, v504, v505, v506, v507, v508, v509, v510, v511);
																	break 'b88;
																}
															} else {
																(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v503, v504, v505, v506, v507, v508, v509, v510, v511);
																break 'b88;
															}
														} else {
															(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v503, v504, v505, v506, v507, v508, v509, v510, v511);
															break 'b88;
														}
													}
												} else {
													(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v420, v421, v422, v423, v424, v425, v426, v427, v428);
													break 'b88;
												}
											} else {
												(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v420, v421, v422, v423, v424, v425, v426, v427, v428);
												break 'b88;
											}
										} else {
											(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v420, v421, v422, v423, v424, v425, v426, v427, v428);
											break 'b88;
										}
									}
								}
								v470 = bic_r(v418, v144);
								v471 = any(&v470);
								if v471 {
									v615 = v419.wrapping_add(1u32);
									if v471 {
										if ((v615 < v157)) {
											(v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428) = (v470, v615, v461, v462, v463, v464, v465, v466, v467, v468, v469);
											continue 'l74;
										} else {
											(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v461, v462, v463, v464, v465, v466, v467, v469, v468);
											break 'b69;
										}
									} else {
										(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v461, v462, v463, v464, v465, v466, v467, v469, v468);
										break 'b69;
									}
								} else {
									(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v461, v462, v463, v464, v465, v466, v467, v469, v468);
									break 'b69;
								}
							}
						} else {
							(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b69;
						}
					} else {
						(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b69;
					}
				}
				v453 = bic_r(v145, v144);
				v454 = any(&v453);
				if v454 {
					'b93: {
						v624 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v444));
						v626 = add_r(v624, mul_r(splat(4u32 as u32), v445));
						v628 = add_r(v626, mul_r(splat(4u32 as u32), v446));
						v630 = add_r(v628, mul_r(splat(4u32 as u32), v447));
						v632 = add_r(v630, mul_r(splat(4u32 as u32), v448));
						v634 = add_r(v632, mul_r(splat(4u32 as u32), v449));
						v636 = add_r(v634, mul_r(splat(4u32 as u32), v450));
						if v454 {
							if ((0u32 < v157)) {
								(v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v453, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v451, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l102: loop {
									'b119: {
										v658 = 2560u32.wrapping_add(24u32.wrapping_mul(v640));
										v661 = (((base_on(&v639, (v156.wrapping_add(((v658 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v665 = (((base_on(&v639, (v156.wrapping_add(((v658.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v669 = (((base_on(&v639, (v156.wrapping_add(((v658.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v669 != 0u32)) {
											v707 = bsl_r(v639, add_r(v641, splat(1u32 as u32)), v641);
											v708 = ibf69c089c19b898a(cx, fp.wrapping_add(49152), v639, v96, v153, v640, 0u32);
											v709 = lo::<2, 4>(v708);
											v710 = ibf69c089c19b898a(cx, fp.wrapping_add(49152), v639, v96, v153, v640, 1u32);
											v711 = lo::<2, 4>(v710);
											v712 = ceq_r(v642, splat(0u32 as u32));
											v714 = orr_r(v712, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v709.0[r]), vreinterpretq_s32_u32(v643.0[r])))));
											v715 = ceq_r(v709, v643);
											v719 = orr_r(v714, and_r(v715, clt_r(v711, v644)));
											v720 = and_r(v639, v719);
											v721 = bsl_r(v720, v709, v643);
											v722 = bsl_r(v720, v711, v644);
											v723 = bsl_r(v720, splat(v669 as u32), v642);
											(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v707, v723, v721, v722, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
											break 'b119;
										} else {
											v725 = any(&v639);
											if v725 {
												v727 = ia9cdcd7d7eaffcb5(cx, fp.wrapping_add(49152), v639, v180, v640);
												if v725 {
													if ((0u32 < v665)) {
														(v730, v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743) = (v639, 0u32, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
														'l147: loop {
															'b174: {
																'b165: {
																	v744 = v661.wrapping_add(v731);
																	v749 = (((base_on(&v730, (v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v744)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v753 = (((base_on(&v730, (v156.wrapping_add(((v749.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v754 = v749.wrapping_add(48u32);
																	v755 = i2f101c090d7a5ba4(cx, fp.wrapping_add(49152), v730, v156, v749);
																	if v727 {
																		if ((v755 == 3u32)) {
																			(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743);
																			break 'b174;
																		} else {
																			break 'b165;
																		}
																	} else {
																		break 'b165;
																	}
																}
																v782 = any(&v730);
																if v782 {
																	v785 = (v749.wrapping_add(8u32) as u64);
																	v787 = (((v156.wrapping_add(v785) as u64)) as *const u32).read_unaligned();
																	(v790, v791, v792) = (v730, 0u32, splat(4294967295u32 as u32));
																	'l184: loop {
																		'b198: {
																			v793 = any(&v790);
																			if v793 {
																				'b201: {
																					v821 = (v791 < 8u32);
																					if v821 {
																						v825 = bsl_r(v790, ceq_r(v792, splat(4294967295u32 as u32)), splat(if v821 { u32::MAX } else { 0 }));
																						v828 = v825;
																						break 'b201;
																					} else {
																						v828 = splat(if v821 { u32::MAX } else { 0 });
																						break 'b201;
																					}
																				}
																				v829 = v828;
																				v830 = and_r(v790, v829);
																				v831 = any(&v830);
																				if v831 {
																					'b217: {
																						if ((v787 != 0u32)) {
																							v841 = (((v156.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v791))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v841 == v787)) {
																								v845 = bsl_r(v830, splat(v791 as u32), v792);
																								v848 = v845;
																								break 'b217;
																							} else {
																								v848 = v792;
																								break 'b217;
																							}
																						} else {
																							v848 = v792;
																							break 'b217;
																						}
																					}
																					v849 = bic_r(v830, v144);
																					v850 = any(&v849);
																					if v850 {
																						v852 = v791.wrapping_add(1u32);
																						(v790, v791, v792) = (v849, v852, v848);
																						continue 'l184;
																					} else {
																						v795 = v848;
																						break 'b198;
																					}
																				} else {
																					v795 = v792;
																					break 'b198;
																				}
																			} else {
																				v795 = v792;
																				break 'b198;
																			}
																		}
																		'b206: {
																			v796 = bic_r(v730, v144);
																			if any(&v796) { (((v156.wrapping_add(((v749.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v795)[last(&v796)] as u32)); }
																			v801 = ceq_r(v795, splat(4294967295u32 as u32));
																			v802 = (v755 == 0u32);
																			v804 = and_r(v801, splat(if v802 { u32::MAX } else { 0 }));
																			v805 = and_r(v796, v804);
																			v807 = bsl_r(v805, add_r(v732, splat(1u32 as u32)), v732);
																			v810 = v156.wrapping_add(((v749.wrapping_add(28u32) as u64)));
																			v811 = (((base_on(&v796, (v810 as u64)) as u64)) as *const u32).read_unaligned();
																			v813 = cgt_r(splat(v811 as u32), v733);
																			v814 = and_r(v796, v813);
																			v815 = (((base_on(&v814, (v810 as u64)) as u64)) as *const u32).read_unaligned();
																			v816 = bsl_r(v814, splat(v815 as u32), v733);
																			v817 = i970536bf45044709(cx, fp.wrapping_add(49152), v796, v156, v749);
																			v819 = bsl_r(v796, add_r(v734, splat(v817 as u32)), v734);
																			if v802 {
																				v856 = bsl_r(v796, add_r(v735, splat(1u32 as u32)), v735);
																				v858 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v735));
																				{ let i = words2(v858); stj_u32(v796, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v856, v736, v737, v738, v739, v740, v741, v742, v743);
																				break 'b206;
																			} else {
																				if ((v755 == 1u32)) {
																					v877 = bsl_r(v796, add_r(v736, splat(1u32 as u32)), v736);
																					v879 = add_r(v624, mul_r(splat(4u32 as u32), v736));
																					{ let i = words2(v879); stj_u32(v796, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v877, v737, v738, v739, v740, v741, v742, v743);
																					break 'b206;
																				} else {
																					'b223: {
																						v884 = (v755 == 2u32);
																						if v884 {
																							'b229: {
																								v886 = (fp as u64).wrapping_add(49152);
																								if any(&v796) { core::ptr::copy((v180 as u64) as *const u8, (v886 as u64) as *mut u8, 24); }
																								v888 = (((base_on(&v796, (v886 as u64)) as u64)) as *const u64).read_unaligned();
																								v892 = (((base_on(&v796, (v888.wrapping_add(((v754.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v893 = (((base_on(&v796, (v886 as u64)) as u64)) as *const u64).read_unaligned();
																								v895 = (((base_on(&v796, (v893.wrapping_add(v785) as u64)) as u64)) as *const u32).read_unaligned();
																								v896 = (v892 == v895);
																								if v896 {
																									v916 = splat(if v896 { u32::MAX } else { 0 });
																									break 'b229;
																								} else {
																									v906 = (((base_on(&v796, (v886 as u64)) as u64)) as *const u64).read_unaligned();
																									v910 = (((base_on(&v796, (v906.wrapping_add(((v754.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																									v913 = i453661539596c98c(cx, fp.wrapping_add(51712), v796, v886, v892, v895, ((((v910 & 255u32)) == 255u32)));
																									v914 = bsl_r(v796, splat(if v913 { u32::MAX } else { 0 }), splat(if v896 { u32::MAX } else { 0 }));
																									v916 = v914;
																									break 'b229;
																								}
																							}
																							v917 = bsl_r(v796, v916, splat(if v884 { u32::MAX } else { 0 }));
																							v899 = v917;
																							break 'b223;
																						} else {
																							v899 = splat(if v884 { u32::MAX } else { 0 });
																							break 'b223;
																						}
																					}
																					'b237: {
																						v900 = v899;
																						v901 = and_r(v796, v900);
																						v902 = bic_r(v796, v900);
																						v903 = any(&v901);
																						if v903 {
																							v920 = bsl_r(v901, add_r(v737, splat(1u32 as u32)), v737);
																							v922 = add_r(v626, mul_r(splat(4u32 as u32), v737));
																							{ let i = words2(v922); stj_u32(v901, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v928 = v920;
																							break 'b237;
																						} else {
																							v928 = v737;
																							break 'b237;
																						}
																					}
																					v929 = any(&v902);
																					if v929 {
																						if v884 {
																							v934 = bsl_r(v902, add_r(v738, splat(1u32 as u32)), v738);
																							v936 = add_r(v626, mul_r(splat(4u32 as u32), v738));
																							{ let i = words2(v936); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v934, v739, v740, v741, v742, v743);
																							break 'b206;
																						} else {
																							if ((v755 == 3u32)) {
																								v944 = bsl_r(v902, add_r(v739, splat(1u32 as u32)), v739);
																								v946 = add_r(v628, mul_r(splat(4u32 as u32), v739));
																								{ let i = words2(v946); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v944, v740, v741, v742, v743);
																								break 'b206;
																							} else {
																								if ((v755 == 4u32)) {
																									v954 = bsl_r(v902, add_r(v740, splat(1u32 as u32)), v740);
																									v956 = add_r(v630, mul_r(splat(4u32 as u32), v740));
																									{ let i = words2(v956); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v954, v741, v742, v743);
																									break 'b206;
																								} else {
																									if ((v755 == 5u32)) {
																										v964 = bsl_r(v902, add_r(v741, splat(1u32 as u32)), v741);
																										v966 = add_r(v632, mul_r(splat(4u32 as u32), v741));
																										{ let i = words2(v966); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v740, v964, v742, v743);
																										break 'b206;
																									} else {
																										if ((v755 == 6u32)) {
																											v974 = bsl_r(v902, add_r(v742, splat(1u32 as u32)), v742);
																											v976 = add_r(v634, mul_r(splat(4u32 as u32), v742));
																											{ let i = words2(v976); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v740, v741, v974, v743);
																											break 'b206;
																										} else {
																											v982 = bsl_r(v902, add_r(v743, splat(1u32 as u32)), v743);
																											v984 = add_r(v636, mul_r(splat(4u32 as u32), v743));
																											{ let i = words2(v984); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v740, v741, v742, v982);
																											break 'b206;
																										}
																									}
																								}
																							}
																						}
																					} else {
																						(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v740, v741, v742, v743);
																						break 'b206;
																					}
																				}
																			}
																		}
																		'b220: {
																			v874 = any(&v796);
																			if v874 {
																				if ((0u32 < v753)) {
																					(v989, v990) = (splat(v754 as u32), 0u32);
																					'l226: loop {
																						v991 = add_r(v989, splat(8u32 as u32));
																						v994 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v796, v991), 1);
																						v999 = bsl_r(v796, add_r(v989, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v994)))), v989);
																						if v874 {
																							v1009 = v990.wrapping_add(1u32);
																							if v874 {
																								if ((v1009 < v753)) {
																									(v989, v990) = (v999, v1009);
																									continue 'l226;
																								} else {
																									v1001 = v999;
																									break 'b220;
																								}
																							} else {
																								v1001 = v999;
																								break 'b220;
																							}
																						} else {
																							v1001 = v999;
																							break 'b220;
																						}
																					}
																				} else {
																					v1001 = splat(v754 as u32);
																					break 'b220;
																				}
																			} else {
																				v1001 = splat(v754 as u32);
																				break 'b220;
																			}
																		}
																		'b240: {
																			'b236: {
																				if ((v755 < 4u32)) {
																					if v727 {
																						break 'b240;
																					} else {
																						break 'b236;
																					}
																				} else {
																					break 'b236;
																				}
																			}
																			if ((v755 >= 4u32)) {
																				v1030 = ib4c7a34c0d1e5999(cx, fp.wrapping_add(49152), v796, v156, v749);
																				if v1030 {
																					break 'b240;
																				} else {
																					(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v807, v816, v819, v865, v866, v867, v868, v869, v870, v871, v872, v873);
																					break 'b174;
																				}
																			} else {
																				(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v807, v816, v819, v865, v866, v867, v868, v869, v870, v871, v872, v873);
																				break 'b174;
																			}
																		}
																		v1017 = add_r(v1001, splat(12u32 as u32));
																		v1019 = add64(splat64(v156 as u64), cat_w(v1017, R([vdupq_n_u32(0); 2])));
																		v1020 = ld_u32(base_on(&v796, 0u64.wrapping_add((v156 as u64))), ix_on(v796, v1017), 1);
																		{ let i = words2(v1017); stj_u32(v796, orr_r(v1020, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v807, v816, v819, v865, v866, v867, v868, v869, v870, v871, v872, v873);
																		break 'b174;
																	}
																} else {
																	(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743);
																	break 'b174;
																}
															}
															v774 = bic_r(v730, v144);
															v775 = any(&v774);
															if v775 {
																v1035 = v731.wrapping_add(1u32);
																if v775 {
																	if ((v1035 < v665)) {
																		(v730, v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743) = (v774, v1035, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773);
																		continue 'l147;
																	} else {
																		(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773);
																		break 'b119;
																	}
																} else {
																	(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773);
																	break 'b119;
																}
															} else {
																(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773);
																break 'b119;
															}
														}
													} else {
														(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
														break 'b119;
													}
												} else {
													(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
													break 'b119;
												}
											} else {
												(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
												break 'b119;
											}
										}
									}
									v703 = bic_r(v639, v144);
									v704 = any(&v703);
									if v704 {
										v1043 = v640.wrapping_add(1u32);
										if v704 {
											if ((v1043 < v157)) {
												(v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v703, v1043, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702);
												continue 'l102;
											} else {
												(v672, v673, v674, v675, v676, v677, v678) = (v687, v692, v691, v693, v688, v689, v690);
												break 'b93;
											}
										} else {
											(v672, v673, v674, v675, v676, v677, v678) = (v687, v692, v691, v693, v688, v689, v690);
											break 'b93;
										}
									} else {
										(v672, v673, v674, v675, v676, v677, v678) = (v687, v692, v691, v693, v688, v689, v690);
										break 'b93;
									}
								}
							} else {
								(v672, v673, v674, v675, v676, v677, v678) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b93;
							}
						} else {
							(v672, v673, v674, v675, v676, v677, v678) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b93;
						}
					}
					v679 = bic_r(v453, v144);
					v680 = any(&v679);
					if v680 {
						'b122: {
							v1051 = v156.wrapping_add(508u64);
							v1052 = i3470d0b890d6a1d4(cx, fp.wrapping_add(49152), v679, v156, v157, true, v180);
							(((v1051 as u64)) as *mut u32).write_unaligned((words2(v1052)[last(&v679)] as u32));
							(((v156.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v672)[last(&v679)] as u32));
							(((v156.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v673)[last(&v679)] as u32));
							(((v156.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v444)[last(&v679)] as u32));
							(((v160 as u64)) as *mut u32).write_unaligned(v161);
							(((v156.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words2(v445)[last(&v679)] as u32));
							(((v156.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words2(v624)[last(&v679)] as u32));
							(((v156.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words2(v446)[last(&v679)] as u32));
							(((v156.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words2(v626)[last(&v679)] as u32));
							(((v156.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words2(v447)[last(&v679)] as u32));
							(((v156.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words2(v628)[last(&v679)] as u32));
							(((v156.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v674)[last(&v679)] as u32));
							(((v156.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words2(v451)[last(&v679)] as u32));
							(((v156.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words2(v675)[last(&v679)] as u32));
							v1079 = v156.wrapping_add(576u64);
							(((v1079 as u64)) as *mut u32).write_unaligned((words2(add_r(v448, v449))[last(&v679)] as u32));
							(((v156.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words2(v630)[last(&v679)] as u32));
							v1084 = v156.wrapping_add(592u64);
							(((v1084 as u64)) as *mut u32).write_unaligned((words2(add_r(v450, v452))[last(&v679)] as u32));
							(((v156.wrapping_add(596u64) as u64)) as *mut u32).write_unaligned((words2(v634)[last(&v679)] as u32));
							v1090 = cne_r(v676, splat(0u32 as u32));
							v1091 = and_r(v679, v1090);
							v1092 = any(&v1091);
							if v1092 {
								(((v156.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v676)[last(&v1091)] as u32));
								(((v156.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words2(v677)[last(&v1091)] as i32));
								(((v156.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v678)[last(&v1091)] as u32));
								break 'b122;
							} else {
								break 'b122;
							}
						}
						v1103 = v121.wrapping_add(412u64);
						v1104 = (((v181 as u64)) as *const u32).read_unaligned();
						(((v1103 as u64)) as *mut u32).write_unaligned(v1104.wrapping_sub(320u32));
						v1108 = cne_r(v672, splat(0u32 as u32));
						v1109 = and_r(v679, v1108);
						v1110 = any(&v1109);
						if v1110 {
							(((v122 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v676))[last(&v1109)] as u32));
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

/// `ch_pv_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0eb6b78ee7f7a8a3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v18: u32;
	let mut v19: i64;
	let mut v21: i64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: u32;
	let mut v31: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v18 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a2 as u64)) as *const i64).read_unaligned();
		v21 = (((a2.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v23 = ceq_r(a3, splat(4294967294u32 as u32));
		v24 = and_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			v30 = (((a1.wrapping_add(((v18.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = (v30.count_ones() as u32);
			(v34, v35) = (v24, v31);
			break 'b3;
		} else {
			(v34, v35) = (v6, v9);
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = ie88e4af6db9b90c3(cx, fp.wrapping_add(10240), v36, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
				v41 = cne_r(v39, splat(4294967295u32 as u32));
				v42 = and_r(v36, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add_r(v39, splat(12u32 as u32));
					v51 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v42, v48), 1);
					v53 = bsl_r(v42, add_r(v51, splat(1u32 as u32)), splat(v35 as u32));
					v54 = orr_r(v34, v42);
					(v57, v58) = (v54, v53);
					break 'b9;
				} else {
					(v57, v58) = (v34, splat(v35 as u32));
					break 'b9;
				}
			}
			v59 = bic_r(v36, v57);
			v60 = any(&v59);
			if v60 {
				v62 = add64(a0, splat64(180u64 as u64));
				v63 = lda_u32(v62, v59);
				v64 = if4d246773a9775bb(cx, fp.wrapping_add(17920), v59, a0, v63, a3, splat(2u32 as u32));
				v65 = lda_u32(v62, v59);
				v66 = if4d246773a9775bb(cx, fp.wrapping_add(17920), v59, a0, v65, a3, splat(3u32 as u32));
				v67 = i4255e0027e80fe25(cx, fp.wrapping_add(10240), v59, a0, splat64(v19 as u64), splat64(v21 as u64), v64, v66);
				v68 = bsl_r(v59, v67, v58);
				v46 = v68;
				break 'b8;
			} else {
				v46 = v58;
				break 'b8;
			}
		} else {
			v46 = splat(v35 as u32);
			break 'b8;
		}
	}
	return v46;
}

/// `wave_head_clear`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0ecb0b89dd7c59ad(cx: Cx) {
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
	i3554b9f9b03bbbd5(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `seq_line`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0ed94adac95a29c5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		if v58 {
			v65 = sub_r(splat(v35 as u32), v63);
			v67 = clt_r(splat(4096u32 as u32), v65);
			v68 = bic_r(v2, v67);
			v69 = bsl_r(v68, v65, splat(4096u32 as u32));
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(v35 as u32);
			break 'b9;
		}
	}
	v73 = R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-7))));
	v79 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), v73), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v80 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v48; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a2; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v63; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v72; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v79; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0edadd52b1c73f77(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return add64(splat64(v18 as u64), cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0ee2e4efa75bd47e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i4a2f800bba0423f2(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 3u32);
		v15 = i027e24201ff6a4ea(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 4u32, a3.wrapping_shr(7u32 as u32));
		v20 = i9c5f41e028bc8e44(cx, fp.wrapping_add(4096), v3, a0, v15, (((a3 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32))).wrapping_mul(v13)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return ((v20 & v30));
}

/// `intern_made_scan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0efd77c353b0f3d9(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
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

/// `consolidate_digests_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f1cae6015af9c54(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v118: R<2>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	i10479d4debb85a5b(cx, fp.wrapping_add(46592), v6);
	v55 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ia215259217eebe44(cx, fp.wrapping_add(46592), v6, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i6506bd37c82c5674(cx, fp.wrapping_add(46592), v6, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = fla((fp as u64).wrapping_add(27904), 216);
			ia1e38f2d97e30a90(cx, fp.wrapping_add(46592), v6, v52, v66, v69, true);
			v124 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v128 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = fla((fp as u64).wrapping_add(34816), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v6, v52, v131);
			v133 = fla((fp as u64).wrapping_add(36864), 64);
			i22d96c7c8f2830dc(cx, fp.wrapping_add(46592), v6, v132, v128);
			v135 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(49664), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v6, v52, v138);
			v140 = fla((fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v6, v52, v142);
			v144 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v6, 64);
			v146 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32_o(add64(v146, splat64(4u64 as u64)), v6);
			v149 = fla((fp as u64).wrapping_add(42496), 104);
			i7a2857217a6edb70(cx, fp.wrapping_add(46592), v6, splat64(v143 as u64), v121, v148);
			v151 = fla((fp as u64).wrapping_add(60416), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(60416), &v6, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v6, 104);
			i66fd616297579cab(cx, fp.wrapping_add(46592), v6, v121, v129, v140, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `blooms_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f34bd395a4e6d7f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `consolidate_digests`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f3cd5b2f2592b3b(cx: Cx) {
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
	i0f1cae6015af9c54(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `sk_group_remove`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f3cea17af09b6e0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<2>, a7: u32, a8: u64) {
	let mut v8: R<2>;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v87: R<4>;
	let mut v90: R<2>;
	let mut v93: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v109: R<2>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v112: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v140: R<2>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: u64;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v180: R<2>;
	v8 = k;
	v30 = a4.wrapping_add(40u32);
	v34 = (((a3.wrapping_add(((v30.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((v34 == 0u32)) {
		return ;
	} else {
		v39 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		if ((v39 != 3u64)) {
			'b9: {
				v43 = ceq_r(a6, splat(0u32 as u32));
				v44 = and_r(v8, v43);
				v45 = any(&v44);
				if v45 {
					i6818d87b49238ba4(cx, fp.wrapping_add(9728), v44, a0, a1, a2, a3, a4, a5, 0u32, v34);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			return ;
		} else {
			'b10: {
				v47 = (((a0 as u64)) as *const u64).read_unaligned();
				if ((v47 < ((v34 as u64)))) {
					v56 = (v47 as u32);
					v59 = v56;
					break 'b10;
				} else {
					v59 = v34;
					break 'b10;
				}
			}
			(v61, v62) = (v8, a6);
			'l11: loop {
				'b16: {
					v63 = any(&v61);
					if v63 {
						v72 = clt_r(v62, splat(v59 as u32));
						v73 = and_r(v61, v72);
						v74 = any(&v73);
						if v74 {
							v77 = i46a82e6bbac143e5(cx, fp.wrapping_add(11264), v73, a3, splat(v30 as u32), v62, splat(1u32 as u32));
							v80 = if4d246773a9775bb(cx, fp.wrapping_add(9728), v73, a1, splat(a2 as u32), (lo::<2, 4>(v77)), splat(a5 as u32));
							v84 = i1c1e2874fff9787d(cx, fp.wrapping_add(10752), v73, 0u64, 0u32, v80);
							v85 = a0.wrapping_add(336u64);
							v87 = v84;
							v90 = lo::<2, 4>(and_r(shr64(v87, (8u64 as u32) % 64), splat64(255u64 as u64)));
							v93 = add64(splat64(v85 as u64), mul64(cat_w(v90, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v96 = eq64(and_r(v87, splat64(1u64 as u64)), splat64(0u64 as u64));
							v97 = bic_r(v73, v96);
							{ let a = at(0u64.wrapping_add((v85 as u64)), v90, 4); let xs = words2(sub_r(R([vdupq_n_u32(0); 2]), bsl_r(v97, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)))); let ys = [0; 8]; let b = bits(&v73); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v102 = a0.wrapping_add(51536u64);
							v104 = lo::<2, 4>(shr64(v87, (56u64 as u32) % 64));
							v106 = orr_r(shl64(v87, (8u64 as u32) % 64), splat64(128u64 as u64));
							(v109, v110, v111) = (v73, v106, splat(0u32 as u32));
							'l17: loop {
								'b25: {
									v112 = any(&v109);
									if v112 {
										v129 = eq64(and_r(v110, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
										v130 = and_r(v109, v129);
										v131 = any(&v130);
										if v131 {
											v135 = bsl_w(v130, shl64(v110, (1u64 as u32) % 64), v110);
											v137 = bsl_r(v130, add_r(v111, splat(1u32 as u32)), v111);
											(v109, v110, v111) = (v130, v135, v137);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v114 = add_r(v111, splat(1u32 as u32));
								v115 = mul_r(v104, splat(32u32 as u32));
								v117 = clt_r(v114, splat(32u32 as u32));
								v118 = bic_r(v73, v117);
								i296a4bfae7a24ff7(cx, fp.wrapping_add(9728), v73, add64(splat64(v102 as u64), mul64(cat_w(sub_r(add_r(v115, bsl_r(v118, splat(32u32 as u32), v114)), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))));
								if v74 {
									v140 = add_r(v62, splat(a7 as u32));
									(v61, v62) = (v73, v140);
									continue 'l11;
								} else {
									break 'b16;
								}
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				'b22: {
					v67 = ceq_r(a6, splat(0u32 as u32));
					v68 = and_r(v8, v67);
					v69 = any(&v68);
					if v69 {
						(((a0 as u64)) as *mut u64).write_unaligned(v47.wrapping_sub(((v59 as u64))));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				'b31: {
					if ((v59 != 0u32)) {
						(v154, v155) = (v8, a6);
						'l30: loop {
							v156 = any(&v154);
							if v156 {
								v159 = clt_r(v155, splat(256u32 as u32));
								v160 = and_r(v154, v159);
								v161 = any(&v160);
								if v161 {
									'b38: {
										v164 = a0.wrapping_add(80u64);
										v166 = add64(splat64(v164 as u64), cat_w(v155, R([vdupq_n_u32(0); 2])));
										v167 = ld_u8((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v160, v155), 1);
										v170 = cle_r(v167, splat(32u32 as u32));
										v171 = and_r(v160, v170);
										v172 = any(&v171);
										if v172 {
											v175 = ibd3972623797b50d(cx, fp.wrapping_add(9728), v171, a0, v155);
											{ let i = words2(v155); stj_u8(v171, v175, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b38;
										} else {
											break 'b38;
										}
									}
									if v161 {
										v180 = add_r(v155, splat(a7 as u32));
										(v154, v155) = (v160, v180);
										continue 'l30;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							} else {
								break 'b31;
							}
						}
					} else {
						break 'b31;
					}
				}
				return ;
			}
		}
	}
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f4d447993f6b133(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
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
								v142 = ib585c28f812cfd6b(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `cache_open_open_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f643fd1fb18bebd(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v15: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: bool;
	let mut v128: u64;
	let mut v129: bool;
	let mut v132: bool;
	let mut v135: u64;
	let mut v139: u32;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(21504), v15);
	v61 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = ia215259217eebe44(cx, fp.wrapping_add(21504), v15, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i6506bd37c82c5674(cx, fp.wrapping_add(21504), v15, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v15, v105);
			v107 = bic_r(v15, v106);
			v108 = any(&v107);
			if v108 {
				v111 = cne_r(v98, splat(0u32 as u32));
				v112 = and_r(v107, v111);
				v113 = orr_r(v106, v112);
				v114 = bic_r(v107, v113);
				v115 = any(&v114);
				if v115 {
					'b14: {
						v119 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v120 = if4d177b29973b08b(cx, fp.wrapping_add(21504), v114, v58, v119);
						v121 = (((v75 as u64)) as *const u64).read_unaligned();
						v122 = v120.wrapping_add(336u64);
						v123 = (((v122 as u64)) as *const u64).read_unaligned();
						v124 = (v123 == 0u64);
						if v124 {
							v128 = (((v120.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v129 = (v128 == v121);
							v132 = v129;
							break 'b14;
						} else {
							v132 = v124;
							break 'b14;
						}
					}
					'b17: {
						(((v120.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
						v135 = v120.wrapping_add(344u64);
						if v132 {
							v139 = 1u32;
							break 'b17;
						} else {
							v139 = 0u32;
							break 'b17;
						}
					}
					'b20: {
						(((v135 as u64)) as *mut u64).write_unaligned(((v139 as u64)));
						if ((!v132)) {
							(((v120.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					(((v122 as u64)) as *mut u64).write_unaligned(1u64);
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

/// `text_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0f88ce094599383f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v5: R<2>;
	let mut v11: R<2>;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: bool;
	let mut v28: u32;
	let mut v41: u32;
	let mut v32: u32;
	let mut v37: u8;
	let mut v38: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v108: u8;
	let mut v57: bool;
	let mut v135: u32;
	let mut v111: R<2>;
	let mut v112: u32;
	let mut v115: R<2>;
	let mut v116: u32;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v119: R<2>;
	let mut v120: u32;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: bool;
	let mut v113: bool;
	let mut v117: bool;
	let mut v125: bool;
	let mut v121: bool;
	let mut v129: bool;
	let mut v133: bool;
	let mut v143: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v159: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: u32;
	let mut v64: u32;
	let mut v166: u32;
	let mut v164: u32;
	let mut v65: u32;
	let mut v70: u8;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v77: bool;
	let mut v167: u32;
	let mut v87: u32;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: bool;
	'b3: {
		v5 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = ((((a0.wrapping_add(16u64) as u64)) as *const u8).read_unaligned() != 0);
		v28 = (((a1 as u64)) as *const u32).read_unaligned();
		if ((v28 >= v24)) {
			v41 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v32 = (((a1 as u64)) as *const u32).read_unaligned();
				(((a1 as u64)) as *mut u32).write_unaligned(v32.wrapping_add(1u32));
				v37 = (((v25.wrapping_add(((v32 as u64))) as u64)) as *const u8).read_unaligned();
				v38 = (v37 as u32);
				if ((!v27)) {
					break 'b6;
				} else {
					if ((v38 != 92u32)) {
						break 'b6;
					} else {
						v49 = (((a1 as u64)) as *const u32).read_unaligned();
						if ((v49 >= v24)) {
							v101 = i785d6566d5fa0da2(cx, fp.wrapping_add(2560), v5, 92u32, a2);
							v41 = v101;
							break 'b3;
						} else {
							'b32: {
								'b31: {
									'b29: {
										'b30: {
											'b28: {
												'b27: {
													v103 = (((a1 as u64)) as *const u32).read_unaligned();
													(((a1 as u64)) as *mut u32).write_unaligned(v103.wrapping_add(1u32));
													v108 = (((v25.wrapping_add(((v103 as u64))) as u64)) as *const u8).read_unaligned();
													match ((v108 as u32)) {
														34u32 => {
															v135 = i785d6566d5fa0da2(cx, fp.wrapping_add(2560), v5, 34u32, a2);
															(v111, v112) = (v11, v135);
															break 'b27;
														}
														92u32 => {
															(v111, v112) = (v5, v21);
															break 'b27;
														}
														110u32 => {
															(v115, v116) = (v5, v21);
															break 'b28;
														}
														114u32 => {
															(v123, v124) = (v5, v21);
															break 'b29;
														}
														116u32 => {
															(v119, v120) = (v5, v21);
															break 'b30;
														}
														117u32 => {
															(v127, v128) = (v5, v21);
															break 'b31;
														}
														_ => {
															(v131, v132) = (v5, v21);
															break 'b32;
														}
													}
												}
												v113 = any(&v111);
												if v113 {
													v143 = i785d6566d5fa0da2(cx, fp.wrapping_add(2560), v111, 92u32, a2);
													v144 = if any(&v111) { v143 } else { v112 };
													(v115, v116) = (v11, v144);
													break 'b28;
												} else {
													v41 = v112;
													break 'b3;
												}
											}
											v117 = any(&v115);
											if v117 {
												v147 = i785d6566d5fa0da2(cx, fp.wrapping_add(2560), v115, 10u32, a2);
												v148 = if any(&v115) { v147 } else { v116 };
												(v119, v120) = (v11, v148);
												break 'b30;
											} else {
												v41 = v116;
												break 'b3;
											}
										}
										v121 = any(&v119);
										if v121 {
											v151 = i785d6566d5fa0da2(cx, fp.wrapping_add(2560), v119, 9u32, a2);
											v152 = if any(&v119) { v151 } else { v120 };
											(v123, v124) = (v11, v152);
											break 'b29;
										} else {
											v41 = v120;
											break 'b3;
										}
									}
									v125 = any(&v123);
									if v125 {
										v155 = i785d6566d5fa0da2(cx, fp.wrapping_add(2560), v123, 13u32, a2);
										v156 = if any(&v123) { v155 } else { v124 };
										(v127, v128) = (v11, v156);
										break 'b31;
									} else {
										v41 = v124;
										break 'b3;
									}
								}
								v129 = any(&v127);
								if v129 {
									'b51: {
										v159 = i63f5cac03567e56f(cx, fp.wrapping_add(2560), v127, a0, a1);
										if ((v159 == 4294967295u32)) {
											v166 = 4294967295u32;
											break 'b51;
										} else {
											v164 = i785d6566d5fa0da2(cx, fp.wrapping_add(2560), v127, v159, a2);
											v166 = v164;
											break 'b51;
										}
									}
									v167 = if any(&v127) { v166 } else { v128 };
									(v131, v132) = (v11, v167);
									break 'b32;
								} else {
									v41 = v128;
									break 'b3;
								}
							}
							v133 = any(&v131);
							if v133 {
								v169 = (((a1 as u64)) as *const u32).read_unaligned();
								(((a1 as u64)) as *mut u32).write_unaligned(v169.wrapping_sub(1u32));
								v172 = i785d6566d5fa0da2(cx, fp.wrapping_add(2560), v131, 92u32, a2);
								v173 = if any(&v131) { v172 } else { v132 };
								v41 = v173;
								break 'b3;
							} else {
								v41 = v132;
								break 'b3;
							}
						}
					}
				}
			}
			'b13: {
				if ((v38 < 128u32)) {
					v55 = 1u32;
					break 'b13;
				} else {
					if ((v38 < 224u32)) {
						v55 = 2u32;
						break 'b13;
					} else {
						if ((v38 < 240u32)) {
							v55 = 3u32;
							break 'b13;
						} else {
							v55 = 4u32;
							break 'b13;
						}
					}
				}
			}
			'b33: {
				(((a2 as u64)) as *mut u32).write_unaligned(v38);
				v57 = (1u32 < v55);
				if v57 {
					v79 = (((a1 as u64)) as *const u32).read_unaligned();
					v80 = (v79 < v24);
					v83 = v80;
					break 'b33;
				} else {
					v83 = v57;
					break 'b33;
				}
			}
			if v83 {
				v64 = 1u32;
				'l50: loop {
					v65 = (((a1 as u64)) as *const u32).read_unaligned();
					(((a1 as u64)) as *mut u32).write_unaligned(v65.wrapping_add(1u32));
					v70 = (((v25.wrapping_add(((v65 as u64))) as u64)) as *const u8).read_unaligned();
					v71 = (v70 as u32);
					v73 = v71.wrapping_shl(8u32.wrapping_mul(v64) as u32);
					v74 = (((a2 as u64)) as *const u32).read_unaligned();
					(((a2 as u64)) as *mut u32).write_unaligned(((v74 | v73)));
					v77 = any(&v5);
					if v77 {
						v87 = v64.wrapping_add(1u32);
						if v77 {
							'b58: {
								v90 = (v87 < v55);
								if v90 {
									v93 = (((a1 as u64)) as *const u32).read_unaligned();
									v94 = (v93 < v24);
									v97 = v94;
									break 'b58;
								} else {
									v97 = v90;
									break 'b58;
								}
							}
							if v97 {
								v64 = v87;
								continue 'l50;
							} else {
								v41 = v55;
								break 'b3;
							}
						} else {
							v41 = v55;
							break 'b3;
						}
					} else {
						v41 = v55;
						break 'b3;
					}
				}
			} else {
				v41 = v55;
				break 'b3;
			}
		}
	}
	return v41;
}

