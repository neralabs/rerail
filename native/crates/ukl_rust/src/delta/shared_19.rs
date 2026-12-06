//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe extern "C" fn i53f0df9ce74a9472(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v28: R<2>;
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
	let mut v134: R<2>;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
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
	let mut v175: R<2>;
	let mut v177: u32;
	let mut v180: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v212: R<2>;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v204: u32;
	let mut v208: u32;
	let mut v209: bool;
	let mut v215: u64;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v240: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v224: bool;
	let mut v225: R<2>;
	let mut v228: u32;
	let mut v256: u32;
	let mut v261: u32;
	let mut v265: u32;
	let mut v266: R<2>;
	let mut v267: u32;
	let mut v268: bool;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v289: u32;
	let mut v290: R<2>;
	let mut v273: u32;
	let mut v292: u32;
	let mut v296: u32;
	let mut v297: bool;
	let mut v281: u32;
	let mut v309: u32;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v337: u32;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v339: u32;
	let mut v343: u32;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v318: bool;
	let mut v368: R<2>;
	let mut v369: u32;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v323: u64;
	let mut v324: u32;
	let mut v379: u32;
	let mut v382: u32;
	let mut v386: u32;
	let mut v390: u32;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v329: u32;
	let mut v360: u32;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v418: bool;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v420: bool;
	let mut v568: R<2>;
	let mut v569: u32;
	let mut v570: R<2>;
	let mut v571: R<4>;
	let mut v572: R<4>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v552: u32;
	let mut v588: u32;
	let mut v591: u32;
	let mut v595: u32;
	let mut v599: u32;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1059: bool;
	let mut v423: R<2>;
	let mut v424: u32;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v638: R<2>;
	let mut v639: u64;
	let mut v641: u32;
	let mut v642: u64;
	let mut v644: u64;
	let mut v646: i64;
	let mut v647: R<4>;
	let mut v649: i32;
	let mut v651: u32;
	let mut v654: i64;
	let mut v655: R<4>;
	let mut v657: u32;
	let mut v658: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v617: R<2>;
	let mut v618: R<4>;
	let mut v619: R<4>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v671: bool;
	let mut v438: u32;
	let mut v442: u32;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v673: bool;
	let mut v1070: u64;
	let mut v1072: u32;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1078: bool;
	let mut v450: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v1023: u32;
	let mut v457: R<2>;
	let mut v462: u32;
	let mut v676: R<2>;
	let mut v677: u32;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v465: R<2>;
	let mut v469: R<2>;
	let mut v467: R<2>;
	let mut v689: u32;
	let mut v694: u32;
	let mut v698: u32;
	let mut v699: u32;
	let mut v703: u32;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v470: R<2>;
	let mut v711: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v718: R<2>;
	let mut v723: u32;
	let mut v520: u32;
	let mut v524: u32;
	let mut v525: bool;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v734: R<2>;
	let mut v737: R<2>;
	let mut v726: R<2>;
	let mut v730: R<2>;
	let mut v728: R<2>;
	let mut v539: R<2>;
	let mut v536: bool;
	let mut v537: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v544: u32;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: bool;
	let mut v731: R<2>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v542: R<2>;
	let mut v746: u64;
	let mut v747: u32;
	let mut v762: R<2>;
	let mut v763: u32;
	let mut v764: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v765: bool;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v794: bool;
	let mut v767: R<2>;
	let mut v1015: u32;
	let mut v798: R<2>;
	let mut v801: R<2>;
	let mut v768: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v779: R<2>;
	let mut v782: u64;
	let mut v783: u32;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: u32;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: bool;
	let mut v829: R<2>;
	let mut v831: R<2>;
	let mut v837: R<2>;
	let mut v838: bool;
	let mut v814: u32;
	let mut v821: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: bool;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v818: R<2>;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v855: R<2>;
	let mut v857: R<2>;
	let mut v863: R<2>;
	let mut v852: bool;
	let mut v825: u32;
	let mut v864: bool;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: bool;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v937: u32;
	let mut v971: R<2>;
	let mut v875: u32;
	let mut v876: u32;
	let mut v877: bool;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v959: R<2>;
	let mut v962: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v1007: R<2>;
	let mut v1009: R<4>;
	let mut v1010: R<2>;
	let mut v891: R<2>;
	let mut v888: bool;
	let mut v889: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v979: R<2>;
	let mut v980: u32;
	let mut v981: u32;
	let mut v982: bool;
	let mut v983: R<2>;
	let mut v986: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v894: R<2>;
	let mut v897: R<2>;
	let mut v899: R<2>;
	let mut v905: R<2>;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v990: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: bool;
	let mut v906: bool;
	let mut v999: u32;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: bool;
	let mut v914: R<2>;
	let mut v916: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v926: R<2>;
	let mut v928: R<2>;
	v28 = k;
	v58 = 0u32;
	v69 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (fp as u64).wrapping_add(7936);
	v95 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(45568), v28[0], v28[1]);
	v97 = (fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = i21caf6f2fed31640(cx, fp.wrapping_add(45568), v28[0], v28[1], a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v104 = i7ae4700ab417ae6a(cx, fp.wrapping_add(45568), v28[0], v28[1], v100);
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
						ie8f0cc6e8a379d41(cx, fp.wrapping_add(45568), v150[0], v150[1], v94, v111);
						v156 = (fp as u64).wrapping_add(59904);
						core::ptr::copy((v156 as u64) as *const u8, (v154 as u64) as *mut u8, 208);
						v159 = (((v154.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
						v161 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v162 = ie1a04c412fb097b9(cx, fp.wrapping_add(45568), v150[0], v150[1], v94, v161);
						v163 = ie2c6b9a1bf34344d(cx, fp.wrapping_add(45568), v150[0], v150[1], v94, v111);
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
													v224 = i28608e24f075ac0c(cx, fp.wrapping_add(45568), v150[0], v150[1], v162, v204);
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
									v221 = (words2(v220)[first(&v150) & 7] as u32);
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
											v268 = i45d9614fe7195807(cx, fp.wrapping_add(47616), v150[0], v150[1], v162, v163, v169, v267, v267);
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
										v316 = (words2(v315)[first(&v150) & 7] != 0);
										if v316 {
											v318 = i5c6ff2fe3662eecc(cx, fp.wrapping_add(45568), v150[0], v150[1], v162, v163, v169, v289);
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
												v420 = ic053e528726d12dd(cx, fp.wrapping_add(45568), v368[0], v368[1], v162, v163, v169, v369);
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
																					v536 = i45d9614fe7195807(cx, fp.wrapping_add(47616), v503[0], v503[1], v162, v163, v169, v520, v524);
																					v537 = bsl_r(v503, splat(if v536 { u32::MAX } else { 0 }), splat(if v525 { u32::MAX } else { 0 }));
																					v539 = v537;
																					break 'b168;
																				}
																			}
																			v540 = bsl_r(v503, v539, v431);
																			v541 = (words2(v540)[first(&v503) & 7] != 0);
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
												v641 = i345828020ffd6dfb(cx, fp.wrapping_add(55296), v568[0], v568[1], v639, v159, v569);
												v642 = (fp as u64).wrapping_add(51968);
												i3d45c4a6f9b2e87e(cx, fp.wrapping_add(55296), v568[0], v568[1], v639, v641);
												v644 = (fp as u64).wrapping_add(64000);
												if any(&v568) { core::ptr::copy((v644 as u64) as *const u8, (v642 as u64) as *mut u8, 80); }
												v646 = i7ad151c27a0e0679(cx, fp.wrapping_add(55296), v568[0], v568[1], v642, v569, 0u32);
												v647 = bsl_w(v568, splat64(v646 as u64), v571);
												v649 = (words2((lo::<2, 4>(v647)))[first(&v568) & 7] as i32);
												if any(&v568) { core::ptr::copy((v94 as u64) as *const u8, (v639 as u64) as *mut u8, 176); }
												v651 = i345828020ffd6dfb(cx, fp.wrapping_add(55296), v568[0], v568[1], v639, v159, v569);
												i3d45c4a6f9b2e87e(cx, fp.wrapping_add(55296), v568[0], v568[1], v639, v651);
												if any(&v568) { core::ptr::copy((v644 as u64) as *const u8, (v642 as u64) as *mut u8, 80); }
												v654 = i7ad151c27a0e0679(cx, fp.wrapping_add(55296), v568[0], v568[1], v642, v569, 1u32);
												v655 = bsl_w(v568, splat64(v654 as u64), v572);
												v657 = (words2((lo::<2, 4>(v655)))[first(&v568) & 7] as u32);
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
													v673 = ic053e528726d12dd(cx, fp.wrapping_add(45568), v568[0], v568[1], v162, v163, v169, v569);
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
																				if any(&v768) { (((v162.wrapping_add(((v694.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v767)[last(&v768)] as u32)); }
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
																					{ let i = words2(v831); stj_u32(v790, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																							{ let i = words2(v857); stj_u32(v842, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																										v888 = i45d9614fe7195807(cx, fp.wrapping_add(47616), v868[0], v868[1], v162, v163, v169, v875, v876);
																										v889 = bsl_r(v868, splat(if v888 { u32::MAX } else { 0 }), splat(if v877 { u32::MAX } else { 0 }));
																										v891 = v889;
																										break 'b224;
																									}
																								}
																								v892 = bsl_r(v868, v891, v684);
																								v893 = (words2(v892)[first(&v868) & 7] != 0);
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
																								{ let i = words2(v899); stj_u32(v883, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																									{ let i = words2(v916); stj_u32(v908, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																								{ let i = words2(v928); stj_u32(v909, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																									v980 = (words2(v944)[first(&v966) & 7] as u32);
																									v981 = (words2(v979)[first(&v966) & 7] as u32);
																									v982 = i55ac79548285bfd2(cx, fp.wrapping_add(45568), v966[0], v966[1], v162, v165, v167, v980, v981);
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
																				v1009 = add64(splat64(v162 as u64), cat_w(v1007, R([vdupq_n_u32(0); 2])));
																				v1010 = ld_u32(base_on(&v971, 0u64.wrapping_add((v162 as u64))), ix_on(v971, v1007), 1);
																				{ let i = words2(v1007); stj_u32(v971, orr_r(v1010, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								(((v162.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v602)[last(&v609)] as u32));
								(((v162.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v603)[last(&v609)] as u32));
								(((v162.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v604)[last(&v609)] as u32));
								(((v162.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v393)[last(&v609)] as u32));
								(((v170 as u64)) as *mut u32).write_unaligned(v171);
								(((v162.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v394)[last(&v609)] as u32));
								(((v162.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v561)[last(&v609)] as u32));
								(((v162.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v395)[last(&v609)] as u32));
								(((v162.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v563)[last(&v609)] as u32));
								(((v162.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v397)[last(&v609)] as u32));
								(((v162.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v565)[last(&v609)] as u32));
								(((v162.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v605)[last(&v609)] as u32));
								(((v162.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v396)[last(&v609)] as u32));
								v1057 = cne_r(v606, splat(0u32 as u32));
								v1058 = and_r(v609, v1057);
								v1059 = any(&v1058);
								if v1059 {
									(((v162.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v606)[last(&v1058)] as u32));
									(((v162.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v607)[last(&v1058)] as i32));
									(((v162.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v608)[last(&v1058)] as u32));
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
								(((v120 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v606))[last(&v1077)] as u32));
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

/// `consolidate_count_inner`, called.
pub(super) unsafe extern "C" fn i540af357b57e40a7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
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
	let mut v5: R<2>;
	let mut v37: u32;
	let mut v53: i32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v111: R<2>;
	let mut v108: u32;
	let mut v109: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: u32;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v128: u64;
	let mut v130: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v125: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: u32;
	let mut v182: u32;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: u32;
	let mut v190: u32;
	let mut v191: bool;
	let mut v194: u32;
	let mut v202: u32;
	v5 = k;
	v37 = 0u32;
	v53 = 0i32;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (fp as u64).wrapping_add(8704);
	v60 = (fp as u64).wrapping_add(14336);
	id61a63ee2e419770(cx, fp.wrapping_add(40448), v5[0], v5[1]);
	v62 = (fp as u64).wrapping_add(57344);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = i21caf6f2fed31640(cx, fp.wrapping_add(40448), v5[0], v5[1], a29);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = i7ae4700ab417ae6a(cx, fp.wrapping_add(40448), v5[0], v5[1], v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v85 = a29.wrapping_sub(v69);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = and_r(v5, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v91 = a27.wrapping_add(0u64);
					v96 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v97 = (v85 >= v96);
					if v97 {
						v111 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v108 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v109 = (v108 != 0u32);
							if v109 {
								v124 = splat(if v109 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v120 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v122 = bsl_r(v88, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
								v124 = v122;
								break 'b13;
							}
						}
						v125 = bsl_r(v88, v124, splat(if v97 { u32::MAX } else { 0 }));
						v111 = v125;
						break 'b8;
					}
				}
				v112 = v111;
				v113 = bic_r(v88, v112);
				v115 = (words2(bsl_r(v113, splat(0u32 as u32), splat(1u32 as u32)))[first(&v88) & 7] as u32);
				(((v91 as u64)) as *mut u32).write_unaligned(v115);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v102 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v103 = (v102 != 0u32);
		if v103 {
			return ;
		} else {
			v128 = (fp as u64).wrapping_add(27648);
			ic55cce682c4e3bad(cx, fp.wrapping_add(40448), v5[0], v5[1], v59, v73, v76, true);
			v130 = (fp as u64).wrapping_add(59904);
			core::ptr::copy((v130 as u64) as *const u8, (v128 as u64) as *mut u8, 208);
			v133 = (((v128.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v134 = v73.wrapping_add(4u64);
			v135 = (((v134 as u64)) as *const u32).read_unaligned();
			v136 = ie1a04c412fb097b9(cx, fp.wrapping_add(40448), v5[0], v5[1], v59, v135);
			v137 = (fp as u64).wrapping_add(36352);
			i9bfe04c43c9cc5c3(cx, fp.wrapping_add(40448), v5[0], v5[1], v136, v133);
			v139 = (fp as u64).wrapping_add(43520);
			core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 64);
			v142 = (((v137.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v144 = (((v137.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v146 = (((v137.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v148 = (((v137.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v149 = (((v134 as u64)) as *const u32).read_unaligned();
			v150 = ie1a04c412fb097b9(cx, fp.wrapping_add(40448), v5[0], v5[1], v59, v149);
			(v152, v153, v154, v155, v156, v157) = (0u32, splat(v53 as u32), splat(v37 as u32), 0u32, splat(v37 as u32), 0u32);
			'l14: loop {
				'b19: {
					v160 = add_r(splat(v85.wrapping_mul(64u32).wrapping_add(v152) as u32), a30);
					v162 = clt_r(add_r(splat(v152 as u32), a30), splat(64u32 as u32));
					v165 = and_r(v162, clt_r(v160, splat(v133 as u32)));
					v166 = and_r(v5, v165);
					v167 = bic_r(v5, v165);
					v169 = add_r(splat(v144 as u32), mul_r(splat(4u32 as u32), v160));
					v172 = ld_u32(base_on(&v166, 0u64.wrapping_add((v142 as u64))), ix_on(v166, v169), 1);
					v174 = bsl_r(v167, splat((0i64 as i32) as u32), bsl_r(v166, v172, v153));
					v176 = cne_r(v174, splat((0i64 as i32) as u32));
					v177 = and_r(v5, v176);
					v178 = bic_r(v5, v176);
					v180 = bsl_r(v178, splat(0u32 as u32), bsl_r(v177, splat(1u32 as u32), v154));
					v181 = iff6d1abd5b5387bc(cx, fp.wrapping_add(40448), v5[0], v5[1], v180[0], v180[1], a30[0], a30[1], a31, a27);
					v182 = v155.wrapping_add(v181);
					v184 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v174.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v185 = and_r(v5, v184);
					v186 = bic_r(v5, v184);
					v188 = bsl_r(v186, splat(0u32 as u32), bsl_r(v185, splat(1u32 as u32), v156));
					v189 = iff6d1abd5b5387bc(cx, fp.wrapping_add(40448), v5[0], v5[1], v188[0], v188[1], a30[0], a30[1], a31, a27);
					v190 = v157.wrapping_add(v189);
					v191 = any(&v5);
					if v191 {
						v194 = v152.wrapping_add(a31);
						if v191 {
							if ((v194 < 64u32)) {
								(v152, v153, v154, v155, v156, v157) = (v194, v174, v180, v182, v188, v190);
								continue 'l14;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v89 {
					v202 = 4u32.wrapping_mul(v85);
					(((v142.wrapping_add(((v146.wrapping_add(v202) as u64))) as u64)) as *mut u32).write_unaligned(v182);
					(((v142.wrapping_add(((v148.wrapping_add(v202) as u64))) as u64)) as *mut u32).write_unaligned(v190);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `part_at`, called.
pub(super) unsafe extern "C" fn i543bca6e5128b3d5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	v0 = k;
	v13 = (((a0 as u64)) as *const u64).read_unaligned();
	v15 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v19 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v22 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v19), 1);
	v25 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32))));
	v28 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v25), 1);
	v30 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v22));
	v33 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v30), 1);
	v35 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v28));
	v38 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v35), 1);
	v39 = sub_r(v38, v33);
	v41 = sub_r(sub_r(v28, v22), v39);
	v42 = sub_r(v22, v33);
	v43 = fla((fp as u64).wrapping_add(3072), 4);
	{ let v = v22; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v28; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v33; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v39; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v41; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v42; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `runs_get`, called.
pub(super) unsafe extern "C" fn i543c30cebb7cc633(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v28: R<4>;
	let mut v34: R<2>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64_o(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v21);
	v34 = lda_u32_o(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `ukl_sg_inclusive_sum_ref`, called.
pub(super) unsafe extern "C" fn i5471356238f00d4b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v7: R<2>;
	let mut v8: u32;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u32;
	v0 = k;
	v4 = 0u32;
	(v7, v8, v9) = (a0, 1u32, splat(v4 as u32));
	'l1: loop {
		v10 = { let v = words2(v7); let l = words2(splat(v8 as u32)); let b = bits(&v0); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
		v11 = iota(cx.lid0 % 32);
		v13 = cge_r(v11, splat(v8 as u32));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v17 = bsl_r(v15, v7, bsl_r(v14, v10, v9));
		v19 = cge_r(a1, splat(v8 as u32));
		v20 = and_r(v0, v19);
		v22 = bsl_r(v20, add_r(v7, v17), v7);
		v23 = any(&v0);
		if v23 {
			v25 = v8.wrapping_shl(1u32 as u32);
			if v23 {
				if ((v25 < 8u32)) {
					(v7, v8, v9) = (v22, v25, v17);
					continue 'l1;
				} else {
					return v22;
				}
			} else {
				return v22;
			}
		} else {
			return v22;
		}
	}
}

/// `wave_head_write`'s chunk of every lane.
pub(super) unsafe fn i54886aebae690b7a(cx: Cx) {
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
	i09a2ad189352c604(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `rr_entry`, called.
pub(super) unsafe extern "C" fn i54a4be1e77bac3bd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = ib4cd7d68ce9e3d50(cx, fp.wrapping_add(1024), v0[0], v0[1], v11, v12, v13, a1);
	v19 = (((v9.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v14)) as u64))) as u64)) as *const u32).read_unaligned();
	return v19;
}

/// `clif_f16_end_stated`, called.
#[inline]
pub(super) unsafe extern "C" fn i54c2961644ad4b00(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: R<4>;
	v0 = k;
	v6 = ica4cec7c327a1acf(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
	v7 = i63af6040db4398f1(cx, fp.wrapping_add(3072), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 2u32, a3[0], a3[1]);
	return add_r(v6, (lo::<2, 4>(v7)));
}

/// `chains_names_inner`, called.
pub(super) unsafe extern "C" fn i54da97e60c01e1ed(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v24: R<2>;
	let mut v53: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: R<2>;
	let mut v158: u32;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u64;
	let mut v166: u64;
	let mut v167: u32;
	let mut v171: u64;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v179: R<2>;
	let mut v192: u32;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v184: u32;
	let mut v237: u32;
	let mut v238: R<2>;
	let mut v233: u64;
	let mut v242: u64;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v249: u32;
	let mut v253: R<2>;
	let mut v258: R<2>;
	let mut v256: R<2>;
	let mut v268: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: u32;
	v24 = k;
	v53 = 0u32;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3 as u64)) as *const u32).read_unaligned();
	v70 = (fp as u64).wrapping_add(7936);
	v71 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(24064), v24[0], v24[1]);
	v73 = (fp as u64).wrapping_add(40960);
	core::ptr::copy((v73 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	core::ptr::copy((v71 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
	v76 = i21caf6f2fed31640(cx, fp.wrapping_add(24064), v24[0], v24[1], a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v80 = i7ae4700ab417ae6a(cx, fp.wrapping_add(24064), v24[0], v24[1], v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v90 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v24, v114);
			v116 = bic_r(v24, v115);
			v117 = any(&v116);
			if v117 {
				v120 = cne_r(v107, splat(0u32 as u32));
				v121 = and_r(v116, v120);
				v122 = orr_r(v115, v121);
				v123 = bic_r(v116, v122);
				v124 = any(&v123);
				if v124 {
					'b15: {
						v128 = (((v84.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v129 = ie1a04c412fb097b9(cx, fp.wrapping_add(24064), v123[0], v123[1], v70, v128);
						v131 = (((v84.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v132 = ie1a04c412fb097b9(cx, fp.wrapping_add(24064), v123[0], v123[1], v70, v131);
						v133 = (fp as u64).wrapping_add(20480);
						v135 = (((v84.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v136 = ie1a04c412fb097b9(cx, fp.wrapping_add(24064), v123[0], v123[1], v70, v135);
						v137 = (fp as u64).wrapping_add(24320);
						core::ptr::write_bytes((v137 as u64) as *mut u8, 0, 16);
						(((v137 as u64)) as *mut u64).write_unaligned(v136);
						v140 = (fp as u64).wrapping_add(24328);
						v142 = (((v136.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v140 as u64)) as *mut u32).write_unaligned(v142);
						v144 = (fp as u64).wrapping_add(25088);
						core::ptr::copy((v137 as u64) as *const u8, (v144 as u64) as *mut u8, 16);
						v146 = (fp as u64).wrapping_add(20992);
						core::ptr::copy((v144 as u64) as *const u8, (v146 as u64) as *mut u8, 16);
						core::ptr::copy((v146 as u64) as *const u8, (v133 as u64) as *mut u8, 16);
						if v124 {
							(v151, v152, v153) = (splat(v53 as u32), 0u32, splat(v53 as u32));
							'l14: loop {
								'b20: {
									v154 = (fp as u64).wrapping_add(21760);
									v156 = (((v132.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
									v157 = bsl_r(v123, splat(v156 as u32), v151);
									v158 = v156;
									v160 = v158.wrapping_sub(24u32).wrapping_add(v152);
									v161 = (fp as u64).wrapping_add(22528);
									ibf680e1f47d83d6c(cx, fp.wrapping_add(24064), v123[0], v123[1], v132, v160);
									v163 = (fp as u64).wrapping_add(26624);
									core::ptr::copy((v163 as u64) as *const u8, (v161 as u64) as *mut u8, 24);
									core::ptr::copy((v161 as u64) as *const u8, (v154 as u64) as *mut u8, 24);
									v166 = ic219c66f8e932729(cx, fp.wrapping_add(24064), v123[0], v123[1], v154);
									v167 = i9b1f1768063a2f5f(cx, fp.wrapping_add(24064), v123[0], v123[1], v133, v154, v166);
									v171 = v129.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v152)) as u64)));
									if ((v167 == 4294967295u32)) {
										v177 = bsl_r(v123, splat(0u32 as u32), v153);
										v181 = v177;
										break 'b20;
									} else {
										v179 = bsl_r(v123, splat(v167 as u32), v153);
										v181 = v179;
										break 'b20;
									}
								}
								(((v171 as u64)) as *mut u32).write_unaligned((words2(v181)[last(&v123)] as u32));
								if v124 {
									v184 = v152.wrapping_add(1u32);
									if v124 {
										if ((v184 < 24u32)) {
											(v151, v152, v153) = (v157, v184, v181);
											continue 'l14;
										} else {
											break 'b15;
										}
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							}
						} else {
							break 'b15;
						}
					}
					'b22: {
						if v124 {
							(v192, v193, v194) = (0u32, splat(v53 as u32), splat(v53 as u32));
							'l21: loop {
								'b31: {
									if ((v192 != 0u32)) {
										if ((v192 != 111u32)) {
											'b38: {
												v233 = (fp as u64).wrapping_add(22016);
												if ((v192 < 111u32)) {
													v253 = bsl_r(v123, splat(v192.wrapping_sub(1u32) as u32), v193);
													v258 = v253;
													break 'b38;
												} else {
													v256 = bsl_r(v123, splat(v192.wrapping_sub(2u32) as u32), v193);
													v258 = v256;
													break 'b38;
												}
											}
											v259 = (fp as u64).wrapping_add(22784);
											v260 = (words2(v258)[first(&v123) & 7] as u32);
											ibf680e1f47d83d6c(cx, fp.wrapping_add(24064), v123[0], v123[1], v132, v260);
											v262 = (fp as u64).wrapping_add(26624);
											core::ptr::copy((v262 as u64) as *const u8, (v259 as u64) as *mut u8, 24);
											core::ptr::copy((v259 as u64) as *const u8, (v233 as u64) as *mut u8, 24);
											v265 = ic219c66f8e932729(cx, fp.wrapping_add(24064), v123[0], v123[1], v233);
											v266 = i9b1f1768063a2f5f(cx, fp.wrapping_add(24064), v123[0], v123[1], v133, v233, v265);
											(v237, v238) = (v266, v258);
											break 'b31;
										} else {
											(v237, v238) = (4294967295u32, v193);
											break 'b31;
										}
									} else {
										(v237, v238) = (4294967295u32, v193);
										break 'b31;
									}
								}
								v242 = v129.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(v192)) as u64)));
								v244 = splat(if ((v237 == 4294967295u32)) { u32::MAX } else { 0 });
								v245 = and_r(v123, v244);
								v246 = bic_r(v123, v244);
								v248 = bsl_r(v246, splat(v237 as u32), bsl_r(v245, splat(0u32 as u32), v194));
								v249 = (words2(v248)[first(&v123) & 7] as u32);
								(((v242 as u64)) as *mut u32).write_unaligned(v249);
								if v124 {
									v268 = v192.wrapping_add(1u32);
									if v124 {
										if ((v268 < 156u32)) {
											(v192, v193, v194) = (v268, v238, v248);
											continue 'l21;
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
					}
					(((v129.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v129.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(0u32);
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

/// `chains_scan_items`'s chunk of every lane.
pub(super) unsafe fn i5516a4081b79cb87(cx: Cx) {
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
	ic99f968c223eec84(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `ch_pattern_insert`, called.
pub(super) unsafe extern "C" fn i55ac79548285bfd2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v27: R<2>;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v16, v7);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v27, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v27, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v27, v26);
						break 'b4;
					}
				} else {
					(v45, v46) = (v27, v26);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v46, v45);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `enc_put`, called.
pub(super) unsafe extern "C" fn i55da20dad76763b2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<2>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v120: R<2>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		{ let c0: R<2> = splat(0u32 as u32); i66a3fe06ce5647df(cx, fp.wrapping_add(8704), v2[0], v2[1], a0, v88, c0[0], c0[1], 0u32, 8u32) };
		v90 = a2.wrapping_add(56u32);
		{ let c0: R<2> = splat(0u32 as u32); i66a3fe06ce5647df(cx, fp.wrapping_add(8704), v2[0], v2[1], a0, v90, c0[0], c0[1], 0u32, 8u32) };
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i2a23b3ff0ec9f853(cx, fp.wrapping_add(8704), v2[0], v2[1], a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				i66a3fe06ce5647df(cx, fp.wrapping_add(8704), v103[0], v103[1], a0, v88, v99[0], v99[1], v95, 8u32);
				ibebdc40060ddddf4(cx, fp.wrapping_add(8704), v103[0], v103[1], a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						{ let c0: R<2> = add_r(v99, splat(8u32.wrapping_mul(v95) as u32)); i66a3fe06ce5647df(cx, fp.wrapping_add(8704), v103[0], v103[1], a0, v90, c0[0], c0[1], v96, 8u32) };
						ibebdc40060ddddf4(cx, fp.wrapping_add(8704), v103[0], v103[1], a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `semi_flipped`, called.
pub(super) unsafe extern "C" fn i566a4315f66192d0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: bool, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: R<4>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	'b3: {
		v1 = k;
		v68 = fla((fp as u64).wrapping_add(0), 4);
		v69 = (fp as u64).wrapping_add(0);
		v70 = a5.wrapping_sub(v69);
		v71 = add64(v68, splat64(v70 as u64));
		v10 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		if a3 {
			v15 = v10;
			break 'b3;
		} else {
			v15 = v11;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v19 = v11;
			break 'b6;
		} else {
			v19 = v10;
			break 'b6;
		}
	}
	'b9: {
		v20 = i75b04350b1e755d2(cx, fp.wrapping_add(8192), v1[0], v1[1], a0, v15, a4[0], a4[1]);
		v21 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v22 = v21;
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i75b04350b1e755d2(cx, fp.wrapping_add(8192), v23[0], v23[1], a0, v19, a4[0], a4[1]);
			v27 = bsl_r(v23, v26, v21);
			v30 = v27;
			break 'b9;
		} else {
			v30 = v21;
			break 'b9;
		}
	}
	'b14: {
		v31 = v30;
		v32 = and_r(v1, v31);
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			'b15: {
				v36 = i4ae91675fdedd301(cx, fp.wrapping_add(17920), v33[0], v33[1], a0, v15, a4[0], a4[1]);
				v37 = fla((fp as u64).wrapping_add(14592), 80);
				i203b8aaa65fa6a26(cx, fp.wrapping_add(17920), v33[0], v33[1], a0, v36[0], v36[1]);
				v39 = fla((fp as u64).wrapping_add(26624), 80);
				cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v33, 80);
				v41 = { let c0: R<2> = splat(a2 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(17920), v33[0], v33[1], v37[0], v37[1], v37[2], v37[3], a4[0], a4[1], c0[0], c0[1]) };
				{ let v: R<4> = v41; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v33, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v33, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v43 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
				v44 = i8cb4406a9af53490(cx, fp.wrapping_add(8192), v33[0], v33[1], a0, v19, a2, v43[0], v43[1], v43[2], v43[3]);
				v45 = ceq_r(v44, R([vdupq_n_u32(0); 2]));
				v46 = v45;
				v47 = and_r(v33, v46);
				v48 = any(&v47);
				if v48 {
					v53 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v70 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					v54 = fla((fp as u64).wrapping_add(14592), 352);
					v55 = fla((fp as u64).wrapping_add(25856), 352);
					i1f9b5cb4b2172045(cx, fp.wrapping_add(37888), v47[0], v47[1], a0, v15, a2, v53[0], v53[1], v53[2], v53[3]);
					v57 = fla((fp as u64).wrapping_add(67072), 352);
					cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(67072), &v47, 352);
					cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(25856), &v47, 352);
					v60 = i1817308504ce928b(cx, fp.wrapping_add(37888), v47[0], v47[1], v54[0], v54[1], v54[2], v54[3]);
					v62 = bsl_r(v47, ceq_r(v60, a4), v45);
					v65 = v62;
					break 'b15;
				} else {
					v65 = v45;
					break 'b15;
				}
			}
			v66 = bsl_r(v33, v65, splat(if false { u32::MAX } else { 0 }));
			v51 = v66;
			break 'b14;
		} else {
			v51 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v51;
}

/// `merge_sketch_items`'s chunk of every lane.
pub(super) unsafe fn i567736dc69aceee3(cx: Cx) {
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
	i67460859dca6a992(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `enc_row`, called.
pub(super) unsafe extern "C" fn i56bf8b4517fefe6a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(add_r(splat(v14 as u32), a1), splat(v16 as u32)), a2)));
	v24 = ldg_u32_o((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words2(v24); let w1 = words2(splat(v16 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
}

