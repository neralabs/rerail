//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5838461e5bc0080e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	ia00a3a82d2e474a1(cx, fp.wrapping_add(45568), v28);
	v97 = (fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = if762121b01fc084b(cx, fp.wrapping_add(45568), v28, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v104 = id2ad57e00e046617(cx, fp.wrapping_add(45568), v28, v100);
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
			v134 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(16u32) as u32), a28);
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
						iae7c591539801342(cx, fp.wrapping_add(45568), v150, v94, v111);
						v156 = (fp as u64).wrapping_add(59904);
						core::ptr::copy((v156 as u64) as *const u8, (v154 as u64) as *mut u8, 208);
						v159 = (((v154.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
						v161 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v162 = ifb8ac3a607b61b54(cx, fp.wrapping_add(45568), v150, v94, v161);
						v163 = ib39a0ed0eafff8b3(cx, fp.wrapping_add(45568), v150, v94, v111);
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
													v224 = ic6f803d37090762e(cx, fp.wrapping_add(45568), v150, v162, v204);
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
									v221 = (words1(v220)[first(&v150) & 15] as u32);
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
											v268 = i5fffa62dcbc0b6df(cx, fp.wrapping_add(47616), v150, v162, v163, v169, v267, v267);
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
										v316 = (words1(v315)[first(&v150) & 15] != 0);
										if v316 {
											v318 = i48298000fb7fcfce(cx, fp.wrapping_add(45568), v150, v162, v163, v169, v289);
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
												v420 = i2b51e8031b51875a(cx, fp.wrapping_add(45568), v368, v162, v163, v169, v369);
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
																					v536 = i5fffa62dcbc0b6df(cx, fp.wrapping_add(47616), v503, v162, v163, v169, v520, v524);
																					v537 = bsl_r(v503, splat(if v536 { u32::MAX } else { 0 }), splat(if v525 { u32::MAX } else { 0 }));
																					v539 = v537;
																					break 'b168;
																				}
																			}
																			v540 = bsl_r(v503, v539, v431);
																			v541 = (words1(v540)[first(&v503) & 15] != 0);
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
												v641 = i4615cba63a7ad5f8(cx, fp.wrapping_add(55296), v568, v639, v159, v569);
												v642 = (fp as u64).wrapping_add(51968);
												i96625400bcb5a3c6(cx, fp.wrapping_add(55296), v568, v639, v641);
												v644 = (fp as u64).wrapping_add(64000);
												if any(&v568) { core::ptr::copy((v644 as u64) as *const u8, (v642 as u64) as *mut u8, 80); }
												v646 = i073121c9cb2082e7(cx, fp.wrapping_add(55296), v568, v642, v569, 0u32);
												v647 = bsl_w(v568, splat64(v646 as u64), v571);
												v649 = (words1((lo::<1, 2>(v647)))[first(&v568) & 15] as i32);
												if any(&v568) { core::ptr::copy((v94 as u64) as *const u8, (v639 as u64) as *mut u8, 176); }
												v651 = i4615cba63a7ad5f8(cx, fp.wrapping_add(55296), v568, v639, v159, v569);
												i96625400bcb5a3c6(cx, fp.wrapping_add(55296), v568, v639, v651);
												if any(&v568) { core::ptr::copy((v644 as u64) as *const u8, (v642 as u64) as *mut u8, 80); }
												v654 = i073121c9cb2082e7(cx, fp.wrapping_add(55296), v568, v642, v569, 1u32);
												v655 = bsl_w(v568, splat64(v654 as u64), v572);
												v657 = (words1((lo::<1, 2>(v655)))[first(&v568) & 15] as u32);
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
													v673 = i2b51e8031b51875a(cx, fp.wrapping_add(45568), v568, v162, v163, v169, v569);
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
																										v888 = i5fffa62dcbc0b6df(cx, fp.wrapping_add(47616), v868, v162, v163, v169, v875, v876);
																										v889 = bsl_r(v868, splat(if v888 { u32::MAX } else { 0 }), splat(if v877 { u32::MAX } else { 0 }));
																										v891 = v889;
																										break 'b224;
																									}
																								}
																								v892 = bsl_r(v868, v891, v684);
																								v893 = (words1(v892)[first(&v868) & 15] != 0);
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
																									v980 = (words1(v944)[first(&v966) & 15] as u32);
																									v981 = (words1(v979)[first(&v966) & 15] as u32);
																									v982 = id9f15bb3b122886e(cx, fp.wrapping_add(45568), v966, v162, v165, v167, v980, v981);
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

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i586a4c07454c97dc(cx: Cx) {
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
	icdbe0cc4d080f0dc(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `phase_enckeys`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58ecac4a1d0e6c85(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v7: u32;
	let mut v13: i64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: i64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v83: u64;
	let mut v85: i64;
	let mut v86: R<2>;
	let mut v89: u64;
	let mut v93: u64;
	let mut v95: i64;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v119: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v154: R<1>;
	let mut v222: R<1>;
	v3 = k;
	v7 = 0u32;
	v13 = 0i64;
	v27 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v28 = a0.wrapping_add(240u64);
	v29 = (((v28 as u64)) as *const u64).read_unaligned();
	v30 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(splat(v27 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v31 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(splat(v27 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v32 = and_r(v31, splat(1));
	v33 = R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-1))));
	v34 = fla((fp as u64).wrapping_add(12288), 32);
	v35 = fla((fp as u64).wrapping_add(13312), 32);
	i7600d70f558a9349(cx, fp.wrapping_add(21504), v3, v28, v33, v32);
	v37 = fla((fp as u64).wrapping_add(26624), 32);
	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(26624), &v3, 32);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(13312), &v3, 32);
	v41 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(20u64)) as *const u8, iota(0), 32);
	v42 = mul_r(v30, splat(128u32 as u32));
	v43 = add_r(v42, splat(128u32 as u32));
	v45 = clt_r(v41, v43);
	v46 = bic_r(v3, v45);
	v47 = bsl_r(v46, v43, v41);
	v49 = cge_r(v42, v47);
	v50 = and_r(v3, v49);
	v51 = bic_r(v3, v50);
	v52 = any(&v51);
	if v52 {
		'b5: {
			v54 = id3089a3a5aef6eef(cx, fp.wrapping_add(21504), v51, splat64(a0 as u64), v34, splat(0u32 as u32));
			v56 = id3089a3a5aef6eef(cx, fp.wrapping_add(21504), v51, splat64(a0 as u64), v34, sub_r(v41, splat(1u32 as u32)));
			v57 = i29ad0da6948802d5(cx, fp.wrapping_add(21504), v51, v54, v56, v41);
			v58 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v60 = cgt_r(v42, splat(0u32 as u32));
			v61 = and_r(v51, v60);
			v62 = bic_r(v51, v60);
			v63 = any(&v61);
			if v63 {
				v67 = id3089a3a5aef6eef(cx, fp.wrapping_add(21504), v61, splat64(a0 as u64), v34, sub_r(v42, splat(1u32 as u32)));
				v70 = v67;
				break 'b5;
			} else {
				v70 = splat64(v13 as u64);
				break 'b5;
			}
		}
		v71 = bsl_w(v62, splat64((0i64 as i64) as u64), v70);
		v72 = fla((fp as u64).wrapping_add(16128), 16);
		v73 = (!0u64);
		v74 = (fp as u64).wrapping_add(22016);
		v75 = v74.wrapping_add(0u64);
		(((v75 as u64)) as *mut u64).write_unaligned(v73);
		v77 = v74.wrapping_add(8u64);
		(((v77 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v79 = (fp as u64).wrapping_add(16640);
		core::ptr::copy((v74 as u64) as *const u8, (v79 as u64) as *mut u8, 16);
		cpy(at((fp as u64).wrapping_add(16128), iota(0), 16), [(v79 as u64); 16], &v51, 16);
		v83 = (((v79.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v85 = (((v79.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v86 = fla((fp as u64).wrapping_add(17152), 16);
		(((v75 as u64)) as *mut u64).write_unaligned(0u64);
		(((v77 as u64)) as *mut i64).write_unaligned(v58);
		v89 = (fp as u64).wrapping_add(17664);
		core::ptr::copy((v74 as u64) as *const u8, (v89 as u64) as *mut u8, 16);
		cpy(at((fp as u64).wrapping_add(17152), iota(0), 16), [(v89 as u64); 16], &v51, 16);
		v93 = (((v89.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v95 = (((v89.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		(v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v51, v42, splat64((9223372036854775807i64 as i64) as u64), splat64(v13 as u64), splat64(v58 as u64), splat64(v13 as u64), v71, splat(v7 as u32), splat(0u32 as u32), splat64(v83 as u64), splat64(v85 as u64), splat64(v93 as u64), splat64(v95 as u64));
		'l6: loop {
			'b11: {
				v110 = any(&v97);
				if v110 {
					v160 = clt_r(v98, v47);
					v161 = and_r(v97, v160);
					v162 = any(&v161);
					if v162 {
						v165 = icfd2dc36d5c9fa36(cx, fp.wrapping_add(21504), v161, a0, v34, v98);
						v167 = lt64s(v165, v99);
						v168 = and_r(v161, v167);
						v169 = bic_r(v161, v167);
						v171 = bsl_w(v169, v99, bsl_w(v168, v165, v100));
						v172 = bsl_w(v161, v171, v99);
						v174 = lt64s(v101, v165);
						v175 = and_r(v161, v174);
						v176 = bic_r(v161, v174);
						v178 = bsl_w(v176, v101, bsl_w(v175, v165, v102));
						v179 = bsl_w(v161, v178, v101);
						v180 = ceq_r(v98, splat(0u32 as u32));
						v183 = orr_r(v180, ne64(v165, v103));
						v184 = and_r(v161, v183);
						v185 = bic_r(v161, v183);
						v187 = bsl_r(v185, splat(0u32 as u32), bsl_r(v184, splat(1u32 as u32), v104));
						v189 = bsl_r(v161, add_r(v105, v187), v105);
						v190 = bsl_w(v161, v165, v103);
						v191 = fla((fp as u64).wrapping_add(18944), 16);
						v192 = fla((fp as u64).wrapping_add(19456), 16);
						ie446cc038d2f6857(cx, fp.wrapping_add(21504), v161, v165, v54, v98, v57);
						v194 = fla((fp as u64).wrapping_add(26112), 16);
						cpyb((fp as u64).wrapping_add(19456), (fp as u64).wrapping_add(26112), &v161, 16);
						cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(19456), &v161, 16);
						v197 = fla((fp as u64).wrapping_add(19968), 16);
						i56ab771ea009f6a4(cx, fp.wrapping_add(21504), v161, v72, v191);
						v199 = fla((fp as u64).wrapping_add(23040), 16);
						cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(23040), &v161, 16);
						cpyb((fp as u64).wrapping_add(16128), (fp as u64).wrapping_add(19968), &v161, 16);
						v203 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v205 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v206 = bsl_w(v161, v203, v106);
						v207 = bsl_w(v161, v205, v107);
						v208 = fla((fp as u64).wrapping_add(20480), 16);
						ief4629231f3990e4(cx, fp.wrapping_add(21504), v161, v86, v191);
						cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(23040), &v161, 16);
						cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(20480), &v161, 16);
						v213 = ld_u64(((fp as u64).wrapping_add(20480).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v215 = ld_u64(((fp as u64).wrapping_add(20480).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v216 = bsl_w(v161, v213, v108);
						v217 = bsl_w(v161, v215, v109);
						v218 = bic_r(v161, v50);
						v219 = any(&v218);
						if v219 {
							v222 = add_r(v98, splat(1u32 as u32));
							(v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v218, v222, v172, v171, v179, v178, v190, v187, v189, v206, v207, v216, v217);
							continue 'l6;
						} else {
							(v112, v113, v114, v115, v116, v117, v118) = (v172, v179, v206, v207, v216, v217, v189);
							break 'b11;
						}
					} else {
						(v112, v113, v114, v115, v116, v117, v118) = (v99, v101, v106, v107, v108, v109, v105);
						break 'b11;
					}
				} else {
					(v112, v113, v114, v115, v116, v117, v118) = (v99, v101, v106, v107, v108, v109, v105);
					break 'b11;
				}
			}
			v119 = (fp as u64).wrapping_add(21504);
			core::ptr::copy((v28 as u64) as *const u8, (v119 as u64) as *mut u8, 104);
			v121 = (fp as u64).wrapping_add(21548);
			v122 = (((v121 as u64)) as *const u32).read_unaligned();
			v124 = add_r(mul_r(splat(2u32 as u32), v33), v32);
			v125 = (fp as u64).wrapping_add(21596);
			v126 = (((v125 as u64)) as *const u32).read_unaligned();
			v130 = add_r(splat(v122 as u32), mul_r(add_r(mul_r(v124, splat(v126 as u32)), v30), splat(64u32 as u32)));
			stg_u64_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v130, 1, v51, v112);
			v134 = add_r(v130, splat(8u32 as u32));
			stg_u64_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v134, 1, v51, v113);
			v138 = add_r(v130, splat(16u32 as u32));
			stg_u64_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v138, 1, v51, v114);
			v142 = add_r(v130, splat(24u32 as u32));
			stg_u64_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v142, 1, v51, v115);
			v146 = add_r(v130, splat(32u32 as u32));
			stg_u64_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v146, 1, v51, v116);
			v150 = add_r(v130, splat(40u32 as u32));
			stg_u64_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v150, 1, v51, v117);
			v154 = add_r(v130, splat(56u32 as u32));
			stg_u32_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v154, 1, v51, v118);
			return ;
		}
	} else {
		return ;
	}
}

/// `named_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i593b46b45515936c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v92: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v38: u64;
	let mut v97: u64;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v98: u64;
	let mut v56: R<2>;
	let mut v99: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v74: R<1>;
	let mut v76: u64;
	let mut v101: u64;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: u32;
	v0 = k;
	v92 = fla((fp as u64).wrapping_add(0), 4);
	v93 = (fp as u64).wrapping_add(0);
	v94 = a3.wrapping_sub(v93);
	v95 = add64(v92, splat64(v94 as u64));
	v15 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v23 = (fp as u64).wrapping_add(7424);
	core::ptr::write_bytes((v23 as u64) as *mut u8, 0, 12);
	(((v23 as u64)) as *mut u32).write_unaligned(v15);
	v26 = (fp as u64).wrapping_add(7428);
	(((v26 as u64)) as *mut u32).write_unaligned(v17);
	v28 = (fp as u64).wrapping_add(7432);
	(((v28 as u64)) as *mut u32).write_unaligned(v19);
	(v31, v32) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v33 = any(&v0);
			if v33 {
				v35 = 0u32;
				'l4: loop {
					v36 = fla((fp as u64).wrapping_add(8448), 4);
					v38 = ((v35 as u64)).wrapping_mul(8u64);
					v97 = v38.wrapping_shl(5u64 as u32);
					v39 = add64(v36, splat64(v97 as u64));
					v40 = (v20 as u32);
					v44 = (((v23.wrapping_add((((v31 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v45 = v44.wrapping_add(v35);
					v46 = i897101ba1ce75b4a(cx, fp.wrapping_add(20480), v0, a0, v40, a2);
					v47 = fla((fp as u64).wrapping_add(17152), 80);
					i0fb6a01d49108bcc(cx, fp.wrapping_add(20480), v0, a0, v46);
					v49 = fla((fp as u64).wrapping_add(29184), 80);
					cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(29184), &v0, 80);
					v51 = i2d34457fe18b1ecb(cx, fp.wrapping_add(20480), v0, v47, a2, splat(v45 as u32));
					{ let v: R<2> = v51; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v97 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v0, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v97 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v97 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v0, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v97 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					if v33 {
						v64 = v35.wrapping_add(1u32);
						if v33 {
							if ((v64 < 4u32)) {
								v35 = v64;
								continue 'l4;
							} else {
								break 'b5;
							}
						} else {
							break 'b5;
						}
					} else {
						break 'b5;
					}
				}
			} else {
				break 'b5;
			}
		}
		'b12: {
			v54 = (v22 as u32);
			v55 = fla((fp as u64).wrapping_add(8448), 4);
			v98 = (fp as u64).wrapping_add(8448);
			v56 = fla((fp as u64).wrapping_add(9472), 4);
			v99 = (fp as u64).wrapping_add(9472);
			v57 = i1530eb9e824971d7(cx, fp.wrapping_add(10752), v0, a0, splat(v54 as u32), v98, v99);
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = any(&v59);
			if v60 {
				v74 = bsl_r(v59, orr_r(v32, splat(1u32.wrapping_shl(v31 as u32) as u32)), v32);
				v76 = ((v31 as u64)).wrapping_mul(4u64);
				v101 = v76.wrapping_shl(5u64 as u32);
				v77 = add64(v95, splat64(v101 as u64));
				v78 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(16 * r))));
				{ let v = v78; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v94 as u64)).wrapping_add((v101 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v59, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v94 as u64)).wrapping_add((v101 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v82 = v74;
				break 'b12;
			} else {
				v82 = v32;
				break 'b12;
			}
		}
		if v33 {
			v84 = v31.wrapping_add(1u32);
			if v33 {
				if ((v84 < 3u32)) {
					(v31, v32) = (v84, v82);
					continue 'l1;
				} else {
					return v82;
				}
			} else {
				return v82;
			}
		} else {
			return v82;
		}
	}
}

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5951b47921b56664(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v42: i32;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v42 = v37.wrapping_add(v40.wrapping_mul((8i64 as i32)));
	v43 = (v42 as u32);
	v45 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v47 = and_r((lo::<1, 2>(a2)), splat(v33 as u32));
	(v49, v50, v51, v52) = (v3, v47, splat(v10 as u32), v8);
	'l1: loop {
		'b6: {
			v54 = add_r(splat(v43 as u32), mul_r(splat(8u32 as u32), v50));
			v57 = ld_u32(base_on(&v49, 0u64.wrapping_add((v18 as u64))), ix_on(v49, v54), 1);
			v59 = ceq_r(v57, splat(0u32 as u32));
			v60 = and_r(v49, v59);
			v61 = bsl_r(v60, splat(4294967295u32 as u32), v51);
			v62 = orr_r(v52, v60);
			v63 = bic_r(v49, v62);
			v64 = any(&v63);
			if v64 {
				'b7: {
					v66 = sub_r(v57, splat(1u32 as u32));
					v67 = add_r(v54, splat(4u32 as u32));
					v70 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v63, v67), 1);
					v71 = ceq_r(v70, v45);
					v73 = and_r(v71, cge_r(v66, splat(v24 as u32)));
					v75 = and_r(v73, clt_r(v66, splat(v29 as u32)));
					v76 = v75;
					v77 = and_r(v63, v76);
					v78 = any(&v77);
					if v78 {
						v87 = i7d629d04d7e0cb6c(cx, fp.wrapping_add(4096), v77, a0, sub_r(v66, splat(v24 as u32)), a1);
						v88 = bsl_r(v77, v87, v75);
						v91 = v88;
						break 'b7;
					} else {
						v91 = v75;
						break 'b7;
					}
				}
				v92 = v91;
				v93 = and_r(v63, v92);
				v94 = bsl_r(v93, v66, v61);
				v95 = orr_r(v62, v93);
				(v81, v82) = (v95, v94);
				break 'b6;
			} else {
				(v81, v82) = (v62, v61);
				break 'b6;
			}
		}
		v83 = bic_r(v49, v81);
		v84 = any(&v83);
		if v84 {
			v98 = and_r(add_r(v50, splat(1u32 as u32)), splat(v33 as u32));
			if v84 {
				(v49, v50, v51, v52) = (v83, v98, v82, v81);
				continue 'l1;
			} else {
				return v82;
			}
		} else {
			return v82;
		}
	}
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c4b76ea03583da(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64_o(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 1]))), v30);
				v58 = i6b17791b47469065(cx, fp.wrapping_add(7680), v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = ia0224d9c80bdc96d(cx, fp.wrapping_add(0), v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59d6e86e72fbef9e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	v1 = k;
	v8 = icb54d0dec0cf0364(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
	v10 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = i87df82386315fa53(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v10, ((v8 as u32)), 0u32, 1u32, a3);
	v14 = clt_r(v12, splat(1u32 as u32));
	v15 = bic_r(v1, v14);
	return bsl_r(v15, v12, splat(1u32 as u32));
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59dad24ffa526004(cx: Cx) {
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
	ib0a6ec59edb3e794(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a08dd6de253609e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v17: i64;
	let mut v19: u32;
	let mut v31: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = 0i64;
		v19 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v19 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v23 = fla((fp as u64).wrapping_add(7936), 352);
			v24 = fla((fp as u64).wrapping_add(19200), 352);
			i6b4740961ec64ecd(cx, fp.wrapping_add(31232), v0, a0, v19, 0u32, a1, 1u32, a2);
			v26 = fla((fp as u64).wrapping_add(60928), 352);
			cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(19200), &v0, 352);
			v29 = i85411455be2e16af(cx, fp.wrapping_add(31232), v0, v23);
			(v33, v34, v35, v36, v37, v38, v39, v40) = (v0, v29, splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v41 = any(&v33);
					if v41 {
						v49 = cne_r(v34, splat(4294967295u32 as u32));
						v50 = and_r(v33, v49);
						v51 = any(&v50);
						if v51 {
							'b12: {
								v54 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(40960), v50, splat64(a0 as u64), splat(v19 as u32), v34);
								v55 = fla((fp as u64).wrapping_add(37632), 80);
								i13449615d9048c8f(cx, fp.wrapping_add(40960), v50, splat64(a0 as u64), v54);
								v57 = fla((fp as u64).wrapping_add(49664), 80);
								cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v50, 80);
								v59 = i2d34457fe18b1ecb(cx, fp.wrapping_add(40960), v50, v55, v34, splat(2u32 as u32));
								v60 = bsl_w(v50, v59, v35);
								v61 = eq64(v60, a3);
								v62 = v61;
								v63 = and_r(v50, v62);
								v64 = any(&v63);
								if v64 {
									v67 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(40960), v63, splat64(a0 as u64), splat(v19 as u32), v34);
									i13449615d9048c8f(cx, fp.wrapping_add(40960), v63, splat64(a0 as u64), v67);
									cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v63, 80);
									v70 = i2d34457fe18b1ecb(cx, fp.wrapping_add(40960), v63, v55, v34, splat(3u32 as u32));
									v71 = bsl_w(v63, v70, v36);
									v73 = bsl_r(v63, eq64(v71, a4), v61);
									(v76, v77) = (v73, v71);
									break 'b12;
								} else {
									(v76, v77) = (v61, v36);
									break 'b12;
								}
							}
							'b15: {
								v78 = v76;
								v79 = and_r(v50, v78);
								v80 = any(&v79);
								if v80 {
									v82 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(40960), v79, splat64(a0 as u64), splat(v19 as u32), v34);
									i13449615d9048c8f(cx, fp.wrapping_add(40960), v79, splat64(a0 as u64), v82);
									cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v79, 80);
									v85 = i2d34457fe18b1ecb(cx, fp.wrapping_add(40960), v79, v55, v34, splat(4u32 as u32));
									v86 = bsl_w(v79, v85, v37);
									v89 = bsl_r(v79, eq64(v86, splat64(((a5 as i64)) as u64)), v76);
									(v92, v93) = (v89, v86);
									break 'b15;
								} else {
									(v92, v93) = (v76, v37);
									break 'b15;
								}
							}
							'b18: {
								v94 = v92;
								v95 = and_r(v50, v94);
								v96 = any(&v95);
								if v96 {
									v98 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(40960), v95, splat64(a0 as u64), splat(v19 as u32), v34);
									i13449615d9048c8f(cx, fp.wrapping_add(40960), v95, splat64(a0 as u64), v98);
									cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v95, 80);
									v101 = i2d34457fe18b1ecb(cx, fp.wrapping_add(40960), v95, v55, v34, splat(5u32 as u32));
									v102 = bsl_w(v95, v101, v38);
									v104 = bsl_r(v95, (lo::<1, 2>(v102)), v39);
									v105 = orr_r(v40, v95);
									(v108, v109, v110) = (v105, v102, v104);
									break 'b18;
								} else {
									(v108, v109, v110) = (v40, v38, v39);
									break 'b18;
								}
							}
							v111 = bic_r(v50, v108);
							v112 = any(&v111);
							if v112 {
								v114 = i85411455be2e16af(cx, fp.wrapping_add(31232), v111, v23);
								(v33, v34, v35, v36, v37, v38, v39, v40) = (v111, v114, v60, v77, v93, v109, v110, v108);
								continue 'l4;
							} else {
								(v43, v44) = (v108, v110);
								break 'b9;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b9;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b9;
					}
				}
				v45 = bic_r(v0, v43);
				v46 = bsl_r(v45, splat(4294967295u32 as u32), v44);
				v31 = v46;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a15f3b598acf6f4(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i5f5d8c538983425e(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v61, v86, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a2d84adae78a425(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v7: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v111: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: R<1>;
	let mut v134: R<1>;
	v7 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(24064), v7);
	v57 = (fp as u64).wrapping_add(40960);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = if762121b01fc084b(cx, fp.wrapping_add(24064), v7, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = id2ad57e00e046617(cx, fp.wrapping_add(24064), v7, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v7, v101);
			v103 = bic_r(v7, v102);
			v104 = any(&v103);
			if v104 {
				v106 = (fp as u64).wrapping_add(19968);
				v108 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v109 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24064), v103, v54, v108);
				v111 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v113 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v114 = (fp as u64).wrapping_add(21504);
				i5e8a8960bd849dd8(cx, fp.wrapping_add(24064), v103, v68, v109, 0u64, 2u32, v111, v113);
				v116 = (fp as u64).wrapping_add(27136);
				core::ptr::copy((v116 as u64) as *const u8, (v114 as u64) as *mut u8, 48);
				core::ptr::copy((v114 as u64) as *const u8, (v106 as u64) as *mut u8, 48);
				v119 = id7b351f63bba049f(cx, fp.wrapping_add(24064), v103, v106, v94);
				v121 = ceq_r(v119, R([vdupq_n_u32(0); 1]));
				v122 = and_r(v103, v121);
				v123 = orr_r(v102, v122);
				v124 = bic_r(v103, v123);
				v125 = any(&v124);
				if v125 {
					v129 = (((v68.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v130 = ifb8ac3a607b61b54(cx, fp.wrapping_add(24064), v124, v54, v129);
					v132 = { let b = bits(&v124); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v130.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					v134 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v132));
					stg_u32_o((0u64.wrapping_add((v130 as u64))) as *mut u8, v134, 1, v124, v94);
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

/// `runs_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a356d9d718bd6ab(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v14 = mul_r(splat(4u32 as u32), a1);
	v19 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v23 = { let a = at(0u64.wrapping_add((v11 as u64)), v19, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v2); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return ceq_r(v23, add_r(a1, splat(1u32 as u32)));
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a3e46525b6350b0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = i922f5364bad5fde4(cx, fp.wrapping_add(2048), v2, a0, add64(v9, splat64(((a2 as u64)) as u64)), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a6d083c134d4f87(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(3584);
		core::ptr::copy((a2 as u64) as *const u8, (v18 as u64) as *mut u8, 472);
		v20 = (fp as u64).wrapping_add(3804);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = bsl_r(v1, { let w0 = words1(a3); let w1 = words1(splat(v21 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v24 = add_r(splat(v17 as u32), mul_r(splat(8u32 as u32), a3));
		v26 = add64(splat64(v15 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = cge_r(v22, splat(v27 as u32));
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = (fp as u64).wrapping_add(20224);
			core::ptr::copy((v18 as u64) as *const u8, (v33 as u64) as *mut u8, 472);
			v35 = i30db179e40aee824(cx, fp.wrapping_add(36352), v30, a0, v33, v22);
			v36 = add_r(v35, splat(4u32 as u32));
			v39 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v36), 1);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = v18.wrapping_add(232u64);
			v50 = (((v20 as u64)) as *const u32).read_unaligned();
			v51 = bsl_r(v46, { let w0 = words1(a3); let w1 = words1(splat(v50 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v52 = v18.wrapping_add(56u64);
			v53 = cat_w(v22, R([vdupq_n_u32(0); 1]));
			v55 = add64(splat64(v52 as u64), mul64(v53, splat64(32u64 as u64)));
			v56 = v18.wrapping_add(16u64);
			v59 = ldg_u32_o((0u64.wrapping_add((v56 as u64))) as *const u8, ix_on(v46, v22), 4);
			v60 = ia8bf4bbd6aff51c0(cx, fp.wrapping_add(19968), v46, splat64(v49 as u64), v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	stg_u64_o((0u64.wrapping_add((v15 as u64))) as *mut u8, v24, 1, v1, v64);
	return ;
}

