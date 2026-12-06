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
pub(super) unsafe fn i4a1a6dabb45ae9c6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v69: bool;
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
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v134: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: u64;
	let mut v156: u64;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v174: u32;
	let mut v175: R<1>;
	let mut v177: u32;
	let mut v180: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v212: R<1>;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v204: u32;
	let mut v208: u32;
	let mut v209: bool;
	let mut v215: u64;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: u32;
	let mut v240: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v224: bool;
	let mut v225: R<1>;
	let mut v228: u32;
	let mut v256: u32;
	let mut v261: u32;
	let mut v265: u32;
	let mut v266: R<1>;
	let mut v267: u32;
	let mut v268: bool;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v289: u32;
	let mut v290: R<1>;
	let mut v273: u32;
	let mut v292: u32;
	let mut v296: u32;
	let mut v297: bool;
	let mut v281: u32;
	let mut v309: u32;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v337: u32;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v339: u32;
	let mut v343: u32;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v318: bool;
	let mut v368: R<1>;
	let mut v369: u32;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v323: u64;
	let mut v324: u32;
	let mut v379: u32;
	let mut v382: u32;
	let mut v386: u32;
	let mut v390: u32;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v565: R<1>;
	let mut v329: u32;
	let mut v360: u32;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v418: bool;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v420: bool;
	let mut v568: R<1>;
	let mut v569: u32;
	let mut v570: R<1>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v552: u32;
	let mut v588: u32;
	let mut v591: u32;
	let mut v595: u32;
	let mut v599: u32;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: bool;
	let mut v423: R<1>;
	let mut v424: u32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v638: R<1>;
	let mut v639: u64;
	let mut v641: u32;
	let mut v642: u64;
	let mut v644: u64;
	let mut v646: i64;
	let mut v647: R<2>;
	let mut v649: i32;
	let mut v651: u32;
	let mut v654: i64;
	let mut v655: R<2>;
	let mut v657: u32;
	let mut v658: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v617: R<1>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v671: bool;
	let mut v438: u32;
	let mut v442: u32;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v673: bool;
	let mut v1070: u64;
	let mut v1072: u32;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v450: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v1023: u32;
	let mut v457: R<1>;
	let mut v462: u32;
	let mut v676: R<1>;
	let mut v677: u32;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v465: R<1>;
	let mut v469: R<1>;
	let mut v467: R<1>;
	let mut v689: u32;
	let mut v694: u32;
	let mut v698: u32;
	let mut v699: u32;
	let mut v703: u32;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v470: R<1>;
	let mut v711: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v718: R<1>;
	let mut v723: u32;
	let mut v520: u32;
	let mut v524: u32;
	let mut v525: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v734: R<1>;
	let mut v737: R<1>;
	let mut v726: R<1>;
	let mut v730: R<1>;
	let mut v728: R<1>;
	let mut v539: R<1>;
	let mut v536: bool;
	let mut v537: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v544: u32;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: bool;
	let mut v731: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v542: R<1>;
	let mut v746: u64;
	let mut v747: u32;
	let mut v762: R<1>;
	let mut v763: u32;
	let mut v764: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v765: bool;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v794: bool;
	let mut v767: R<1>;
	let mut v1015: u32;
	let mut v798: R<1>;
	let mut v801: R<1>;
	let mut v768: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v779: R<1>;
	let mut v782: u64;
	let mut v783: u32;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: u32;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: bool;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v837: R<1>;
	let mut v838: bool;
	let mut v814: u32;
	let mut v821: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v818: R<1>;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v855: R<1>;
	let mut v857: R<1>;
	let mut v863: R<1>;
	let mut v852: bool;
	let mut v825: u32;
	let mut v864: bool;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: bool;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: u32;
	let mut v971: R<1>;
	let mut v875: u32;
	let mut v876: u32;
	let mut v877: bool;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v959: R<1>;
	let mut v962: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: bool;
	let mut v1007: R<1>;
	let mut v1009: R<2>;
	let mut v1010: R<1>;
	let mut v891: R<1>;
	let mut v888: bool;
	let mut v889: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v979: R<1>;
	let mut v980: u32;
	let mut v981: u32;
	let mut v982: bool;
	let mut v983: R<1>;
	let mut v986: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v894: R<1>;
	let mut v897: R<1>;
	let mut v899: R<1>;
	let mut v905: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v990: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: bool;
	let mut v906: bool;
	let mut v999: u32;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: bool;
	let mut v914: R<1>;
	let mut v916: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v926: R<1>;
	let mut v928: R<1>;
	v28 = k;
	v58 = 0u32;
	v69 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (fp as u64).wrapping_add(7936);
	v95 = (fp as u64).wrapping_add(13568);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(45568), v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = i9fe067fbecc18c0b(cx, fp.wrapping_add(45568), v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v104 = i3e2f36f8174a147d(cx, fp.wrapping_add(45568), v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v120 = v119.wrapping_add(360u64);
			v121 = (((v120 as u64)) as *const u32).read_unaligned();
			v122 = (v121 != 0u32);
			if v122 {
				v129 = v122;
				break 'b5;
			} else {
				v126 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v127 = (v126 != 0u32);
				v129 = v127;
				break 'b5;
			}
		}
		if v129 {
			return ;
		} else {
			v134 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(8u32) as u32), a28);
			v139 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v141 = cge_r(v134, splat(v139 as u32));
			v142 = and_r(v28, v141);
			v143 = bic_r(v28, v142);
			v144 = any(&v143);
			if v144 {
				v147 = cne_r(v134, splat(0u32 as u32));
				v148 = and_r(v143, v147);
				v149 = orr_r(v142, v148);
				v150 = bic_r(v143, v149);
				v151 = any(&v150);
				if v151 {
					'b16: {
						v154 = (fp as u64).wrapping_add(26624);
						i3558042997d5e4a2(cx, fp.wrapping_add(45568), v150, v94, v111);
						v156 = (fp as u64).wrapping_add(59904);
						core::ptr::copy((v156 as u64) as *const u8, (v154 as u64) as *mut u8, 208);
						v159 = (((v154.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
						v161 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v162 = i66e97e4abdc83e73(cx, fp.wrapping_add(45568), v150, v94, v161);
						v163 = ic557a4edd1777be7(cx, fp.wrapping_add(45568), v150, v94, v111);
						v165 = (((v162.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v162.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v162.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v170 = v162.wrapping_add(504u64);
						v171 = (((v170 as u64)) as *const u32).read_unaligned();
						if v151 {
							if ((0u32 < v163)) {
								(v174, v175) = (0u32, splat(v58 as u32));
								'l17: loop {
									'b27: {
										v177 = 1200u32.wrapping_add(16u32.wrapping_mul(v174));
										v180 = (((v162.wrapping_add(((v177 as u64))) as u64)) as *const u32).read_unaligned();
										v184 = (((v162.wrapping_add(((v177.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v188 = (((v162.wrapping_add(((v177.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v188 == 0u32)) {
											if ((v184 > 0u32)) {
												v204 = (((v162.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v180)) as u64))) as u64)) as *const u32).read_unaligned();
												v208 = (((v162.wrapping_add(((v204.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												v209 = (v208 != 0u32);
												if v209 {
													v224 = i10243b5ab601bd3c(cx, fp.wrapping_add(45568), v150, v162, v204);
													v225 = bsl_r(v150, splat(if v224 { u32::MAX } else { 0 }), splat(if v209 { u32::MAX } else { 0 }));
													v212 = v225;
													break 'b27;
												} else {
													v212 = splat(if v209 { u32::MAX } else { 0 });
													break 'b27;
												}
											} else {
												v212 = splat(if false { u32::MAX } else { 0 });
												break 'b27;
											}
										} else {
											v212 = splat(if false { u32::MAX } else { 0 });
											break 'b27;
										}
									}
									v215 = v162.wrapping_add(((v177.wrapping_add(8u32) as u64)));
									v216 = v212;
									v217 = and_r(v150, v216);
									v218 = bic_r(v150, v216);
									v220 = bsl_r(v218, splat(0u32 as u32), bsl_r(v217, splat(1u32 as u32), v175));
									v221 = (words1(v220)[first(&v150) & 7] as u32);
									(((v215 as u64)) as *mut u32).write_unaligned(v221);
									if v151 {
										v228 = v174.wrapping_add(1u32);
										if v151 {
											if ((v228 < v163)) {
												(v174, v175) = (v228, v220);
												continue 'l17;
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
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					'b24: {
						if v151 {
							if ((0u32 < v163)) {
								(v236, v237, v238) = (0u32, splat(v58 as u32), splat(if v69 { u32::MAX } else { 0 }));
								'l28: loop {
									'b44: {
										v240 = 1200u32.wrapping_add(16u32.wrapping_mul(v236));
										v243 = v162.wrapping_add(((v240.wrapping_add(8u32) as u64)));
										v244 = (((v243 as u64)) as *const u32).read_unaligned();
										if ((((v244 & 1u32)) != 0u32)) {
											v256 = (((v162.wrapping_add(((v240 as u64))) as u64)) as *const u32).read_unaligned();
											v261 = (((v162.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v256)) as u64))) as u64)) as *const u32).read_unaligned();
											v265 = (((v162.wrapping_add(((v261.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v266 = bsl_r(v150, splat(v265 as u32), v237);
											v267 = v265;
											v268 = i8a52d519bcdda83d(cx, fp.wrapping_add(47616), v150, v162, v163, v169, v267, v267);
											v269 = bsl_r(v150, splat(if v268 { u32::MAX } else { 0 }), v238);
											v270 = v268;
											if v270 {
												v273 = (((v243 as u64)) as *const u32).read_unaligned();
												(((v243 as u64)) as *mut u32).write_unaligned(((v273 | 2u32)));
												(v278, v279) = (v266, v269);
												break 'b44;
											} else {
												(v278, v279) = (v266, v269);
												break 'b44;
											}
										} else {
											(v278, v279) = (v237, v238);
											break 'b44;
										}
									}
									if v151 {
										v281 = v236.wrapping_add(1u32);
										if v151 {
											if ((v281 < v163)) {
												(v236, v237, v238) = (v281, v278, v279);
												continue 'l28;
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
					'b39: {
						if v151 {
							if ((0u32 < v163)) {
								(v289, v290) = (0u32, splat(if v69 { u32::MAX } else { 0 }));
								'l45: loop {
									'b59: {
										v292 = 1200u32.wrapping_add(16u32.wrapping_mul(v289));
										v296 = (((v162.wrapping_add(((v292.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v297 = (v296 == 0u32);
										if v297 {
											v309 = (((v162.wrapping_add(((v292.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											v311 = bsl_r(v150, splat(if ((v309 > 0u32)) { u32::MAX } else { 0 }), splat(if v297 { u32::MAX } else { 0 }));
											v314 = v311;
											break 'b59;
										} else {
											v314 = splat(if v297 { u32::MAX } else { 0 });
											break 'b59;
										}
									}
									'b74: {
										v315 = bsl_r(v150, v314, v290);
										v316 = (words1(v315)[first(&v150) & 7] != 0);
										if v316 {
											v318 = iaca873790a7d988a(cx, fp.wrapping_add(45568), v150, v162, v163, v169, v289);
											if v318 {
												v323 = v162.wrapping_add(((v292.wrapping_add(8u32) as u64)));
												v324 = (((v323 as u64)) as *const u32).read_unaligned();
												(((v323 as u64)) as *mut u32).write_unaligned(((v324 | 8u32)));
												break 'b74;
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									}
									if v151 {
										v329 = v289.wrapping_add(1u32);
										if v151 {
											if ((v329 < v163)) {
												(v289, v290) = (v329, v315);
												continue 'l45;
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								}
							} else {
								break 'b39;
							}
						} else {
							break 'b39;
						}
					}
					'b56: {
						if v151 {
							if ((0u32 < v163)) {
								v337 = 0u32;
								'l60: loop {
									'b75: {
										v339 = 1200u32.wrapping_add(16u32.wrapping_mul(v337));
										v343 = (((v162.wrapping_add(((v339.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((((v343 & 8u32)) != 0u32)) {
											(((v162.wrapping_add(((v339.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
											break 'b75;
										} else {
											break 'b75;
										}
									}
									if v151 {
										v360 = v337.wrapping_add(1u32);
										if v151 {
											if ((v360 < v163)) {
												v337 = v360;
												continue 'l60;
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
						} else {
							break 'b56;
						}
					}
					'b71: {
						if v151 {
							if ((0u32 < v163)) {
								(v368, v369, v370, v371, v372, v373, v374, v375, v376, v377) = (v150, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l76: loop {
									'b91: {
										v379 = 1200u32.wrapping_add(16u32.wrapping_mul(v369));
										v382 = (((base_on(&v368, (v162.wrapping_add(((v379 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v386 = (((base_on(&v368, (v162.wrapping_add(((v379.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v390 = (((base_on(&v368, (v162.wrapping_add(((v379.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v390 != 0u32)) {
											(v406, v407, v408, v409, v410, v411, v412, v413) = (v370, v371, v372, v373, v374, v375, v376, v377);
											break 'b91;
										} else {
											v418 = any(&v368);
											if v418 {
												v420 = i5b8f37344912b344(cx, fp.wrapping_add(45568), v368, v162, v163, v169, v369);
												if v418 {
													if ((0u32 < v386)) {
														(v423, v424, v425, v426, v427, v428, v429, v430, v431, v432) = (v368, 0u32, v370, v371, v372, v373, v374, v375, v376, v377);
														'l118: loop {
															'b131: {
																v438 = (((base_on(&v423, (v162.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v382.wrapping_add(v424))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v442 = (((base_on(&v423, (v162.wrapping_add(((v438.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																if ((v442 == 0u32)) {
																	v450 = bsl_r(v423, splat(0u32 as u32), v425);
																	(v454, v455) = (v450, v426);
																	break 'b131;
																} else {
																	if ((v442 == 2u32)) {
																		v457 = bsl_r(v423, splat(3u32 as u32), v425);
																		(v454, v455) = (v457, v426);
																		break 'b131;
																	} else {
																		'b146: {
																			v462 = (((base_on(&v423, (v162.wrapping_add(((v438.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			if ((v462 == 4294967295u32)) {
																				v465 = bsl_r(v423, splat(1u32 as u32), v426);
																				v469 = v465;
																				break 'b146;
																			} else {
																				v467 = bsl_r(v423, splat(2u32 as u32), v426);
																				v469 = v467;
																				break 'b146;
																			}
																		}
																		v470 = bsl_r(v423, v469, v425);
																		(v454, v455) = (v470, v469);
																		break 'b131;
																	}
																}
															}
															'b145: {
																if v420 {
																	v473 = bsl_r(v423, ceq_r(v454, splat(3u32 as u32)), splat(if v420 { u32::MAX } else { 0 }));
																	v476 = v473;
																	break 'b145;
																} else {
																	v476 = splat(if v420 { u32::MAX } else { 0 });
																	break 'b145;
																}
															}
															'b156: {
																v477 = v476;
																v478 = and_r(v423, v477);
																v479 = bic_r(v423, v478);
																v480 = bic_r(v479, v149);
																v481 = any(&v480);
																if v481 {
																	'b163: {
																		v484 = ceq_r(v454, splat(0u32 as u32));
																		v485 = and_r(v480, v484);
																		v486 = bic_r(v480, v484);
																		v488 = bsl_r(v485, add_r(v427, splat(1u32 as u32)), v427);
																		v490 = ceq_r(v454, splat(1u32 as u32));
																		v491 = and_r(v486, v490);
																		v492 = bic_r(v486, v490);
																		v494 = bsl_r(v491, add_r(v428, splat(1u32 as u32)), v428);
																		v495 = ceq_r(v454, splat(2u32 as u32));
																		v496 = v495;
																		v497 = and_r(v492, v496);
																		v498 = bic_r(v492, v496);
																		v500 = bsl_r(v497, add_r(v429, splat(1u32 as u32)), v429);
																		v502 = bsl_r(v498, add_r(v430, splat(1u32 as u32)), v430);
																		v503 = and_r(v480, v496);
																		v504 = any(&v503);
																		if v504 {
																			'b168: {
																				v520 = (((v162.wrapping_add(((v438.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v524 = (((v162.wrapping_add(((v438.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v525 = (v520 == v524);
																				if v525 {
																					v539 = splat(if v525 { u32::MAX } else { 0 });
																					break 'b168;
																				} else {
																					v536 = i8a52d519bcdda83d(cx, fp.wrapping_add(47616), v503, v162, v163, v169, v520, v524);
																					v537 = bsl_r(v503, splat(if v536 { u32::MAX } else { 0 }), splat(if v525 { u32::MAX } else { 0 }));
																					v539 = v537;
																					break 'b168;
																				}
																			}
																			v540 = bsl_r(v503, v539, v431);
																			v541 = (words1(v540)[first(&v503) & 7] != 0);
																			v542 = bsl_r(v503, splat(if v541 { u32::MAX } else { 0 }), v495);
																			(v528, v529) = (v542, v540);
																			break 'b163;
																		} else {
																			(v528, v529) = (v495, v431);
																			break 'b163;
																		}
																	}
																	v530 = v528;
																	v531 = and_r(v480, v530);
																	v533 = bsl_r(v531, add_r(v432, splat(1u32 as u32)), v432);
																	(v507, v508, v509, v510, v511, v512) = (v488, v494, v500, v502, v529, v533);
																	break 'b156;
																} else {
																	(v507, v508, v509, v510, v511, v512) = (v427, v428, v429, v430, v431, v432);
																	break 'b156;
																}
															}
															v513 = bic_r(v423, v149);
															v514 = any(&v513);
															if v514 {
																v544 = v424.wrapping_add(1u32);
																if v514 {
																	if ((v544 < v386)) {
																		(v423, v424, v425, v426, v427, v428, v429, v430, v431, v432) = (v513, v544, v454, v455, v507, v508, v509, v510, v511, v512);
																		continue 'l118;
																	} else {
																		(v406, v407, v408, v409, v410, v411, v412, v413) = (v454, v455, v507, v508, v509, v510, v511, v512);
																		break 'b91;
																	}
																} else {
																	(v406, v407, v408, v409, v410, v411, v412, v413) = (v454, v455, v507, v508, v509, v510, v511, v512);
																	break 'b91;
																}
															} else {
																(v406, v407, v408, v409, v410, v411, v412, v413) = (v454, v455, v507, v508, v509, v510, v511, v512);
																break 'b91;
															}
														}
													} else {
														(v406, v407, v408, v409, v410, v411, v412, v413) = (v370, v371, v372, v373, v374, v375, v376, v377);
														break 'b91;
													}
												} else {
													(v406, v407, v408, v409, v410, v411, v412, v413) = (v370, v371, v372, v373, v374, v375, v376, v377);
													break 'b91;
												}
											} else {
												(v406, v407, v408, v409, v410, v411, v412, v413) = (v370, v371, v372, v373, v374, v375, v376, v377);
												break 'b91;
											}
										}
									}
									v414 = bic_r(v368, v149);
									v415 = any(&v414);
									if v415 {
										v552 = v369.wrapping_add(1u32);
										if v415 {
											if ((v552 < v163)) {
												(v368, v369, v370, v371, v372, v373, v374, v375, v376, v377) = (v414, v552, v406, v407, v408, v409, v410, v411, v412, v413);
												continue 'l76;
											} else {
												(v393, v394, v395, v396, v397) = (v408, v409, v410, v413, v411);
												break 'b71;
											}
										} else {
											(v393, v394, v395, v396, v397) = (v408, v409, v410, v413, v411);
											break 'b71;
										}
									} else {
										(v393, v394, v395, v396, v397) = (v408, v409, v410, v413, v411);
										break 'b71;
									}
								}
							} else {
								(v393, v394, v395, v396, v397) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								break 'b71;
							}
						} else {
							(v393, v394, v395, v396, v397) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b71;
						}
					}
					v398 = bic_r(v150, v149);
					v399 = any(&v398);
					if v399 {
						'b96: {
							v561 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v393));
							v563 = add_r(v561, mul_r(splat(4u32 as u32), v394));
							v565 = add_r(v563, mul_r(splat(4u32 as u32), v395));
							if v399 {
								if ((0u32 < v163)) {
									(v568, v569, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586) = (v398, 0u32, splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }), splat(0u32 as u32), v396, splat(0u32 as u32), splat(0u32 as u32));
									'l105: loop {
										'b119: {
											v588 = 1200u32.wrapping_add(16u32.wrapping_mul(v569));
											v591 = (((base_on(&v568, (v162.wrapping_add(((v588 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v595 = (((base_on(&v568, (v162.wrapping_add(((v588.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v599 = (((base_on(&v568, (v162.wrapping_add(((v588.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											if ((v599 != 0u32)) {
												v638 = bsl_r(v568, add_r(v570, splat(1u32 as u32)), v570);
												v639 = (fp as u64).wrapping_add(45568);
												if any(&v568) { core::ptr::copy((v94 as u64) as *const u8, (v639 as u64) as *mut u8, 176); }
												v641 = i83f5696f5512985e(cx, fp.wrapping_add(55296), v568, v639, v159, v569);
												v642 = (fp as u64).wrapping_add(51968);
												i54b53900a77b4d42(cx, fp.wrapping_add(55296), v568, v639, v641);
												v644 = (fp as u64).wrapping_add(64000);
												if any(&v568) { core::ptr::copy((v644 as u64) as *const u8, (v642 as u64) as *mut u8, 80); }
												v646 = ie816c66ead7c6b3f(cx, fp.wrapping_add(55296), v568, v642, v569, 0u32);
												v647 = bsl_w(v568, splat64(v646 as u64), v571);
												v649 = (words1((lo::<1, 2>(v647)))[first(&v568) & 7] as i32);
												if any(&v568) { core::ptr::copy((v94 as u64) as *const u8, (v639 as u64) as *mut u8, 176); }
												v651 = i83f5696f5512985e(cx, fp.wrapping_add(55296), v568, v639, v159, v569);
												i54b53900a77b4d42(cx, fp.wrapping_add(55296), v568, v639, v651);
												if any(&v568) { core::ptr::copy((v644 as u64) as *const u8, (v642 as u64) as *mut u8, 80); }
												v654 = ie816c66ead7c6b3f(cx, fp.wrapping_add(55296), v568, v642, v569, 1u32);
												v655 = bsl_w(v568, splat64(v654 as u64), v572);
												v657 = (words1((lo::<1, 2>(v655)))[first(&v568) & 7] as u32);
												v658 = ceq_r(v573, splat(0u32 as u32));
												v660 = orr_r(v658, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v649 as u32).0[r]), vreinterpretq_s32_u32(v574.0[r])))));
												v661 = ceq_r(splat(v649 as u32), v574);
												v665 = orr_r(v660, and_r(v661, clt_r(splat(v657 as u32), v575)));
												v666 = and_r(v568, v665);
												v667 = bsl_r(v666, splat(v649 as u32), v574);
												v668 = bsl_r(v666, splat(v657 as u32), v575);
												v669 = bsl_r(v666, splat(v599 as u32), v573);
												(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v638, v647, v655, v669, v667, v668, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
												break 'b119;
											} else {
												v671 = any(&v568);
												if v671 {
													v673 = i5b8f37344912b344(cx, fp.wrapping_add(45568), v568, v162, v163, v169, v569);
													if v671 {
														if ((0u32 < v595)) {
															(v676, v677, v678, v679, v680, v681, v682, v683, v684, v685, v686, v687, v688) = (v568, 0u32, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
															'l144: loop {
																'b151: {
																	v689 = v591.wrapping_add(v677);
																	v694 = (((base_on(&v676, (v162.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v689)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v698 = (((base_on(&v676, (v162.wrapping_add(((v694.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v699 = v694.wrapping_add(48u32);
																	v703 = (((base_on(&v676, (v162.wrapping_add(((v694.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	if ((v703 == 0u32)) {
																		v711 = bsl_r(v676, splat(0u32 as u32), v678);
																		(v715, v716) = (v711, v679);
																		break 'b151;
																	} else {
																		if ((v703 == 2u32)) {
																			v718 = bsl_r(v676, splat(3u32 as u32), v678);
																			(v715, v716) = (v718, v679);
																			break 'b151;
																		} else {
																			'b167: {
																				v723 = (((base_on(&v676, (v162.wrapping_add(((v694.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				if ((v723 == 4294967295u32)) {
																					v726 = bsl_r(v676, splat(1u32 as u32), v679);
																					v730 = v726;
																					break 'b167;
																				} else {
																					v728 = bsl_r(v676, splat(2u32 as u32), v679);
																					v730 = v728;
																					break 'b167;
																				}
																			}
																			v731 = bsl_r(v676, v730, v678);
																			(v715, v716) = (v731, v730);
																			break 'b151;
																		}
																	}
																}
																'b166: {
																	if v673 {
																		v734 = bsl_r(v676, ceq_r(v715, splat(3u32 as u32)), splat(if v673 { u32::MAX } else { 0 }));
																		v737 = v734;
																		break 'b166;
																	} else {
																		v737 = splat(if v673 { u32::MAX } else { 0 });
																		break 'b166;
																	}
																}
																'b176: {
																	v738 = v737;
																	v739 = and_r(v676, v738);
																	v740 = bic_r(v676, v739);
																	v741 = bic_r(v740, v149);
																	v742 = any(&v741);
																	if v742 {
																		v746 = v162.wrapping_add(((v694.wrapping_add(8u32) as u64)));
																		v747 = (((v746 as u64)) as *const u32).read_unaligned();
																		(v762, v763, v764) = (v741, 0u32, splat(4294967295u32 as u32));
																		'l175: loop {
																			'b183: {
																				v765 = any(&v762);
																				if v765 {
																					'b186: {
																						v794 = (v763 < 8u32);
																						if v794 {
																							v798 = bsl_r(v762, ceq_r(v764, splat(4294967295u32 as u32)), splat(if v794 { u32::MAX } else { 0 }));
																							v801 = v798;
																							break 'b186;
																						} else {
																							v801 = splat(if v794 { u32::MAX } else { 0 });
																							break 'b186;
																						}
																					}
																					v802 = v801;
																					v803 = and_r(v762, v802);
																					v804 = any(&v803);
																					if v804 {
																						'b200: {
																							if ((v747 != 0u32)) {
																								v814 = (((v162.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v763))) as u64))) as u64)) as *const u32).read_unaligned();
																								if ((v814 == v747)) {
																									v818 = bsl_r(v803, splat(v763 as u32), v764);
																									v821 = v818;
																									break 'b200;
																								} else {
																									v821 = v764;
																									break 'b200;
																								}
																							} else {
																								v821 = v764;
																								break 'b200;
																							}
																						}
																						v822 = bic_r(v803, v149);
																						v823 = any(&v822);
																						if v823 {
																							v825 = v763.wrapping_add(1u32);
																							(v762, v763, v764) = (v822, v825, v821);
																							continue 'l175;
																						} else {
																							v767 = v821;
																							break 'b183;
																						}
																					} else {
																						v767 = v764;
																						break 'b183;
																					}
																				} else {
																					v767 = v764;
																					break 'b183;
																				}
																			}
																			'b193: {
																				v768 = bic_r(v741, v149);
																				if any(&v768) { (((v162.wrapping_add(((v694.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v767)[last(&v768)] as u32)); }
																				v773 = ceq_r(v767, splat(4294967295u32 as u32));
																				v774 = ceq_r(v715, splat(0u32 as u32));
																				v776 = and_r(v773, v774);
																				v777 = and_r(v768, v776);
																				v779 = bsl_r(v777, add_r(v680, splat(1u32 as u32)), v680);
																				v782 = v162.wrapping_add(((v694.wrapping_add(28u32) as u64)));
																				v783 = (((base_on(&v768, (v782 as u64)) as u64)) as *const u32).read_unaligned();
																				v785 = cgt_r(splat(v783 as u32), v681);
																				v786 = and_r(v768, v785);
																				v787 = (((base_on(&v786, (v782 as u64)) as u64)) as *const u32).read_unaligned();
																				v788 = bsl_r(v786, splat(v787 as u32), v681);
																				v789 = v774;
																				v790 = and_r(v768, v789);
																				v791 = bic_r(v768, v789);
																				v792 = any(&v790);
																				if v792 {
																					v829 = bsl_r(v790, add_r(v682, splat(1u32 as u32)), v682);
																					v831 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v682));
																					{ let i = words1(v831); stj_u32(v790, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v837 = v829;
																					break 'b193;
																				} else {
																					v837 = v682;
																					break 'b193;
																				}
																			}
																			'b203: {
																				v838 = any(&v791);
																				if v838 {
																					'b206: {
																						v841 = ceq_r(v715, splat(1u32 as u32));
																						v842 = and_r(v791, v841);
																						v843 = bic_r(v791, v841);
																						v844 = any(&v842);
																						if v844 {
																							v855 = bsl_r(v842, add_r(v683, splat(1u32 as u32)), v683);
																							v857 = add_r(v561, mul_r(splat(4u32 as u32), v683));
																							{ let i = words1(v857); stj_u32(v842, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v863 = v855;
																							break 'b206;
																						} else {
																							v863 = v683;
																							break 'b206;
																						}
																					}
																					v864 = any(&v843);
																					if v864 {
																						'b221: {
																							v866 = ceq_r(v715, splat(2u32 as u32));
																							v867 = v866;
																							v868 = and_r(v843, v867);
																							v869 = any(&v868);
																							if v869 {
																								'b224: {
																									v875 = (((v162.wrapping_add(((v699.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																									v876 = (((v746 as u64)) as *const u32).read_unaligned();
																									v877 = (v875 == v876);
																									if v877 {
																										v891 = splat(if v877 { u32::MAX } else { 0 });
																										break 'b224;
																									} else {
																										v888 = i8a52d519bcdda83d(cx, fp.wrapping_add(47616), v868, v162, v163, v169, v875, v876);
																										v889 = bsl_r(v868, splat(if v888 { u32::MAX } else { 0 }), splat(if v877 { u32::MAX } else { 0 }));
																										v891 = v889;
																										break 'b224;
																									}
																								}
																								v892 = bsl_r(v868, v891, v684);
																								v893 = (words1(v892)[first(&v868) & 7] != 0);
																								v894 = bsl_r(v868, splat(if v893 { u32::MAX } else { 0 }), v866);
																								(v880, v881) = (v894, v892);
																								break 'b221;
																							} else {
																								(v880, v881) = (v866, v684);
																								break 'b221;
																							}
																						}
																						'b228: {
																							v882 = v880;
																							v883 = and_r(v843, v882);
																							v884 = bic_r(v843, v882);
																							v885 = any(&v883);
																							if v885 {
																								v897 = bsl_r(v883, add_r(v685, splat(1u32 as u32)), v685);
																								v899 = add_r(v563, mul_r(splat(4u32 as u32), v685));
																								{ let i = words1(v899); stj_u32(v883, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v905 = v897;
																								break 'b228;
																							} else {
																								v905 = v685;
																								break 'b228;
																							}
																						}
																						v906 = any(&v884);
																						if v906 {
																							'b239: {
																								v908 = and_r(v884, v867);
																								v909 = bic_r(v884, v867);
																								v910 = any(&v908);
																								if v910 {
																									v914 = bsl_r(v908, add_r(v686, splat(1u32 as u32)), v686);
																									v916 = add_r(v563, mul_r(splat(4u32 as u32), v686));
																									{ let i = words1(v916); stj_u32(v908, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									v922 = v914;
																									break 'b239;
																								} else {
																									v922 = v686;
																									break 'b239;
																								}
																							}
																							v923 = any(&v909);
																							if v923 {
																								v926 = bsl_r(v909, add_r(v687, splat(1u32 as u32)), v687);
																								v928 = add_r(v565, mul_r(splat(4u32 as u32), v687));
																								{ let i = words1(v928); stj_u32(v909, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v847, v848, v849, v850, v851) = (v863, v881, v905, v922, v926);
																								break 'b203;
																							} else {
																								(v847, v848, v849, v850, v851) = (v863, v881, v905, v922, v687);
																								break 'b203;
																							}
																						} else {
																							(v847, v848, v849, v850, v851) = (v863, v881, v905, v686, v687);
																							break 'b203;
																						}
																					} else {
																						(v847, v848, v849, v850, v851) = (v863, v684, v685, v686, v687);
																						break 'b203;
																					}
																				} else {
																					(v847, v848, v849, v850, v851) = (v683, v684, v685, v686, v687);
																					break 'b203;
																				}
																			}
																			'b213: {
																				v852 = any(&v768);
																				if v852 {
																					if ((0u32 < v698)) {
																						(v934, v935, v936, v937) = (v768, splat(v699 as u32), v688, 0u32);
																						'l216: loop {
																							'b227: {
																								v940 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v935), 1);
																								v941 = add_r(v935, splat(4u32 as u32));
																								v944 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v941), 1);
																								v945 = add_r(v935, splat(8u32 as u32));
																								v948 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v945), 1);
																								v949 = add_r(v935, splat(12u32 as u32));
																								v952 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v949), 1);
																								v953 = add_r(v935, splat(28u32 as u32));
																								v956 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v953), 1);
																								v957 = cne_r(v940, splat(5u32 as u32));
																								v959 = and_r(v957, cne_r(v940, splat(7u32 as u32)));
																								v962 = and_r(v959, ceq_r(and_r(v952, splat(255u32 as u32)), splat(255u32 as u32)));
																								v964 = and_r(v962, cne_r(v956, splat(0u32 as u32)));
																								v965 = v964;
																								v966 = and_r(v934, v965);
																								v967 = any(&v966);
																								if v967 {
																									v979 = orr_r(v948, R(core::array::from_fn(|r| vshlq_u32(v956.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																									v980 = (words1(v944)[first(&v966) & 7] as u32);
																									v981 = (words1(v979)[first(&v966) & 7] as u32);
																									v982 = i09c83c17cbab2c44(cx, fp.wrapping_add(45568), v966, v162, v165, v167, v980, v981);
																									v983 = bsl_r(v966, splat(if v982 { u32::MAX } else { 0 }), v964);
																									v986 = v983;
																									break 'b227;
																								} else {
																									v986 = v964;
																									break 'b227;
																								}
																							}
																							v987 = v986;
																							v988 = and_r(v934, v987);
																							v990 = bsl_r(v988, add_r(v936, splat(1u32 as u32)), v936);
																							v995 = bsl_r(v934, add_r(v935, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v948)))), v935);
																							v996 = bic_r(v934, v149);
																							v997 = any(&v996);
																							if v997 {
																								v999 = v937.wrapping_add(1u32);
																								if v997 {
																									if ((v999 < v698)) {
																										(v934, v935, v936, v937) = (v996, v995, v990, v999);
																										continue 'l216;
																									} else {
																										(v969, v970) = (v995, v990);
																										break 'b213;
																									}
																								} else {
																									(v969, v970) = (v995, v990);
																									break 'b213;
																								}
																							} else {
																								(v969, v970) = (v995, v990);
																								break 'b213;
																							}
																						}
																					} else {
																						(v969, v970) = (splat(v699 as u32), v688);
																						break 'b213;
																					}
																				} else {
																					(v969, v970) = (splat(v699 as u32), v688);
																					break 'b213;
																				}
																			}
																			v971 = bic_r(v768, v149);
																			if v673 {
																				v1007 = add_r(v969, splat(12u32 as u32));
																				v1009 = add64(splat64(v162 as u64), cat_w(v1007, R([vdupq_n_u32(0); 1])));
																				v1010 = ld_u32(base_on(&v971, 0u64.wrapping_add((v162 as u64))), ix_on(v971, v1007), 1);
																				{ let i = words1(v1007); stj_u32(v971, orr_r(v1010, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v750, v751, v752, v753, v754, v755, v756, v757, v758) = (v779, v788, v837, v847, v848, v849, v850, v851, v970);
																				break 'b176;
																			} else {
																				(v750, v751, v752, v753, v754, v755, v756, v757, v758) = (v779, v788, v837, v847, v848, v849, v850, v851, v970);
																				break 'b176;
																			}
																		}
																	} else {
																		(v750, v751, v752, v753, v754, v755, v756, v757, v758) = (v680, v681, v682, v683, v684, v685, v686, v687, v688);
																		break 'b176;
																	}
																}
																v759 = bic_r(v676, v149);
																v760 = any(&v759);
																if v760 {
																	v1015 = v677.wrapping_add(1u32);
																	if v760 {
																		if ((v1015 < v595)) {
																			(v676, v677, v678, v679, v680, v681, v682, v683, v684, v685, v686, v687, v688) = (v759, v1015, v715, v716, v750, v751, v752, v753, v754, v755, v756, v757, v758);
																			continue 'l144;
																		} else {
																			(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v715, v716, v750, v751, v752, v753, v754, v755, v756, v757, v758);
																			break 'b119;
																		}
																	} else {
																		(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v715, v716, v750, v751, v752, v753, v754, v755, v756, v757, v758);
																		break 'b119;
																	}
																} else {
																	(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v715, v716, v750, v751, v752, v753, v754, v755, v756, v757, v758);
																	break 'b119;
																}
															}
														} else {
															(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
															break 'b119;
														}
													} else {
														(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
														break 'b119;
													}
												} else {
													(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
													break 'b119;
												}
											}
										}
										v634 = bic_r(v568, v149);
										v635 = any(&v634);
										if v635 {
											v1023 = v569.wrapping_add(1u32);
											if v635 {
												if ((v1023 < v163)) {
													(v568, v569, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586) = (v634, v1023, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
													continue 'l105;
												} else {
													(v602, v603, v604, v605, v606, v607, v608) = (v633, v617, v626, v625, v620, v621, v622);
													break 'b96;
												}
											} else {
												(v602, v603, v604, v605, v606, v607, v608) = (v633, v617, v626, v625, v620, v621, v622);
												break 'b96;
											}
										} else {
											(v602, v603, v604, v605, v606, v607, v608) = (v633, v617, v626, v625, v620, v621, v622);
											break 'b96;
										}
									}
								} else {
									(v602, v603, v604, v605, v606, v607, v608) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
									break 'b96;
								}
							} else {
								(v602, v603, v604, v605, v606, v607, v608) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b96;
							}
						}
						v609 = bic_r(v398, v149);
						v610 = any(&v609);
						if v610 {
							'b122: {
								(((v162.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v602)[last(&v609)] as u32));
								(((v162.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v603)[last(&v609)] as u32));
								(((v162.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v604)[last(&v609)] as u32));
								(((v162.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v393)[last(&v609)] as u32));
								(((v170 as u64)) as *mut u32).write_unaligned(v171);
								(((v162.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v394)[last(&v609)] as u32));
								(((v162.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v561)[last(&v609)] as u32));
								(((v162.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v395)[last(&v609)] as u32));
								(((v162.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v563)[last(&v609)] as u32));
								(((v162.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v397)[last(&v609)] as u32));
								(((v162.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v565)[last(&v609)] as u32));
								(((v162.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v605)[last(&v609)] as u32));
								(((v162.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v396)[last(&v609)] as u32));
								v1057 = cne_r(v606, splat(0u32 as u32));
								v1058 = and_r(v609, v1057);
								v1059 = any(&v1058);
								if v1059 {
									(((v162.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v606)[last(&v1058)] as u32));
									(((v162.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v607)[last(&v1058)] as i32));
									(((v162.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v608)[last(&v1058)] as u32));
									break 'b122;
								} else {
									break 'b122;
								}
							}
							v1070 = v119.wrapping_add(408u64);
							v1072 = (((v162.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
							(((v1070 as u64)) as *mut u32).write_unaligned(v1072.wrapping_sub(320u32));
							v1076 = cne_r(v603, splat(0u32 as u32));
							v1077 = and_r(v609, v1076);
							v1078 = any(&v1077);
							if v1078 {
								(((v120 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v606))[last(&v1077)] as u32));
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
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a4f827b67ca1ec5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v31 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v54 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v77 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v100 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v123 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v146 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v169 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v192 = i66e97e4abdc83e73(cx, fp.wrapping_add(10240), v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `rr_view`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a69a8cad1077ab1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v24: R<1>;
	let mut v29: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v82: u32;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v175: u32;
	let mut v176: R<1>;
	let mut v187: R<1>;
	let mut v167: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: u32;
	let mut v185: R<1>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v214: u32;
	let mut v222: u32;
	let mut v223: R<1>;
	let mut v227: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v246: u32;
	v24 = k;
	v29 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			sta_u32(add64(a2, splat64((((v50 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
			v55 = any(&v24);
			if v55 {
				v82 = v50.wrapping_add(1u32);
				if v55 {
					if ((v82 < 34u32)) {
						v50 = v82;
						continue 'l1;
					} else {
						v57 = v82;
						break 'b6;
					}
				} else {
					v57 = v82;
					break 'b6;
				}
			} else {
				v57 = v50;
				break 'b6;
			}
		}
		'b11: {
			v58 = add64(a2, splat64(4u64 as u64));
			v60 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
			sta_u32(v58, v24, v60);
			sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
			sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
			v66 = add64(a2, splat64(92u64 as u64));
			v68 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
			sta_u32(v66, v24, v68);
			v70 = add64(a2, splat64(100u64 as u64));
			v72 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
			sta_u32(v70, v24, add_r(v72, splat(1u32 as u32)));
			v76 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
			v77 = ceq_r(v76, splat(1414548820u32 as u32));
			v78 = v77;
			v79 = and_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v91 = lda_u32(add64(a0, splat64(4u64 as u64)), v79);
				v93 = bsl_r(v79, ceq_r(v91, splat(927092801u32 as u32)), v77);
				v96 = v93;
				break 'b11;
			} else {
				v96 = v77;
				break 'b11;
			}
		}
		'b14: {
			v97 = v96;
			v98 = and_r(v24, v97);
			v99 = bic_r(v24, v97);
			v100 = any(&v98);
			if v100 {
				v102 = add64(a0, splat64(60u64 as u64));
				v103 = lda_u32(v102, v98);
				v104 = ceq_r(v103, splat(1u32 as u32));
				sta_u32(add64(a2, splat64(12u64 as u64)), v98, splat(17u32 as u32));
				v107 = add64(a2, splat64(20u64 as u64));
				v109 = lda_u32(add64(a0, splat64(32u64 as u64)), v98);
				sta_u32(v107, v98, v109);
				v111 = add64(a2, splat64(24u64 as u64));
				v113 = lda_u32(add64(a0, splat64(36u64 as u64)), v98);
				sta_u32(v111, v98, v113);
				v115 = add64(a2, splat64(28u64 as u64));
				v117 = lda_u32(add64(a0, splat64(56u64 as u64)), v98);
				sta_u32(v115, v98, v117);
				v119 = add64(a2, splat64(32u64 as u64));
				v120 = lda_u32(v102, v98);
				sta_u32(v119, v98, v120);
				v122 = add64(a2, splat64(36u64 as u64));
				v124 = lda_u32(add64(a0, splat64(64u64 as u64)), v98);
				sta_u32(v122, v98, v124);
				v126 = add64(a2, splat64(40u64 as u64));
				v127 = v104;
				v128 = bic_r(v98, v127);
				sta_u32(v126, v98, bsl_r(v128, splat(15u32 as u32), splat(12u32 as u32)));
				v131 = add64(a2, splat64(44u64 as u64));
				sta_u32(v131, v98, bsl_r(v128, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
				v134 = add64(a2, splat64(96u64 as u64));
				v136 = lda_u32(add64(a0, splat64(40u64 as u64)), v98);
				sta_u32(v134, v98, v136);
				v139 = lda_u32(add64(a0, splat64(48u64 as u64)), v98);
				v140 = bsl_r(v98, v139, splat(v57 as u32));
				v143 = v140;
				break 'b14;
			} else {
				v143 = splat(v57 as u32);
				break 'b14;
			}
		}
		'b19: {
			v144 = any(&v99);
			if v144 {
				'b21: {
					v147 = lda_u8(add64(a0, splat64(36u64 as u64)), v99);
					v148 = v147;
					v150 = lda_u8(add64(a0, splat64(37u64 as u64)), v99);
					v151 = v150;
					v153 = lda_u8(add64(a0, splat64(38u64 as u64)), v99);
					v154 = v153;
					v156 = orr_r(v148, R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
					v158 = orr_r(v156, R(core::array::from_fn(|r| vshlq_u32(v154.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v160 = lda_u8(add64(a0, splat64(10u64 as u64)), v99);
					v163 = orr_r(v158, R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
					if v144 {
						(v175, v176) = (0u32, v163);
						'l20: loop {
							v180 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v175) as u64)) as u64)), v99);
							v181 = v180;
							v183 = 16u32.wrapping_add(4u32.wrapping_mul(v175));
							v185 = orr_r(v176, R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32((((v183 as u32) % 32) as i32))))));
							if v144 {
								v214 = v175.wrapping_add(1u32);
								if v144 {
									if ((v214 < 4u32)) {
										(v175, v176) = (v214, v185);
										continue 'l20;
									} else {
										v187 = v185;
										break 'b21;
									}
								} else {
									v187 = v185;
									break 'b21;
								}
							} else {
								v187 = v185;
								break 'b21;
							}
						}
					} else {
						v187 = v163;
						break 'b21;
					}
				}
				'b32: {
					sta_u32(add64(a2, splat64(12u64 as u64)), v99, splat(16u32 as u32));
					sta_u32(add64(a2, splat64(16u64 as u64)), v99, v187);
					v192 = add64(a2, splat64(20u64 as u64));
					v194 = lda_u32(add64(a0, splat64(44u64 as u64)), v99);
					sta_u32(v192, v99, v194);
					sta_u32(add64(a2, splat64(24u64 as u64)), v99, splat(1u32 as u32));
					v198 = add64(a2, splat64(28u64 as u64));
					v199 = add_r(splat(1u32 as u32), v148);
					sta_u32(v198, v99, v199);
					v201 = add64(a2, splat64(32u64 as u64));
					v202 = add_r(v199, v151);
					sta_u32(v201, v99, v202);
					v204 = add64(a2, splat64(36u64 as u64));
					sta_u32(v204, v99, add_r(v202, v154));
					v207 = add64(a2, splat64(40u64 as u64));
					v209 = lda_u32(add64(a0, splat64(40u64 as u64)), v99);
					sta_u32(v207, v99, v209);
					if v144 {
						(v222, v223) = (0u32, splat(v29 as u32));
						'l31: loop {
							v227 = add64(a2, splat64((((11u32.wrapping_add(v222) as u64)).wrapping_mul(4u64)) as u64));
							v232 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v222)) as u64)) as u64)), v99);
							v233 = bsl_r(v99, v232, v223);
							sta_u32(v227, v99, v233);
							if v144 {
								v246 = v222.wrapping_add(1u32);
								if v144 {
									if ((v246 < 8u32)) {
										(v222, v223) = (v246, v233);
										continue 'l31;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
					} else {
						break 'b32;
					}
				}
				v236 = add64(a2, splat64(96u64 as u64));
				v238 = lda_u32(add64(a0, splat64(80u64 as u64)), v99);
				sta_u32(v236, v99, v238);
				v241 = lda_u32(add64(a0, splat64(84u64 as u64)), v99);
				v242 = bsl_r(v99, v241, v143);
				v166 = v242;
				break 'b19;
			} else {
				v166 = v143;
				break 'b19;
			}
		}
		'b28: {
			v167 = add64(a2, splat64(120u64 as u64));
			v170 = lt64(cat_w(v166, R([vdupq_n_u32(0); 1])), a1);
			v171 = and_r(v24, v170);
			v172 = bic_r(v24, v170);
			v173 = any(&v171);
			if v173 {
				v256 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v166, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
				v259 = v256;
				break 'b28;
			} else {
				v259 = splat(v29 as u32);
				break 'b28;
			}
		}
		sta_u32(v167, v24, bsl_r(v172, splat(0u32 as u32), v259));
		return ;
	}
}

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a7cd07ba64df42f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: i64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v64: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = ic3769cb257134eb6(cx, fp.wrapping_add(13312), v13, v16, a1, a2);
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = fla((fp as u64).wrapping_add(7680), 80);
				v26 = fla((fp as u64).wrapping_add(7168), 4);
				v64 = (fp as u64).wrapping_add(7168);
				v27 = fla((fp as u64).wrapping_add(7424), 1);
				v28 = fla((fp as u64).wrapping_add(10240), 80);
				i6b5e0adc82072a8e(cx, fp.wrapping_add(13312), v22, a0, a1, v64, v27);
				v30 = fla((fp as u64).wrapping_add(29184), 80);
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(29184), &v22, 80);
				cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(10240), &v22, 80);
				v33 = cne_r(ld_u8(((fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v34 = v33;
				v35 = and_r(v22, v34);
				v36 = bic_r(v22, v34);
				v37 = any(&v35);
				if v37 {
					v43 = lda_u32(add64(a0, splat64(192u64 as u64)), v35);
					v44 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(8 * r))));
					v45 = ic6c878647d143c65(cx, fp.wrapping_add(23040), v35, a0, v43, v44);
					v46 = fla((fp as u64).wrapping_add(19712), 80);
					i7de1537e5475e705(cx, fp.wrapping_add(23040), v35, a0, v45);
					v48 = fla((fp as u64).wrapping_add(31744), 80);
					cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(31744), &v35, 80);
					v50 = i151aedc7069fe6e7(cx, fp.wrapping_add(23040), v35, v46, v44, a2);
					v53 = v50;
					break 'b9;
				} else {
					v53 = splat64(v7 as u64);
					break 'b9;
				}
			}
			'b12: {
				v54 = any(&v36);
				if v54 {
					v56 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(8 * r))));
					v57 = i151aedc7069fe6e7(cx, fp.wrapping_add(13312), v36, v25, v56, a2);
					v58 = bsl_w(v36, v57, v53);
					v61 = v58;
					break 'b12;
				} else {
					v61 = v53;
					break 'b12;
				}
			}
			v62 = bsl_w(v22, v61, v21);
			v40 = v62;
			break 'b8;
		} else {
			v40 = v21;
			break 'b8;
		}
	}
	return v40;
}

/// `consolidate_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4adc99c12b3a300e(cx: Cx) {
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
	i22359aed63439215(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b238732b386ebee(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: R<1>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 7] as u32);
			v38 = (words1(v13)[first(&v36) & 7] as u32);
			v39 = (words1(a2)[first(&v36) & 7] as u32);
			v40 = i21adad25e68418d7(cx, fp.wrapping_add(3072), v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `seq_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b26b452171ac387(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	v0 = k;
	v25 = (((a0 as u64)) as *const u64).read_unaligned();
	v27 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v33 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v35 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v37 = ceq_r(a2, splat(0u32 as u32));
	v38 = bic_r(v0, v37);
	v39 = bsl_r(v38, splat(4u32 as u32), splat(3u32 as u32));
	v47 = add_r(add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v27 as u32), a1), splat(v31 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v50 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v0, v47), 1);
	v51 = add_r(v50, a2);
	v57 = add_r(splat(v33 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v35 as u32)), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((fp as u64).wrapping_add(5120), 32);
	stj_u32(v0, v39, |j| (((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v51, |j| (((fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v57, |j| (((fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b3e2dc016be659d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v33: R<2>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		stg_u64_o((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))) as *mut u8, v22, 1, v0, a3);
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 1]))));
		stg_u32_o((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))) as *mut u8, v29, 1, v0, (lo::<1, 2>(a3)));
		return ;
	}
}

/// `stats_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b5729eca0231810(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v60: R<1>;
	let mut v70: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v75: bool;
	let mut v77: u32;
	let mut v57: R<2>;
	v4 = k;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v22 = fla((fp as u64).wrapping_add(6912), 280);
	v23 = add64(v22, splat64(40u64 as u64));
	v24 = (fp as u64).wrapping_add(16128);
	i0589cffc34c105f0(cx, fp.wrapping_add(33280), v4, a0, a1);
	v26 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 240);
	cpy(at((fp as u64).wrapping_add(6912).wrapping_add(40u64), iota(0), 280), [(v24 as u64); 8], &v4, 240);
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	stj_u32(v4, splat(((v30 as u32)) as u32), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 280)) as *mut u8);
	v33 = fla((fp as u64).wrapping_add(6916), 280);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	stj_u32(v4, splat(((v35 as u32)) as u32), |j| (((fp as u64).wrapping_add(6916)).wrapping_add(j as u64 * 280)) as *mut u8);
	v38 = fla((fp as u64).wrapping_add(6920), 280);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	stj_u32(v4, splat(((v40 as u32)) as u32), |j| (((fp as u64).wrapping_add(6920)).wrapping_add(j as u64 * 280)) as *mut u8);
	v43 = fla((fp as u64).wrapping_add(6924), 280);
	stj_u32(v4, splat(v21 as u32), |j| (((fp as u64).wrapping_add(6924)).wrapping_add(j as u64 * 280)) as *mut u8);
	v45 = fla((fp as u64).wrapping_add(6928), 280);
	stj_u32(v4, splat(6u32 as u32), |j| (((fp as u64).wrapping_add(6928)).wrapping_add(j as u64 * 280)) as *mut u8);
	v47 = fla((fp as u64).wrapping_add(6932), 280);
	stj_u32(v4, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(6932)).wrapping_add(j as u64 * 280)) as *mut u8);
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = add64(v22, splat64(24u64 as u64));
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = add64(v51, splat64(v53 as u64));
			if ((v50 == 0u32)) {
				v60 = i8da05a97bbba450f(cx, fp.wrapping_add(33280), v4, v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add((v53 as u64))) as *const u8, iota(0), 280);
				v65 = add_r(add_r(v63, splat(40u32 as u32)), splat(0u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, v65), 1);
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v70, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((fp as u64).wrapping_add(6912).wrapping_add(24u64).wrapping_add((v53 as u64))).wrapping_add(j as u64 * 280)) as *mut u8);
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
		v57 = fla((fp as u64).wrapping_add(24064), 280);
		cpyb((fp as u64).wrapping_add(24064), (fp as u64).wrapping_add(6912), &v4, 280);
		return ;
	}
}

/// `delta_runs_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b7ed21e7a2b4fe7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v6: R<1>;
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
		v16 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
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
					v86 = i9f769ab31df2bb16(cx, fp.wrapping_add(2048), v6, a0, v84);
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

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b902a0454ee6252(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = id8df326d953993b2(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 7] as u32);
						i6434407df4d9895d(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		ie48661a1f485612c(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bb78a3c959ccc51(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: i64;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: i64;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: R<2>;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v266: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v253: R<2>;
	let mut v260: R<1>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v249: R<1>;
	let mut v251: R<2>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = ceq_r(a3, splat(6u32 as u32));
			v38 = and_r(v33, v37);
			v39 = add64(a1, splat64(16u64 as u64));
			v40 = lda_u64(v39, v38);
			v41 = ceq_r(a5, splat(1u32 as u32));
			v42 = v41;
			v43 = bic_r(v38, v42);
			v47 = lda_u32_o(add64(v40, cat_w(bsl_r(v43, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 1]))), v38);
			v49 = bsl_w(v38, cat_w(v47, R([vdupq_n_u32(0); 1])), a2);
			v50 = orr_r(v32, v38);
			v51 = bic_r(v33, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = cle_r(a3, splat(1u32 as u32));
					v58 = ceq_r(a5, splat(2u32 as u32));
					v60 = and_r(v57, v58);
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = i1296a7b4afbd95a5(cx, fp.wrapping_add(3584), v61, a1, a4);
						v68 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v65, splat(65535u32 as u32))));
						v71 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v68), 1);
						v73 = bsl_w(v61, cat_w(v71, R([vdupq_n_u32(0); 1])), v49);
						v74 = orr_r(v50, v61);
						(v77, v78) = (v74, v73);
						break 'b8;
					} else {
						(v77, v78) = (v50, v49);
						break 'b8;
					}
				}
				v79 = bic_r(v51, v77);
				v80 = any(&v79);
				if v80 {
					'b13: {
						v82 = ceq_r(a3, splat(0u32 as u32));
						v83 = ceq_r(a5, splat(3u32 as u32));
						v85 = and_r(v82, v83);
						v86 = and_r(v79, v85);
						v87 = any(&v86);
						if v87 {
							v90 = add64(a1, splat64(8u64 as u64));
							v91 = lda_u64(v90, v86);
							v92 = add64(a1, splat64(32u64 as u64));
							v93 = lda_u64(v90, v86);
							v94 = i918bd65890d68a7c(cx, fp.wrapping_add(2560), v86, v91, v92, v93, a4);
							v96 = bsl_w(v86, cat_w(v94, R([vdupq_n_u32(0); 1])), v78);
							v97 = orr_r(v77, v86);
							(v100, v101) = (v97, v96);
							break 'b13;
						} else {
							(v100, v101) = (v77, v78);
							break 'b13;
						}
					}
					v102 = bic_r(v79, v100);
					v103 = any(&v102);
					if v103 {
						'b18: {
							v107 = and_r(v82, ceq_r(a5, splat(4u32 as u32)));
							v108 = and_r(v102, v107);
							v109 = any(&v108);
							if v109 {
								v112 = add64(a1, splat64(8u64 as u64));
								v113 = lda_u64(v112, v108);
								v114 = add64(a1, splat64(32u64 as u64));
								v115 = lda_u64(v112, v108);
								v116 = i5603af091e965b82(cx, fp.wrapping_add(2560), v108, v113, v114, v115, a4);
								v118 = bsl_w(v108, cat_w(v116, R([vdupq_n_u32(0); 1])), v101);
								v119 = orr_r(v100, v108);
								(v122, v123) = (v119, v118);
								break 'b18;
							} else {
								(v122, v123) = (v100, v101);
								break 'b18;
							}
						}
						v124 = bic_r(v102, v122);
						v125 = any(&v124);
						if v125 {
							'b23: {
								v127 = ceq_r(a3, splat(2u32 as u32));
								v128 = ceq_r(a3, splat(3u32 as u32));
								v131 = and_r(orr_r(v127, v128), v41);
								v132 = and_r(v124, v131);
								v133 = any(&v132);
								if v133 {
									v136 = ib6e135799d18132f(cx, fp.wrapping_add(2560), v132, a1, a4);
									v138 = ceq_r(v136, splat(4294967295u32 as u32));
									v139 = bic_r(v132, v138);
									v140 = ((-1i64 as i32) as i64);
									v143 = bsl_w(v132, bsl_w(v139, cat_w(v136, R([vdupq_n_u32(0); 1])), splat64(v140 as u64)), v123);
									v144 = orr_r(v122, v132);
									(v147, v148) = (v144, v143);
									break 'b23;
								} else {
									(v147, v148) = (v122, v123);
									break 'b23;
								}
							}
							v149 = bic_r(v124, v147);
							v150 = any(&v149);
							if v150 {
								'b28: {
									v153 = and_r(v127, v58);
									v154 = and_r(v149, v153);
									v155 = any(&v154);
									if v155 {
										v158 = i1296a7b4afbd95a5(cx, fp.wrapping_add(3584), v154, a1, a4);
										v164 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v158, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v167 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v164), 1);
										v169 = bsl_w(v154, cat_w(v167, R([vdupq_n_u32(0); 1])), v148);
										v170 = orr_r(v147, v154);
										(v173, v174) = (v170, v169);
										break 'b28;
									} else {
										(v173, v174) = (v147, v148);
										break 'b28;
									}
								}
								v175 = bic_r(v149, v173);
								v176 = any(&v175);
								if v176 {
									'b35: {
										v179 = and_r(v128, v83);
										v180 = and_r(v175, v179);
										v181 = any(&v180);
										if v181 {
											'b36: {
												v184 = ib6e135799d18132f(cx, fp.wrapping_add(2560), v180, a1, a4);
												v186 = ceq_r(v184, splat(4294967295u32 as u32));
												v187 = bic_r(v180, v186);
												v188 = ((-1i64 as i32) as i64);
												v189 = any(&v187);
												if v189 {
													v197 = i892566787dcbf6e5(cx, fp.wrapping_add(2560), v187, a1, v184, a4);
													v198 = bsl_w(v187, v197, splat64(v188 as u64));
													v201 = v198;
													break 'b36;
												} else {
													v201 = splat64(v188 as u64);
													break 'b36;
												}
											}
											v202 = bsl_w(v180, v201, v174);
											v203 = orr_r(v173, v180);
											(v192, v193) = (v203, v202);
											break 'b35;
										} else {
											(v192, v193) = (v173, v174);
											break 'b35;
										}
									}
									v194 = bic_r(v175, v192);
									v195 = any(&v194);
									if v195 {
										'b41: {
											v207 = and_r(ceq_r(a3, splat(4u32 as u32)), v58);
											v208 = and_r(v194, v207);
											v209 = any(&v208);
											if v209 {
												v212 = lda_u64(v39, v208);
												v217 = lda_u32_o(add64(v212, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v208);
												v219 = bsl_w(v208, cat_w(v217, R([vdupq_n_u32(0); 1])), v193);
												v220 = orr_r(v192, v208);
												(v223, v224) = (v220, v219);
												break 'b41;
											} else {
												(v223, v224) = (v192, v193);
												break 'b41;
											}
										}
										v225 = bic_r(v194, v223);
										v226 = any(&v225);
										if v226 {
											'b48: {
												v230 = and_r(ceq_r(a3, splat(5u32 as u32)), v58);
												v231 = and_r(v225, v230);
												v232 = any(&v231);
												if v232 {
													v235 = fla((fp as u64).wrapping_add(1536), 4);
													v266 = (fp as u64).wrapping_add(1536);
													{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v231, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v231, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
													v237 = ic9f1c9814911c359(cx, fp.wrapping_add(2560), v231, a1, a4, v266);
													v238 = v237;
													v239 = and_r(v231, v238);
													v240 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
													v241 = bsl_w(v239, v240, v224);
													v242 = orr_r(v223, v239);
													v243 = bic_r(v231, v242);
													v244 = any(&v243);
													if v244 {
														v253 = lda_u64(v39, v243);
														v260 = lda_u32_o(add64(v253, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v243);
														v262 = bsl_w(v243, cat_w(v260, R([vdupq_n_u32(0); 1])), v241);
														v263 = orr_r(v242, v243);
														(v247, v248) = (v263, v262);
														break 'b48;
													} else {
														(v247, v248) = (v242, v241);
														break 'b48;
													}
												} else {
													(v247, v248) = (v223, v224);
													break 'b48;
												}
											}
											v249 = bic_r(v225, v247);
											v251 = bsl_w(v249, cat_w(a4, R([vdupq_n_u32(0); 1])), v248);
											v55 = v251;
											break 'b5;
										} else {
											v55 = v224;
											break 'b5;
										}
									} else {
										v55 = v193;
										break 'b5;
									}
								} else {
									v55 = v174;
									break 'b5;
								}
							} else {
								v55 = v148;
								break 'b5;
							}
						} else {
							v55 = v123;
							break 'b5;
						}
					} else {
						v55 = v101;
						break 'b5;
					}
				} else {
					v55 = v78;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = a2;
			break 'b5;
		}
	}
	return v55;
}

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bf3a91b3e78fa14(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(14080);
		ic274448fc5f9cce2(cx, fp.wrapping_add(39424), v2, a0, a1, a2, true);
		v19 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 208);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 208);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v26 = (fp as u64).wrapping_add(20736);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = i66e97e4abdc83e73(cx, fp.wrapping_add(39424), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(22784);
		i2aad52c6f8475174(cx, fp.wrapping_add(39424), v2, v29, v25);
		v32 = (fp as u64).wrapping_add(42496);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = i66e97e4abdc83e73(cx, fp.wrapping_add(39424), v2, a0, v35);
		v37 = (fp as u64).wrapping_add(39424);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (fp as u64).wrapping_add(25088);
				i9b0baa75bd29e828(cx, fp.wrapping_add(39424), v2, v16);
				v51 = (fp as u64).wrapping_add(54784);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (fp as u64).wrapping_add(32000);
				i9b0baa75bd29e828(cx, fp.wrapping_add(39424), v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = i82a11ea577231726(cx, fp.wrapping_add(39424), v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}

/// `merge_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c396af459473fb1(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i584dde40871cf764(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

