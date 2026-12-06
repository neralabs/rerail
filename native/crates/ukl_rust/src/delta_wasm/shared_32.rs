//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5c3420359e5c1d80(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(49152), v32);
	v99 = (fp as u64).wrapping_add(66048);
	core::ptr::copy((v99 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	core::ptr::copy((v97 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	v102 = ic2c17aa8155b9af3(cx, fp.wrapping_add(49152), v32, a27);
	if ((v102 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v106 = ib9bd12cf59c960a7(cx, fp.wrapping_add(49152), v32, v102);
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
					i102fc6711a2d6a7c(cx, fp.wrapping_add(49152), v145, v96, v113);
					v150 = (fp as u64).wrapping_add(64000);
					core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 216);
					v153 = (((v148.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v155 = (((v110.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v156 = if4efe24dd03617c6(cx, fp.wrapping_add(49152), v145, v96, v155);
					v157 = i97ff22b2ae30e519(cx, fp.wrapping_add(49152), v145, v96, v113);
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
												v223 = i1b29bb8c80bf4452(cx, fp.wrapping_add(49152), v145, v156, v206);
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
					i0d019b111b989588(cx, fp.wrapping_add(49152), v145, v156, v157, v159, v186);
					v189 = (fp as u64).wrapping_add(52224);
					core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 24);
					core::ptr::copy((v187 as u64) as *const u8, (v180 as u64) as *mut u8, 24);
					ifd754b66968ce8ab(cx, fp.wrapping_add(49152), v145, v180);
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
										v274 = ie2fa22dbc377713c(cx, fp.wrapping_add(49152), v145, v180, v263, v273, true);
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
										v319 = i004b911f2661eecf(cx, fp.wrapping_add(49152), v316, v180, v290);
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
										v352 = i42041288673d84c3(cx, fp.wrapping_add(49152), v349, v180, v290);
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
					ifd754b66968ce8ab(cx, fp.wrapping_add(49152), v145, v180);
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
											v476 = i1a09a4233aae3ef5(cx, fp.wrapping_add(49152), v418, v180, v419);
											if v474 {
												if ((0u32 < v437)) {
													(v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (v418, 0u32, v420, v421, v422, v423, v424, v425, v426, v427, v428);
													'l118: loop {
														'b142: {
															'b136: {
																v495 = (((base_on(&v479, (v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v433.wrapping_add(v480))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v496 = i29570e5f5e70ae7a(cx, fp.wrapping_add(49152), v479, v156, v495);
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
																				v601 = ie2fa22dbc377713c(cx, fp.wrapping_add(51712), v479, v571, v578, v583, ((((v598 & 255u32)) == 255u32)));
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
											v708 = i901a19da726b1650(cx, fp.wrapping_add(49152), v639, v96, v153, v640, 0u32);
											v709 = lo::<2, 4>(v708);
											v710 = i901a19da726b1650(cx, fp.wrapping_add(49152), v639, v96, v153, v640, 1u32);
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
												v727 = i1a09a4233aae3ef5(cx, fp.wrapping_add(49152), v639, v180, v640);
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
																	v755 = i29570e5f5e70ae7a(cx, fp.wrapping_add(49152), v730, v156, v749);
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
																			v817 = i59ea1f512f47d581(cx, fp.wrapping_add(49152), v796, v156, v749);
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
																									v913 = ie2fa22dbc377713c(cx, fp.wrapping_add(51712), v796, v886, v892, v895, ((((v910 & 255u32)) == 255u32)));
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
																				v1030 = ide903a289dca9d9c(cx, fp.wrapping_add(49152), v796, v156, v749);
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
							v1052 = i302dfd022c09f912(cx, fp.wrapping_add(49152), v679, v156, v157, true, v180);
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

/// `wv_key_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5c3b4bfe48d37fc7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v27: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v31: R<2>;
	let mut v55: u32;
	'b4: {
		v1 = k;
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v18 = eor_r(splat(2654435769u32 as u32), a0);
			(v24, v25, v26) = (v1, 0u32, v18);
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v34 = clt_r(splat(v25 as u32), a2);
						v35 = and_r(v24, v34);
						v36 = any(&v35);
						if v36 {
							v42 = lda_u64(add64(a1, splat64((((v25 as u64)).wrapping_mul(8u64)) as u64)), v35);
							v43 = v42;
							v47 = bsl_r(v35, mul_r(eor_r(v26, (lo::<2, 4>(v43))), splat(2246822519u32 as u32)), v26);
							v52 = bsl_r(v35, mul_r(eor_r(v47, (lo::<2, 4>(shr64(v43, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v26);
							if v36 {
								v55 = v25.wrapping_add(1u32);
								(v24, v25, v26) = (v35, v55, v52);
								continue 'l3;
							} else {
								v29 = v52;
								break 'b9;
							}
						} else {
							v29 = v26;
							break 'b9;
						}
					} else {
						v29 = v26;
						break 'b9;
					}
				}
				v31 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v22 = v31;
				break 'b4;
			}
		} else {
			v20 = i1a758070ffd1bc7b(cx, fp.wrapping_add(0), v1, a0, v12, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `own_live`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5c957a2400b3ccbc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v14: i32;
	let mut v15: bool;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: bool;
	let mut v25: R<2>;
	let mut v30: R<4>;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v14 = 0i32;
		v15 = false;
		v16 = 0u32;
		v18 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v19 = ife3790fe9ee25741(cx, fp.wrapping_add(15360), v3, a3, a4);
		if ((!v19)) {
			v25 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b6: {
				if ((v18 == 4294967295u32)) {
					v30 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v28 = i5057326aec86a72b(cx, fp.wrapping_add(18944), v3, a3, a4, v18);
					v30 = v28;
					break 'b6;
				}
			}
			(v32, v33, v34, v35, v36) = (v3, splat(a1 as u32), splat(v16 as u32), splat(if v15 { u32::MAX } else { 0 }), v10);
			'l7: loop {
				'b12: {
					v37 = any(&v32);
					if v37 {
						v43 = cne_r(v33, splat(a2 as u32));
						v44 = and_r(v32, v43);
						v45 = any(&v44);
						if v45 {
							'b15: {
								v48 = fla((fp as u64).wrapping_add(9472), 80);
								v49 = fla((fp as u64).wrapping_add(12032), 80);
								i7f2369e7e182d623(cx, fp.wrapping_add(15360), v44, a0, v33);
								v51 = fla((fp as u64).wrapping_add(24064), 80);
								cpyb((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(24064), &v44, 80);
								cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(12032), &v44, 80);
								v55 = ld_u32(((fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v56 = bsl_r(v44, v55, v34);
								v57 = fla((fp as u64).wrapping_add(15360), 80);
								cpyb((fp as u64).wrapping_add(15360), (fp as u64).wrapping_add(9472), &v44, 80);
								v59 = fla((fp as u64).wrapping_add(15424), 80);
								v60 = cne_r(ld_u8(((fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
								v61 = v60;
								v62 = and_r(v44, v61);
								v63 = bic_r(v44, v61);
								v64 = any(&v62);
								if v64 {
									v67 = i9ebbf4ca3a8000bc(cx, fp.wrapping_add(21504), v62, v57, splat64(a3 as u64), splat(a4 as u32));
									v69 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v67.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v72 = v69;
									break 'b15;
								} else {
									v72 = splat(v14 as u32);
									break 'b15;
								}
							}
							'b18: {
								v73 = any(&v63);
								if v73 {
									v75 = ifb0fc3ed2df0ec50(cx, fp.wrapping_add(21504), v63, v57, v30, splat(a4 as u32));
									v77 = bsl_r(v63, and_r(v75, splat(1)), v72);
									v80 = v77;
									break 'b18;
								} else {
									v80 = v72;
									break 'b18;
								}
							}
							v82 = cne_r(v80, R([vdupq_n_u32(0); 2]));
							v83 = and_r(v44, v82);
							v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v35);
							v85 = orr_r(v36, v83);
							v86 = bic_r(v44, v85);
							v87 = bsl_r(v86, v56, v33);
							(v32, v33, v34, v35, v36) = (v86, v87, v56, v84, v85);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v39 = bic_r(v3, v36);
				v40 = bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v35);
				v25 = v40;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5c999d6b607d53af(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i0b7d7cc9055754ec(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ie561ebdb4bbbec62(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `ukl_tg_sum`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5c9a47e6c6b75ac0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v37: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v38: u32;
	let mut v55: R<2>;
	'b3: {
		v0 = k;
		v9 = and_r(a1, splat(7));
		v10 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v11 = a2.checked_div(8u32).unwrap_or(0);
		if ((v11 <= 1u32)) {
			v14 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
			v22 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v18 = ceq_r(v9, splat(0u32 as u32));
				v19 = and_r(v0, v18);
				v20 = any(&v19);
				if v20 {
					stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v10, 4, v19, splat(v16 as u32));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v32, v33, v34) = (v0, v9, splat(0u32 as u32));
			'l7: loop {
				'b12: {
					v35 = any(&v32);
					if v35 {
						v42 = clt_r(v33, splat(v11 as u32));
						v43 = and_r(v32, v42);
						v44 = any(&v43);
						if v44 {
							v50 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v43, v33), 4);
							v52 = bsl_r(v43, add_r(v34, v50), v34);
							if v44 {
								v55 = add_r(v33, splat(8u32 as u32));
								(v32, v33, v34) = (v43, v55, v52);
								continue 'l7;
							} else {
								v37 = v52;
								break 'b12;
							}
						} else {
							v37 = v34;
							break 'b12;
						}
					} else {
						v37 = v34;
						break 'b12;
					}
				}
				v38 = { let v = words2(v37); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v22 = v38;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5cd4a97a7b35ed7d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v77: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		i6be6210647bbee44(cx, fp.wrapping_add(27648), v3, a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(47616);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v3, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(27648), v3, v23, v19);
		v26 = (fp as u64).wrapping_add(30720);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v30 = (((v24.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v3, a0, v31);
		v33 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v46 < v44)) {
					v53 = v44;
					break 'b6;
				} else {
					v53 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v54 = (fp as u64).wrapping_add(25600);
				i0d769dca0f5a0c12(cx, fp.wrapping_add(27648), v3, v12);
				v56 = (fp as u64).wrapping_add(37376);
				core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 20);
				v58 = (((v54 as u64)) as *const u32).read_unaligned();
				v59 = (fp as u64).wrapping_add(26368);
				i0d769dca0f5a0c12(cx, fp.wrapping_add(27648), v3, v12);
				core::ptr::copy((v56 as u64) as *const u8, (v59 as u64) as *mut u8, 20);
				v63 = (((v59.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v64 = v58.wrapping_add(v63);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v66 = (((v33 as u64)) as *const u64).read_unaligned();
				v68 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v69 = v64.wrapping_mul(v68);
				v71 = (((v30.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v71 < v69)) {
					v76 = v69;
					break 'b9;
				} else {
					v76 = 0u32;
					break 'b9;
				}
			}
			v77 = v53.wrapping_add(v76);
			v49 = v77;
			break 'b3;
		}
	}
	return v49;
}

/// `ch_pv_rel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5cdf36077074f414(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v13: i64;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v18 = (l64(a0)[first(&v0) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = (l64(a1)[first(&v0) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v0, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a2)[first(&v0) & 7] as u64);
		v29 = eq64(a2, splat64(v27 as u64));
		v30 = bic_r(v0, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			'b6: {
				v35 = ceq_r(a3, splat(4294967294u32 as u32));
				v36 = and_r(v0, v35);
				v37 = any(&v36);
				if v37 {
					v44 = lda_u32(add64(a2, splat64(24u64 as u64)), v36);
					v46 = lda_u32(add64(a2, splat64(32u64 as u64)), v36);
					v50 = lda_u32_o(add64(a1, cat_w(add_r(v46, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v36);
					v52 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v44.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v56 = cat_w(orr_r(v52, add_r(mul_r(splat(4u32 as u32), v50), splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					(v59, v60) = (v36, v56);
					break 'b6;
				} else {
					(v59, v60) = (v5, splat64(v13 as u64));
					break 'b6;
				}
			}
			v61 = bic_r(v0, v59);
			v62 = any(&v61);
			if v62 {
				'b11: {
					v64 = ifcc654aa81e33eb1(cx, fp.wrapping_add(10240), v61, a0, a1, a2, a3);
					v66 = cne_r(v64, splat(4294967295u32 as u32));
					v67 = and_r(v61, v66);
					v68 = any(&v67);
					if v68 {
						v72 = lda_u32(add64(a2, splat64(24u64 as u64)), v67);
						v76 = lda_u32_o(add64(a1, cat_w(add_r(v64, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v67);
						v78 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v72.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v83 = bsl_w(v67, cat_w(orr_r(v78, add_r(mul_r(splat(4u32 as u32), v76), splat(0u32 as u32))), R([vdupq_n_u32(0); 2])), v60);
						v84 = orr_r(v59, v67);
						(v87, v88) = (v84, v83);
						break 'b11;
					} else {
						(v87, v88) = (v59, v60);
						break 'b11;
					}
				}
				v89 = bic_r(v61, v87);
				v90 = any(&v89);
				if v90 {
					v93 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v89);
					v94 = idd9f8fe4a68cb271(cx, fp.wrapping_add(10240), v89, a0, v93, a3, splat(5u32 as u32));
					v95 = bsl_w(v89, v94, v88);
					v41 = v95;
					break 'b5;
				} else {
					v41 = v88;
					break 'b5;
				}
			} else {
				v41 = v60;
				break 'b5;
			}
		} else {
			v39 = ideb525d6ef2e9d2e(cx, fp.wrapping_add(0), v0, v18, v22, v27, a3);
			v41 = v39;
			break 'b5;
		}
	}
	return v41;
}

/// `extra_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d62608699e14b66(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v42: u8;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: u32;
	let mut v56: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (0u32, a1, v5, v11);
			'l3: loop {
				'b9: {
					v21 = 64u32.wrapping_add(v16.wrapping_mul(16u32));
					v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v24 == 32u32)) {
						v35 = v17.wrapping_sub(1u32);
						if ((v17 == 0u32)) {
							v42 = (((a0.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u8).read_unaligned();
							v43 = (v42 as u32);
							v44 = orr_r(v18, v1);
							(v47, v48, v49) = (v44, v35, v43);
							break 'b9;
						} else {
							(v47, v48, v49) = (v18, v35, v19);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v18, v17, v19);
						break 'b9;
					}
				}
				v50 = bic_r(v1, v47);
				v51 = any(&v50);
				if v51 {
					v53 = v16.wrapping_add(1u32);
					if v51 {
						v56 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v53 < v56)) {
							(v16, v17, v18, v19) = (v53, v48, v47, v49);
							continue 'l3;
						} else {
							(v27, v28, v29) = (v47, v48, v49);
							break 'b4;
						}
					} else {
						(v27, v28, v29) = (v47, v48, v49);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v47, v48, v49);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v5, a1, v11);
			break 'b4;
		}
	}
	v30 = bic_r(v1, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `consolidate_enckeys`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d781e4e5aa5edf4(cx: Cx) {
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
	iefee8e7d3ffc0028(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d7ef773789b6efb(cx: Cx) {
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
	i8a5a300a4cb60d64(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d912b3b5a161b22(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v4: R<2>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v24: u64;
	let mut v22: bool;
	let mut v38: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v44: bool;
	let mut v57: u64;
	let mut v62: u32;
	let mut v69: u32;
	'b3: {
		v4 = k;
		v13 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v13 {
			v24 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v22 = (v15 < 32u32);
				if v22 {
					v38 = v15;
					break 'b6;
				} else {
					v38 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v38)) {
				(v26, v27) = (1u32, 0u64);
				'l9: loop {
					'b12: {
						v28 = (v17 as u64);
						v29 = (v26 as u64);
						v33 = v28.wrapping_mul(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
						if ((v33 >= v19)) {
							v43 = v27;
							break 'b12;
						} else {
							'b17: {
								v49 = v19.wrapping_sub(v33).wrapping_sub(1u64).wrapping_mul(64u64);
								v51 = v49.checked_div(((v15 as u64))).unwrap_or(0);
								v52 = 1u64.wrapping_shl(v29 as u32);
								if ((v52 < v51)) {
									v57 = v52;
									break 'b17;
								} else {
									v57 = v51;
									break 'b17;
								}
							}
							if ((v57 > v27)) {
								v43 = v57;
								break 'b12;
							} else {
								v43 = v27;
								break 'b12;
							}
						}
					}
					v44 = any(&v4);
					if v44 {
						v62 = v26.wrapping_add(1u32);
						if v44 {
							'b24: {
								if v22 {
									v69 = v15;
									break 'b24;
								} else {
									v69 = 32u32;
									break 'b24;
								}
							}
							if ((v62 < v69)) {
								(v26, v27) = (v62, v43);
								continue 'l9;
							} else {
								v24 = v43;
								break 'b3;
							}
						} else {
							v24 = v43;
							break 'b3;
						}
					} else {
						v24 = v43;
						break 'b3;
					}
				}
			} else {
				v24 = 0u64;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5dc0c9f91439b121(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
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
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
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
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `ch_fn_swap`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5dcb568ff50bb9a6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<2>;
	v0 = k;
	v13 = lda_u32_o(add64(a0, cat_w(add_r(add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	return cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `wave_map_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5de5acd90d160d21(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v57, v63);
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
								v140 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v57, v85, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `k0_nodes`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5e3d2e655c609172(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = if4efe24dd03617c6(cx, fp.wrapping_add(6656), v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `rr_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5e6f0f51d27a7344(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = (((v7 as u64)) as *const u64).read_unaligned();
		v9 = a0.wrapping_add(40u64);
		v10 = (((v7 as u64)) as *const u64).read_unaligned();
		v11 = iabeeb9750079e0a2(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
		v12 = (((v7 as u64)) as *const u64).read_unaligned();
		v13 = (((v7 as u64)) as *const u64).read_unaligned();
		v14 = iabeeb9750079e0a2(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
		if ((v11 < v14)) {
			v19 = v11;
			break 'b3;
		} else {
			v19 = 4294967295u32;
			break 'b3;
		}
	}
	return v19;
}

/// `packed_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5eb932f3acbcf609(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i0568499b76b750e6(cx, fp.wrapping_add(2560), v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = if4fb50f6951425a0(cx, fp.wrapping_add(2560), v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i0568499b76b750e6(cx, fp.wrapping_add(2560), v35, a0, splat(0u32 as u32));
				v39 = if4fb50f6951425a0(cx, fp.wrapping_add(2560), v35, v38, a1);
				v41 = ia1bc33b1419068fc(cx, fp.wrapping_add(2560), v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = ia1bc33b1419068fc(cx, fp.wrapping_add(2560), v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 2]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<2, 4>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<2, 4>(cat_w(v43, R([vdupq_n_u32(0); 2]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = i50f5f394b2086183(cx, fp.wrapping_add(0), v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `probe_built`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5f2c04ba2f99aec8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: u64) -> R<4> {
	let mut v2: R<2>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: R<4>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v32: R<4>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v42: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v92: R<2>;
	'b3: {
		v2 = k;
		v94 = fla((fp as u64).wrapping_add(0), 4);
		v95 = (fp as u64).wrapping_add(0);
		v96 = a4.wrapping_sub(v95);
		v97 = add64(v94, splat64(v96 as u64));
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v15 = 0u32;
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v18 = ceq_r(a3, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i382d290c03f12dec(cx, fp.wrapping_add(12800), v19, a0, a1, a2, a3);
			(v25, v26) = (v19, v22);
			break 'b3;
		} else {
			(v25, v26) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v27 = bic_r(v2, v25);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39) = (v27, a1, splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v40 = any(&v34);
					if v40 {
						v45 = cne_r(v35, splat(4294967295u32 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((fp as u64).wrapping_add(7168), 80);
								v51 = fla((fp as u64).wrapping_add(9728), 80);
								v52 = (l64(a0)[first(&v46) & 7] as u64);
								v54 = eq64(a0, splat64(v52 as u64));
								v55 = bic_r(v46, v54);
								v56 = any(&v55);
								if v56 {
									i6c2bb3ea4d06efc4(cx, fp.wrapping_add(12800), v46, a0, v35);
									v60 = fla((fp as u64).wrapping_add(21504), 80);
									cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								} else {
									i7f2369e7e182d623(cx, fp.wrapping_add(12800), v46, v52, v35);
									v64 = fla((fp as u64).wrapping_add(21504), 80);
									cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(9728), &v46, 80);
								v69 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v71 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v73 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v74 = bsl_r(v46, v69, v36);
								v75 = bsl_r(v46, v71, v37);
								v76 = bsl_r(v46, v73, v38);
								v78 = bsl_w(v46, add64(v39, splat64(1u64 as u64)), v39);
								v79 = i708b0a467affd861(cx, fp.wrapping_add(12800), v46, v50, a2, a3);
								v81 = ceq_r(v79, R([vdupq_n_u32(0); 2]));
								v82 = and_r(v46, v81);
								v83 = any(&v82);
								if v83 {
									v86 = cat_w(sub_r(v75, v74), R([vdupq_n_u32(0); 2]));
									v87 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
									{ let v: R<4> = add64(v87, v86); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v82, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v82, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v92 = bic_r(v46, v25);
							(v34, v35, v36, v37, v38, v39) = (v92, v76, v74, v75, v76, v78);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_w(v27, v39, v26);
				v32 = v42;
				break 'b7;
			}
		} else {
			v32 = v26;
			break 'b7;
		}
	}
	return v32;
}

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5f2d9cd61cc04ce5(cx: Cx) {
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
	if003c9776be2486f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

