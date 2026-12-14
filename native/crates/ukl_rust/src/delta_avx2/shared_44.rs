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
pub(super) unsafe fn i7e885babdb9c3612(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v34: R<1>;
	let mut v94: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v102: R<2>;
	let mut v103: u64;
	let mut v105: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v134: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v139: R<1>;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v151: u64;
	let mut v152: u64;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v170: u32;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v172: u32;
	let mut v175: u32;
	let mut v179: u32;
	let mut v183: u32;
	let mut v221: R<1>;
	let mut v242: u32;
	let mut v213: u32;
	let mut v217: u32;
	let mut v218: bool;
	let mut v224: u64;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v244: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v250: bool;
	let mut v230: bool;
	let mut v231: R<1>;
	let mut v234: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v266: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v276: u32;
	let mut v280: u32;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v303: u32;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v305: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: bool;
	let mut v290: u32;
	let mut v322: u32;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v390: u32;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v392: u32;
	let mut v395: u64;
	let mut v396: u32;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v295: u32;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v413: u32;
	let mut v431: R<1>;
	let mut v432: u32;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v444: u32;
	let mut v447: u32;
	let mut v451: u32;
	let mut v455: u32;
	let mut v648: R<1>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v654: R<1>;
	let mut v656: R<1>;
	let mut v658: R<1>;
	let mut v660: R<1>;
	let mut v662: R<1>;
	let mut v343: u64;
	let mut v344: u32;
	let mut v423: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v490: bool;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v349: u32;
	let mut v350: bool;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v492: bool;
	let mut v665: R<1>;
	let mut v666: u32;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v706: R<1>;
	let mut v707: bool;
	let mut v355: u32;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v639: u32;
	let mut v685: u32;
	let mut v688: u32;
	let mut v692: u32;
	let mut v696: u32;
	let mut v1092: u64;
	let mut v1093: R<1>;
	let mut v1120: u64;
	let mut v1125: u64;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v495: R<1>;
	let mut v496: u32;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v735: R<1>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v738: R<2>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v753: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v512: u32;
	let mut v513: u32;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v755: bool;
	let mut v1148: u64;
	let mut v1149: u32;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1155: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v1084: u32;
	let mut v376: u64;
	let mut v377: u32;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v538: bool;
	let mut v758: R<1>;
	let mut v759: u32;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v773: u32;
	let mut v778: u32;
	let mut v782: u32;
	let mut v783: u32;
	let mut v784: u32;
	let mut v382: u32;
	let mut v631: u32;
	let mut v544: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v560: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v812: bool;
	let mut v595: u64;
	let mut v597: u32;
	let mut v598: u64;
	let mut v602: u32;
	let mut v603: u64;
	let mut v607: u32;
	let mut v608: bool;
	let mut v611: R<1>;
	let mut v565: R<1>;
	let mut v804: R<1>;
	let mut v805: bool;
	let mut v815: u64;
	let mut v817: u32;
	let mut v820: R<1>;
	let mut v821: u32;
	let mut v822: R<1>;
	let mut v628: R<1>;
	let mut v618: u64;
	let mut v622: u32;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v570: R<1>;
	let mut v1076: u32;
	let mut v823: bool;
	let mut v629: R<1>;
	let mut v575: R<1>;
	let mut v851: bool;
	let mut v825: R<1>;
	let mut v580: R<1>;
	let mut v855: R<1>;
	let mut v858: R<1>;
	let mut v826: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v840: u64;
	let mut v841: u32;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: u32;
	let mut v846: R<1>;
	let mut v847: u32;
	let mut v849: R<1>;
	let mut v585: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v886: R<1>;
	let mut v888: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v590: R<1>;
	let mut v593: R<1>;
	let mut v905: bool;
	let mut v908: R<1>;
	let mut v910: R<1>;
	let mut v915: bool;
	let mut v871: u32;
	let mut v878: R<1>;
	let mut v1042: R<1>;
	let mut v917: u64;
	let mut v919: u64;
	let mut v923: u32;
	let mut v924: u64;
	let mut v926: u32;
	let mut v927: bool;
	let mut v930: R<1>;
	let mut v875: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v1030: R<1>;
	let mut v1031: u32;
	let mut v947: R<1>;
	let mut v937: u64;
	let mut v941: u32;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: bool;
	let mut v882: u32;
	let mut v1032: R<1>;
	let mut v1035: R<1>;
	let mut v1040: R<1>;
	let mut v948: R<1>;
	let mut v951: R<1>;
	let mut v953: R<1>;
	let mut v959: R<1>;
	let mut v1050: u32;
	let mut v960: bool;
	let mut v1058: R<1>;
	let mut v1060: R<2>;
	let mut v1061: R<1>;
	let mut v1071: bool;
	let mut v965: R<1>;
	let mut v967: R<1>;
	let mut v975: R<1>;
	let mut v977: R<1>;
	let mut v985: R<1>;
	let mut v987: R<1>;
	let mut v995: R<1>;
	let mut v997: R<1>;
	let mut v1005: R<1>;
	let mut v1007: R<1>;
	let mut v1015: R<1>;
	let mut v1017: R<1>;
	let mut v1023: R<1>;
	let mut v1025: R<1>;
	v34 = k;
	v94 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v97 = (((a3 as u64)) as *const u32).read_unaligned();
	v98 = (fp as u64).wrapping_add(7936);
	v99 = (fp as u64).wrapping_add(66560);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(49664), v34, v98.wrapping_sub(v99));
	v102 = fla((fp as u64).wrapping_add(7936), 176);
	v103 = (l64(v102)[first(&v34) & 7] as u64);
	core::ptr::copy((v103 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	v105 = i1589d6829c219f01(cx, fp.wrapping_add(49664), v34, a27);
	if ((v105 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v109 = i31c96e1c255d59d3(cx, fp.wrapping_add(49664), v34, v105);
			v113 = a1.wrapping_add((((v105.wrapping_mul(v94) as u64)).wrapping_mul(4u64)));
			v116 = a2.wrapping_add(((v105.wrapping_mul(v96) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = a4.wrapping_add(v122);
			v124 = a5.wrapping_add(v122);
			v125 = v124.wrapping_add(360u64);
			v126 = (((v125 as u64)) as *const u32).read_unaligned();
			v127 = (v126 != 0u32);
			if v127 {
				v134 = v127;
				break 'b5;
			} else {
				v131 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v132 = (v131 != 0u32);
				v134 = v132;
				break 'b5;
			}
		}
		if v134 {
			return ;
		} else {
			v139 = add_r(splat(a27.wrapping_sub(v109).wrapping_mul(8u32) as u32), a28);
			v144 = (((v123.wrapping_add((((0u32.wrapping_add(v97) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v146 = cge_r(v139, splat(v144 as u32));
			v147 = and_r(v34, v146);
			v148 = bic_r(v34, v147);
			v149 = any(&v148);
			if v149 {
				'b14: {
					v151 = (fp as u64).wrapping_add(26880);
					v152 = (fp as u64).wrapping_add(64512);
					i0c73697db03e7cb2(cx, fp.wrapping_add(49664), v148, v98, v116, v151.wrapping_sub(v152));
					v155 = fla((fp as u64).wrapping_add(26880), 216);
					v156 = (l64(v155)[first(&v148) & 7] as u64);
					core::ptr::copy((v156 as u64) as *const u8, (v151 as u64) as *mut u8, 216);
					v159 = (((v151.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v161 = (((v113.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v162 = i3da52405010071fc(cx, fp.wrapping_add(49664), v148, v98, v161);
					v163 = ibf045d5b01ad2e6b(cx, fp.wrapping_add(49664), v148, v98, v116);
					v165 = (((v162.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v166 = v162.wrapping_add(536u64);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					if v149 {
						if ((0u32 < v163)) {
							v170 = 0u32;
							'l15: loop {
								'b25: {
									v172 = 2560u32.wrapping_add(24u32.wrapping_mul(v170));
									v175 = (((v162.wrapping_add(((v172 as u64))) as u64)) as *const u32).read_unaligned();
									v179 = (((v162.wrapping_add(((v172.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v183 = (((v162.wrapping_add(((v172.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v183 == 0u32)) {
										if ((v179 > 0u32)) {
											v213 = (((v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v175)) as u64))) as u64)) as *const u32).read_unaligned();
											v217 = (((v162.wrapping_add(((v213.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v218 = (v217 != 0u32);
											if v218 {
												v230 = i3ce3ad7665636a95(cx, fp.wrapping_add(49664), v148, v162, v213);
												v231 = bsl_r(v148, splat(if v230 { u32::MAX } else { 0 }), splat(if v218 { u32::MAX } else { 0 }));
												v221 = v231;
												break 'b25;
											} else {
												v221 = splat(if v218 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v221 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v221 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v224 = v162.wrapping_add(((v172.wrapping_add(8u32) as u64)));
								v225 = v221;
								v226 = bic_r(v148, v225);
								(((v224 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32)))[last(&v148)] as u32));
								if v149 {
									v234 = v170.wrapping_add(1u32);
									if v149 {
										if ((v234 < v163)) {
											v170 = v234;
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
					v186 = v162.wrapping_add(524u64);
					v187 = (((v186 as u64)) as *const u32).read_unaligned();
					v188 = v187.wrapping_add(7u32);
					v191 = ((v188 & ((!7u32)))).wrapping_add(0u32);
					v192 = (fp as u64).wrapping_add(39168);
					v193 = (fp as u64).wrapping_add(52736);
					ic89d851228c9511f(cx, fp.wrapping_add(49664), v148, v162, v163, v165, v191, v192.wrapping_sub(v193));
					v196 = fla((fp as u64).wrapping_add(39168), 24);
					v197 = (l64(v196)[first(&v148) & 7] as u64);
					core::ptr::copy((v197 as u64) as *const u8, (v192 as u64) as *mut u8, 24);
					i1b1e24dec48fdc97(cx, fp.wrapping_add(49664), v148, v192);
					if v149 {
						if ((0u32 < v163)) {
							v242 = 0u32;
							'l26: loop {
								'b40: {
									v244 = 2560u32.wrapping_add(24u32.wrapping_mul(v242));
									v247 = v162.wrapping_add(((v244.wrapping_add(8u32) as u64)));
									v248 = (((v247 as u64)) as *const u32).read_unaligned();
									v250 = (((v248 & 1u32)) != 0u32);
									if v250 {
										v260 = v162.wrapping_add(((v244 as u64)));
										v261 = (((v260 as u64)) as *const u32).read_unaligned();
										v266 = (((v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v261)) as u64))) as u64)) as *const u32).read_unaligned();
										v270 = (((v162.wrapping_add(((v266.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v271 = (((v260 as u64)) as *const u32).read_unaligned();
										v276 = (((v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v271)) as u64))) as u64)) as *const u32).read_unaligned();
										v280 = (((v162.wrapping_add(((v276.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v281 = i7b798359dfffa64e(cx, fp.wrapping_add(49664), v148, v192, v270, v280, true);
										v282 = bsl_r(v148, v281, splat(if v250 { u32::MAX } else { 0 }));
										v285 = v282;
										break 'b40;
									} else {
										v285 = splat(if v250 { u32::MAX } else { 0 });
										break 'b40;
									}
								}
								'b53: {
									v286 = v285;
									v287 = and_r(v148, v286);
									v288 = any(&v287);
									if v288 {
										v290 = (((v247 as u64)) as *const u32).read_unaligned();
										(((v247 as u64)) as *mut u32).write_unaligned(((v290 | 2u32)));
										break 'b53;
									} else {
										break 'b53;
									}
								}
								if v149 {
									v295 = v242.wrapping_add(1u32);
									if v149 {
										if ((v295 < v163)) {
											v242 = v295;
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
					if v149 {
						if ((0u32 < v163)) {
							v303 = 0u32;
							'l41: loop {
								'b54: {
									v305 = 2560u32.wrapping_add(24u32.wrapping_mul(v303));
									v308 = v162.wrapping_add(((v305.wrapping_add(12u32) as u64)));
									v309 = (((v308 as u64)) as *const u32).read_unaligned();
									v310 = (v309 == 0u32);
									if v310 {
										v322 = (((v162.wrapping_add(((v305.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v324 = bsl_r(v148, splat(if ((v322 > 0u32)) { u32::MAX } else { 0 }), splat(if v310 { u32::MAX } else { 0 }));
										v327 = v324;
										break 'b54;
									} else {
										v327 = splat(if v310 { u32::MAX } else { 0 });
										break 'b54;
									}
								}
								'b69: {
									v328 = v327;
									v329 = and_r(v148, v328);
									v330 = any(&v329);
									if v330 {
										v332 = i73c2fe7b3a51e646(cx, fp.wrapping_add(49664), v329, v192, v303);
										v333 = bsl_r(v329, v332, v327);
										v336 = v333;
										break 'b69;
									} else {
										v336 = v327;
										break 'b69;
									}
								}
								'b86: {
									v337 = v336;
									v338 = and_r(v148, v337);
									v339 = any(&v338);
									if v339 {
										v343 = v162.wrapping_add(((v305.wrapping_add(8u32) as u64)));
										v344 = (((v343 as u64)) as *const u32).read_unaligned();
										(((v343 as u64)) as *mut u32).write_unaligned(((v344 | 8u32)));
										break 'b86;
									} else {
										break 'b86;
									}
								}
								'b106: {
									v349 = (((v308 as u64)) as *const u32).read_unaligned();
									v350 = (v349 == 0u32);
									if v350 {
										v355 = (((v162.wrapping_add(((v305.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v357 = bsl_r(v148, splat(if ((v355 > 0u32)) { u32::MAX } else { 0 }), splat(if v350 { u32::MAX } else { 0 }));
										v360 = v357;
										break 'b106;
									} else {
										v360 = splat(if v350 { u32::MAX } else { 0 });
										break 'b106;
									}
								}
								'b124: {
									v361 = v360;
									v362 = and_r(v148, v361);
									v363 = any(&v362);
									if v363 {
										v365 = i1baee55d1498946d(cx, fp.wrapping_add(49664), v362, v192, v303);
										v366 = bsl_r(v362, v365, v360);
										v369 = v366;
										break 'b124;
									} else {
										v369 = v360;
										break 'b124;
									}
								}
								'b142: {
									v370 = v369;
									v371 = and_r(v148, v370);
									v372 = any(&v371);
									if v372 {
										v376 = v162.wrapping_add(((v305.wrapping_add(8u32) as u64)));
										v377 = (((v376 as u64)) as *const u32).read_unaligned();
										(((v376 as u64)) as *mut u32).write_unaligned(((v377 | 16u32)));
										break 'b142;
									} else {
										break 'b142;
									}
								}
								if v149 {
									v382 = v303.wrapping_add(1u32);
									if v149 {
										if ((v382 < v163)) {
											v303 = v382;
											continue 'l41;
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
				'b52: {
					if v149 {
						if ((0u32 < v163)) {
							v390 = 0u32;
							'l55: loop {
								'b70: {
									v392 = 2560u32.wrapping_add(24u32.wrapping_mul(v390));
									v395 = v162.wrapping_add(((v392.wrapping_add(8u32) as u64)));
									v396 = (((v395 as u64)) as *const u32).read_unaligned();
									if ((((v396 & 8u32)) != 0u32)) {
										(((v162.wrapping_add(((v392.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b70;
									} else {
										v413 = (((v395 as u64)) as *const u32).read_unaligned();
										if ((((v413 & 16u32)) != 0u32)) {
											(((v162.wrapping_add(((v392.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(12u32);
											break 'b70;
										} else {
											break 'b70;
										}
									}
								}
								if v149 {
									v423 = v390.wrapping_add(1u32);
									if v149 {
										if ((v423 < v163)) {
											v390 = v423;
											continue 'l55;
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
				'b66: {
					i1b1e24dec48fdc97(cx, fp.wrapping_add(49664), v148, v192);
					if v149 {
						if ((0u32 < v163)) {
							(v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v148, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l73: loop {
								'b89: {
									v444 = 2560u32.wrapping_add(24u32.wrapping_mul(v432));
									v447 = (((base_on(&v431, (v162.wrapping_add(((v444 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v451 = (((base_on(&v431, (v162.wrapping_add(((v444.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v455 = (((base_on(&v431, (v162.wrapping_add(((v444.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v455 != 0u32)) {
										(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
										break 'b89;
									} else {
										v490 = any(&v431);
										if v490 {
											v492 = i61057dfb34fda0ec(cx, fp.wrapping_add(49664), v431, v192, v432);
											if v490 {
												if ((0u32 < v451)) {
													(v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506) = (v431, 0u32, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
													'l119: loop {
														'b143: {
															'b137: {
																v512 = (((base_on(&v495, (v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v447.wrapping_add(v496))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v513 = i740194416c03d641(cx, fp.wrapping_add(49664), v495, v162, v512);
																if v492 {
																	if ((v513 == 3u32)) {
																		(v520, v521, v522, v523, v524, v525, v526, v527, v528, v529) = (v497, v498, v499, v500, v501, v502, v503, v504, v505, v506);
																		break 'b143;
																	} else {
																		break 'b137;
																	}
																} else {
																	break 'b137;
																}
															}
															v538 = any(&v495);
															if v538 {
																'b161: {
																	if ((v513 == 0u32)) {
																		v544 = bsl_r(v495, add_r(v497, splat(1u32 as u32)), v497);
																		(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v544, v498, v499, v500, v501, v502, v503, v504, v505);
																		break 'b161;
																	} else {
																		if ((v513 == 1u32)) {
																			v560 = bsl_r(v495, add_r(v498, splat(1u32 as u32)), v498);
																			(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v560, v499, v500, v501, v502, v503, v504, v505);
																			break 'b161;
																		} else {
																			if ((v513 == 2u32)) {
																				v565 = bsl_r(v495, add_r(v499, splat(1u32 as u32)), v499);
																				(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v565, v500, v501, v502, v503, v504, v505);
																				break 'b161;
																			} else {
																				if ((v513 == 3u32)) {
																					v570 = bsl_r(v495, add_r(v500, splat(1u32 as u32)), v500);
																					(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v570, v501, v502, v503, v504, v505);
																					break 'b161;
																				} else {
																					if ((v513 == 4u32)) {
																						v575 = bsl_r(v495, add_r(v501, splat(1u32 as u32)), v501);
																						(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v575, v502, v503, v504, v505);
																						break 'b161;
																					} else {
																						if ((v513 == 5u32)) {
																							v580 = bsl_r(v495, add_r(v502, splat(1u32 as u32)), v502);
																							(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v580, v503, v504, v505);
																							break 'b161;
																						} else {
																							if ((v513 == 6u32)) {
																								v585 = bsl_r(v495, add_r(v503, splat(1u32 as u32)), v503);
																								(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v502, v585, v504, v505);
																								break 'b161;
																							} else {
																								if ((v513 == 7u32)) {
																									v590 = bsl_r(v495, add_r(v504, splat(1u32 as u32)), v504);
																									(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v502, v503, v590, v505);
																									break 'b161;
																								} else {
																									v593 = bsl_r(v495, add_r(v505, splat(1u32 as u32)), v505);
																									(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v502, v503, v504, v593);
																									break 'b161;
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
																'b180: {
																	v557 = (v513 == 2u32);
																	if v557 {
																		'b186: {
																			v595 = (fp as u64).wrapping_add(49664);
																			core::ptr::copy((v192 as u64) as *const u8, (v595 as u64) as *mut u8, 24);
																			v597 = v512.wrapping_add(48u32);
																			v598 = (((v595 as u64)) as *const u64).read_unaligned();
																			v602 = (((v598.wrapping_add(((v597.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v603 = (((v595 as u64)) as *const u64).read_unaligned();
																			v607 = (((v603.wrapping_add(((v512.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v608 = (v602 == v607);
																			if v608 {
																				v628 = splat(if v608 { u32::MAX } else { 0 });
																				break 'b186;
																			} else {
																				v618 = (((v595 as u64)) as *const u64).read_unaligned();
																				v622 = (((v618.wrapping_add(((v597.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v625 = i7b798359dfffa64e(cx, fp.wrapping_add(52224), v495, v595, v602, v607, ((((v622 & 255u32)) == 255u32)));
																				v626 = bsl_r(v495, v625, splat(if v608 { u32::MAX } else { 0 }));
																				v628 = v626;
																				break 'b186;
																			}
																		}
																		v629 = bsl_r(v495, v628, splat(if v557 { u32::MAX } else { 0 }));
																		v611 = v629;
																		break 'b180;
																	} else {
																		v611 = splat(if v557 { u32::MAX } else { 0 });
																		break 'b180;
																	}
																}
																v612 = v611;
																v613 = and_r(v495, v612);
																v615 = bsl_r(v613, add_r(v506, splat(1u32 as u32)), v506);
																(v520, v521, v522, v523, v524, v525, v526, v527, v528, v529) = (v548, v549, v550, v551, v552, v553, v554, v555, v556, v615);
																break 'b143;
															} else {
																(v520, v521, v522, v523, v524, v525, v526, v527, v528, v529) = (v497, v498, v499, v500, v501, v502, v503, v504, v505, v506);
																break 'b143;
															}
														}
														v530 = bic_r(v495, v147);
														v531 = any(&v530);
														if v531 {
															v631 = v496.wrapping_add(1u32);
															if v531 {
																if ((v631 < v451)) {
																	(v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506) = (v530, v631, v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
																	continue 'l119;
																} else {
																	(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
																	break 'b89;
																}
															} else {
																(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
																break 'b89;
															}
														} else {
															(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
															break 'b89;
														}
													}
												} else {
													(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
													break 'b89;
												}
											} else {
												(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
												break 'b89;
											}
										} else {
											(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
											break 'b89;
										}
									}
								}
								v486 = bic_r(v431, v147);
								v487 = any(&v486);
								if v487 {
									v639 = v432.wrapping_add(1u32);
									if v487 {
										if ((v639 < v163)) {
											(v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v486, v639, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485);
											continue 'l73;
										} else {
											(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v476, v477, v478, v479, v480, v481, v482, v483, v485, v484);
											break 'b66;
										}
									} else {
										(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v476, v477, v478, v479, v480, v481, v482, v483, v485, v484);
										break 'b66;
									}
								} else {
									(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v476, v477, v478, v479, v480, v481, v482, v483, v485, v484);
									break 'b66;
								}
							}
						} else {
							(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b66;
						}
					} else {
						(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b66;
					}
				}
				v468 = bic_r(v148, v147);
				v469 = any(&v468);
				if v469 {
					'b94: {
						v648 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v458));
						v650 = add_r(v648, mul_r(splat(4u32 as u32), v459));
						v652 = add_r(v650, mul_r(splat(4u32 as u32), v460));
						v654 = add_r(v652, mul_r(splat(4u32 as u32), v461));
						v656 = add_r(v654, mul_r(splat(4u32 as u32), v462));
						v658 = add_r(v656, mul_r(splat(4u32 as u32), v463));
						v660 = add_r(v658, mul_r(splat(4u32 as u32), v464));
						v662 = add_r(v660, mul_r(splat(4u32 as u32), v465));
						if v469 {
							if ((0u32 < v163)) {
								(v665, v666, v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v468, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v466, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l103: loop {
									'b120: {
										v685 = 2560u32.wrapping_add(24u32.wrapping_mul(v666));
										v688 = (((base_on(&v665, (v162.wrapping_add(((v685 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v692 = (((base_on(&v665, (v162.wrapping_add(((v685.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v696 = (((base_on(&v665, (v162.wrapping_add(((v685.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v696 != 0u32)) {
											v735 = bsl_r(v665, add_r(v667, splat(1u32 as u32)), v667);
											v736 = i42710cde87214403(cx, fp.wrapping_add(49664), v665, v98, v159, v666, 0u32);
											v737 = lo::<1, 2>(v736);
											v738 = i42710cde87214403(cx, fp.wrapping_add(49664), v665, v98, v159, v666, 1u32);
											v739 = lo::<1, 2>(v738);
											v740 = ceq_r(v668, splat(0u32 as u32));
											v742 = orr_r(v740, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v737.0[r]), vreinterpretq_s32_u32(v669.0[r])) }]));
											v743 = ceq_r(v737, v669);
											v747 = orr_r(v742, and_r(v743, clt_r(v739, v670)));
											v748 = and_r(v665, v747);
											v749 = bsl_r(v748, v737, v669);
											v750 = bsl_r(v748, v739, v670);
											v751 = bsl_r(v748, splat(v696 as u32), v668);
											(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v735, v751, v749, v750, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
											break 'b120;
										} else {
											v753 = any(&v665);
											if v753 {
												v755 = i61057dfb34fda0ec(cx, fp.wrapping_add(49664), v665, v192, v666);
												if v753 {
													if ((0u32 < v692)) {
														(v758, v759, v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772) = (v665, 0u32, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
														'l148: loop {
															'b175: {
																'b166: {
																	v773 = v688.wrapping_add(v759);
																	v778 = (((base_on(&v758, (v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v773)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v782 = (((base_on(&v758, (v162.wrapping_add(((v778.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v783 = v778.wrapping_add(48u32);
																	v784 = i740194416c03d641(cx, fp.wrapping_add(49664), v758, v162, v778);
																	if v755 {
																		if ((v784 == 3u32)) {
																			(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772);
																			break 'b175;
																		} else {
																			break 'b166;
																		}
																	} else {
																		break 'b166;
																	}
																}
																v812 = any(&v758);
																if v812 {
																	v815 = (v778.wrapping_add(8u32) as u64);
																	v817 = (((v162.wrapping_add(v815) as u64)) as *const u32).read_unaligned();
																	(v820, v821, v822) = (v758, 0u32, splat(4294967295u32 as u32));
																	'l185: loop {
																		'b199: {
																			v823 = any(&v820);
																			if v823 {
																				'b202: {
																					v851 = (v821 < 8u32);
																					if v851 {
																						v855 = bsl_r(v820, ceq_r(v822, splat(4294967295u32 as u32)), splat(if v851 { u32::MAX } else { 0 }));
																						v858 = v855;
																						break 'b202;
																					} else {
																						v858 = splat(if v851 { u32::MAX } else { 0 });
																						break 'b202;
																					}
																				}
																				v859 = v858;
																				v860 = and_r(v820, v859);
																				v861 = any(&v860);
																				if v861 {
																					'b220: {
																						if ((v817 != 0u32)) {
																							v871 = (((v162.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v821))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v871 == v817)) {
																								v875 = bsl_r(v860, splat(v821 as u32), v822);
																								v878 = v875;
																								break 'b220;
																							} else {
																								v878 = v822;
																								break 'b220;
																							}
																						} else {
																							v878 = v822;
																							break 'b220;
																						}
																					}
																					v879 = bic_r(v860, v147);
																					v880 = any(&v879);
																					if v880 {
																						v882 = v821.wrapping_add(1u32);
																						(v820, v821, v822) = (v879, v882, v878);
																						continue 'l185;
																					} else {
																						v825 = v878;
																						break 'b199;
																					}
																				} else {
																					v825 = v822;
																					break 'b199;
																				}
																			} else {
																				v825 = v822;
																				break 'b199;
																			}
																		}
																		'b209: {
																			v826 = bic_r(v758, v147);
																			if any(&v826) { (((v162.wrapping_add(((v778.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v825)[last(&v826)] as u32)); }
																			v831 = ceq_r(v825, splat(4294967295u32 as u32));
																			v832 = (v784 == 0u32);
																			v834 = and_r(v831, splat(if v832 { u32::MAX } else { 0 }));
																			v835 = and_r(v826, v834);
																			v837 = bsl_r(v835, add_r(v760, splat(1u32 as u32)), v760);
																			v840 = v162.wrapping_add(((v778.wrapping_add(28u32) as u64)));
																			v841 = (((base_on(&v826, (v840 as u64)) as u64)) as *const u32).read_unaligned();
																			v843 = cgt_r(splat(v841 as u32), v761);
																			v844 = and_r(v826, v843);
																			v845 = (((base_on(&v844, (v840 as u64)) as u64)) as *const u32).read_unaligned();
																			v846 = bsl_r(v844, splat(v845 as u32), v761);
																			v847 = ib66b28ff471ff25e(cx, fp.wrapping_add(49664), v826, v162, v778);
																			v849 = bsl_r(v826, add_r(v762, splat(v847 as u32)), v762);
																			if v832 {
																				v886 = bsl_r(v826, add_r(v763, splat(1u32 as u32)), v763);
																				v888 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v763));
																				{ let i = words1(v888); stj_u32(v826, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v886, v764, v765, v766, v767, v768, v769, v770, v771, v772);
																				break 'b209;
																			} else {
																				if ((v784 == 1u32)) {
																					v908 = bsl_r(v826, add_r(v764, splat(1u32 as u32)), v764);
																					v910 = add_r(v648, mul_r(splat(4u32 as u32), v764));
																					{ let i = words1(v910); stj_u32(v826, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v908, v765, v766, v767, v768, v769, v770, v771, v772);
																					break 'b209;
																				} else {
																					'b226: {
																						v915 = (v784 == 2u32);
																						if v915 {
																							'b232: {
																								v917 = (fp as u64).wrapping_add(49664);
																								if any(&v826) { core::ptr::copy((v192 as u64) as *const u8, (v917 as u64) as *mut u8, 24); }
																								v919 = (((base_on(&v826, (v917 as u64)) as u64)) as *const u64).read_unaligned();
																								v923 = (((base_on(&v826, (v919.wrapping_add(((v783.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v924 = (((base_on(&v826, (v917 as u64)) as u64)) as *const u64).read_unaligned();
																								v926 = (((base_on(&v826, (v924.wrapping_add(v815) as u64)) as u64)) as *const u32).read_unaligned();
																								v927 = (v923 == v926);
																								if v927 {
																									v947 = splat(if v927 { u32::MAX } else { 0 });
																									break 'b232;
																								} else {
																									v937 = (((base_on(&v826, (v917 as u64)) as u64)) as *const u64).read_unaligned();
																									v941 = (((base_on(&v826, (v937.wrapping_add(((v783.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																									v944 = i7b798359dfffa64e(cx, fp.wrapping_add(52224), v826, v917, v923, v926, ((((v941 & 255u32)) == 255u32)));
																									v945 = bsl_r(v826, v944, splat(if v927 { u32::MAX } else { 0 }));
																									v947 = v945;
																									break 'b232;
																								}
																							}
																							v948 = bsl_r(v826, v947, splat(if v915 { u32::MAX } else { 0 }));
																							v930 = v948;
																							break 'b226;
																						} else {
																							v930 = splat(if v915 { u32::MAX } else { 0 });
																							break 'b226;
																						}
																					}
																					'b240: {
																						v931 = v930;
																						v932 = and_r(v826, v931);
																						v933 = bic_r(v826, v931);
																						v934 = any(&v932);
																						if v934 {
																							v951 = bsl_r(v932, add_r(v765, splat(1u32 as u32)), v765);
																							v953 = add_r(v650, mul_r(splat(4u32 as u32), v765));
																							{ let i = words1(v953); stj_u32(v932, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v959 = v951;
																							break 'b240;
																						} else {
																							v959 = v765;
																							break 'b240;
																						}
																					}
																					v960 = any(&v933);
																					if v960 {
																						if v915 {
																							v965 = bsl_r(v933, add_r(v766, splat(1u32 as u32)), v766);
																							v967 = add_r(v650, mul_r(splat(4u32 as u32), v766));
																							{ let i = words1(v967); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v965, v767, v768, v769, v770, v771, v772);
																							break 'b209;
																						} else {
																							if ((v784 == 3u32)) {
																								v975 = bsl_r(v933, add_r(v767, splat(1u32 as u32)), v767);
																								v977 = add_r(v652, mul_r(splat(4u32 as u32), v767));
																								{ let i = words1(v977); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v975, v768, v769, v770, v771, v772);
																								break 'b209;
																							} else {
																								if ((v784 == 4u32)) {
																									v985 = bsl_r(v933, add_r(v768, splat(1u32 as u32)), v768);
																									v987 = add_r(v654, mul_r(splat(4u32 as u32), v768));
																									{ let i = words1(v987); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v985, v769, v770, v771, v772);
																									break 'b209;
																								} else {
																									if ((v784 == 5u32)) {
																										v995 = bsl_r(v933, add_r(v769, splat(1u32 as u32)), v769);
																										v997 = add_r(v656, mul_r(splat(4u32 as u32), v769));
																										{ let i = words1(v997); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v995, v770, v771, v772);
																										break 'b209;
																									} else {
																										if ((v784 == 6u32)) {
																											v1005 = bsl_r(v933, add_r(v770, splat(1u32 as u32)), v770);
																											v1007 = add_r(v658, mul_r(splat(4u32 as u32), v770));
																											{ let i = words1(v1007); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v1005, v771, v772);
																											break 'b209;
																										} else {
																											if ((v784 == 7u32)) {
																												v1015 = bsl_r(v933, add_r(v771, splat(1u32 as u32)), v771);
																												v1017 = add_r(v660, mul_r(splat(4u32 as u32), v771));
																												{ let i = words1(v1017); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v770, v1015, v772);
																												break 'b209;
																											} else {
																												v1023 = bsl_r(v933, add_r(v772, splat(1u32 as u32)), v772);
																												v1025 = add_r(v662, mul_r(splat(4u32 as u32), v772));
																												{ let i = words1(v1025); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v770, v771, v1023);
																												break 'b209;
																											}
																										}
																									}
																								}
																							}
																						}
																					} else {
																						(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v770, v771, v772);
																						break 'b209;
																					}
																				}
																			}
																		}
																		'b223: {
																			v905 = any(&v826);
																			if v905 {
																				if ((0u32 < v782)) {
																					(v1030, v1031) = (splat(v783 as u32), 0u32);
																					'l229: loop {
																						v1032 = add_r(v1030, splat(8u32 as u32));
																						v1035 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v826, v1032), 1);
																						v1040 = bsl_r(v826, add_r(v1030, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1035)))), v1030);
																						if v905 {
																							v1050 = v1031.wrapping_add(1u32);
																							if v905 {
																								if ((v1050 < v782)) {
																									(v1030, v1031) = (v1040, v1050);
																									continue 'l229;
																								} else {
																									v1042 = v1040;
																									break 'b223;
																								}
																							} else {
																								v1042 = v1040;
																								break 'b223;
																							}
																						} else {
																							v1042 = v1040;
																							break 'b223;
																						}
																					}
																				} else {
																					v1042 = splat(v783 as u32);
																					break 'b223;
																				}
																			} else {
																				v1042 = splat(v783 as u32);
																				break 'b223;
																			}
																		}
																		'b243: {
																			'b239: {
																				if ((v784 < 4u32)) {
																					if v755 {
																						break 'b243;
																					} else {
																						break 'b239;
																					}
																				} else {
																					break 'b239;
																				}
																			}
																			if ((v784 >= 4u32)) {
																				v1071 = i96b0b0e95cede7b2(cx, fp.wrapping_add(49664), v826, v162, v778);
																				if v1071 {
																					break 'b243;
																				} else {
																					(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v837, v846, v849, v895, v896, v897, v898, v899, v900, v901, v902, v903, v904);
																					break 'b175;
																				}
																			} else {
																				(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v837, v846, v849, v895, v896, v897, v898, v899, v900, v901, v902, v903, v904);
																				break 'b175;
																			}
																		}
																		v1058 = add_r(v1042, splat(12u32 as u32));
																		v1060 = add64(splat64(v162 as u64), cat_w(v1058, R([vdupq_n_u32(0); 1])));
																		v1061 = ld_u32(base_on(&v826, 0u64.wrapping_add((v162 as u64))), ix_on(v826, v1058), 1);
																		{ let i = words1(v1058); stj_u32(v826, orr_r(v1061, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v837, v846, v849, v895, v896, v897, v898, v899, v900, v901, v902, v903, v904);
																		break 'b175;
																	}
																} else {
																	(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772);
																	break 'b175;
																}
															}
															v804 = bic_r(v758, v147);
															v805 = any(&v804);
															if v805 {
																v1076 = v759.wrapping_add(1u32);
																if v805 {
																	if ((v1076 < v692)) {
																		(v758, v759, v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772) = (v804, v1076, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																		continue 'l148;
																	} else {
																		(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																		break 'b120;
																	}
																} else {
																	(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																	break 'b120;
																}
															} else {
																(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																break 'b120;
															}
														}
													} else {
														(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
														break 'b120;
													}
												} else {
													(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
													break 'b120;
												}
											} else {
												(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
												break 'b120;
											}
										}
									}
									v731 = bic_r(v665, v147);
									v732 = any(&v731);
									if v732 {
										v1084 = v666.wrapping_add(1u32);
										if v732 {
											if ((v1084 < v163)) {
												(v665, v666, v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v731, v1084, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730);
												continue 'l103;
											} else {
												(v699, v700, v701, v702, v703, v704, v705) = (v714, v719, v718, v720, v715, v716, v717);
												break 'b94;
											}
										} else {
											(v699, v700, v701, v702, v703, v704, v705) = (v714, v719, v718, v720, v715, v716, v717);
											break 'b94;
										}
									} else {
										(v699, v700, v701, v702, v703, v704, v705) = (v714, v719, v718, v720, v715, v716, v717);
										break 'b94;
									}
								}
							} else {
								(v699, v700, v701, v702, v703, v704, v705) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b94;
							}
						} else {
							(v699, v700, v701, v702, v703, v704, v705) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b94;
						}
					}
					v706 = bic_r(v468, v147);
					v707 = any(&v706);
					if v707 {
						'b123: {
							v1092 = v162.wrapping_add(508u64);
							v1093 = i41f6b3ec44b17fb1(cx, fp.wrapping_add(49664), v706, v162, v163, true, v192);
							(((v1092 as u64)) as *mut u32).write_unaligned((words1(v1093)[last(&v706)] as u32));
							(((v162.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v699)[last(&v706)] as u32));
							(((v162.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v700)[last(&v706)] as u32));
							(((v162.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v458)[last(&v706)] as u32));
							(((v166 as u64)) as *mut u32).write_unaligned(v167);
							(((v162.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words1(v459)[last(&v706)] as u32));
							(((v162.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words1(v648)[last(&v706)] as u32));
							(((v162.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words1(v460)[last(&v706)] as u32));
							(((v162.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words1(v650)[last(&v706)] as u32));
							(((v162.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words1(v461)[last(&v706)] as u32));
							(((v162.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words1(v652)[last(&v706)] as u32));
							(((v162.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v701)[last(&v706)] as u32));
							(((v162.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words1(v466)[last(&v706)] as u32));
							(((v162.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words1(v702)[last(&v706)] as u32));
							v1120 = v162.wrapping_add(576u64);
							(((v1120 as u64)) as *mut u32).write_unaligned((words1(add_r(v462, v463))[last(&v706)] as u32));
							(((v162.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words1(v654)[last(&v706)] as u32));
							v1125 = v162.wrapping_add(592u64);
							(((v1125 as u64)) as *mut u32).write_unaligned((words1(add_r(v464, v465))[last(&v706)] as u32));
							(((v162.wrapping_add(596u64) as u64)) as *mut u32).write_unaligned((words1(v658)[last(&v706)] as u32));
							(((v162.wrapping_add(600u64) as u64)) as *mut u32).write_unaligned((words1(v467)[last(&v706)] as u32));
							(((v162.wrapping_add(604u64) as u64)) as *mut u32).write_unaligned((words1(v662)[last(&v706)] as u32));
							v1135 = cne_r(v703, splat(0u32 as u32));
							v1136 = and_r(v706, v1135);
							v1137 = any(&v1136);
							if v1137 {
								(((v162.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v703)[last(&v1136)] as u32));
								(((v162.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words1(v704)[last(&v1136)] as i32));
								(((v162.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v705)[last(&v1136)] as u32));
								break 'b123;
							} else {
								break 'b123;
							}
						}
						v1148 = v124.wrapping_add(412u64);
						v1149 = (((v186 as u64)) as *const u32).read_unaligned();
						(((v1148 as u64)) as *mut u32).write_unaligned(v1149.wrapping_sub(320u32));
						v1153 = cne_r(v699, splat(0u32 as u32));
						v1154 = and_r(v706, v1153);
						v1155 = any(&v1154);
						if v1155 {
							(((v125 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v703))[last(&v1154)] as u32));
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

/// `rr_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e94f090802cf059(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = idf0fddcad137f20d(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i1920fc64ad57ed57(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `wave_map_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ecd5de2b3aeb24b(cx: Cx) {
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
	i2a284df51f2bf10d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_digests_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7edcd2f2ee28ef97(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v43: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v41: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		v13 = (fp as u64).wrapping_add(46080);
		ic1330ad1bec6ca81(cx, fp.wrapping_add(26112), v3, a0, a1, a2, true, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i3da52405010071fc(cx, fp.wrapping_add(26112), v3, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(29184);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(26112), v3, v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(26112), v3, a0, v25);
		v27 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v21 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v43 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v21 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
			v36 = (((v27 as u64)) as *const u64).read_unaligned();
			v38 = (((v36.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v41 = v38.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `uglycl_gate_run_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ee5b7ffc0cce57a(cx: Cx) {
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
	i5cae32b94edba96d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_ranks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7eebb4d22117ebca(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i0dc8312e81f73151(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f194811dedf43b7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `ch_part_sizes`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f33197a69e4b2d3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>, a8: u64, a9: u64, a10: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: u64;
	let mut v240: u64;
	let mut v241: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v63: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v64: bool;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v110: bool;
	let mut v195: R<1>;
	let mut v211: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v228: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v153: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	'b3: {
		v3 = k;
		v230 = fla((fp as u64).wrapping_add(0), 4);
		v231 = (fp as u64).wrapping_add(0);
		v232 = a8.wrapping_sub(v231);
		v233 = add64(v230, splat64(v232 as u64));
		v234 = fla((fp as u64).wrapping_add(0), 4);
		v235 = (fp as u64).wrapping_add(0);
		v236 = a9.wrapping_sub(v235);
		v237 = add64(v234, splat64(v236 as u64));
		v238 = fla((fp as u64).wrapping_add(0), 4);
		v239 = (fp as u64).wrapping_add(0);
		v240 = a10.wrapping_sub(v239);
		v241 = add64(v238, splat64(v240 as u64));
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v29 = fla((fp as u64).wrapping_add(9728), 384);
		v30 = add64(a0, splat64(180u64 as u64));
		v31 = lda_u32(v30, v3);
		v32 = fla((fp as u64).wrapping_add(44288), 384);
		v33 = (l64(a0)[first(&v3) & 7] as u64);
		v35 = eq64(a0, splat64(v33 as u64));
		v36 = bic_r(v3, v35);
		v37 = any(&v36);
		if v37 {
			v39 = (words1(v31)[first(&v3) & 7] as u32);
			v40 = (fp as u64).wrapping_add(44288);
			v41 = (fp as u64).wrapping_add(100864);
			i5169fd7bdedc3cd5(cx, fp.wrapping_add(69120), v3, a0, v39, 0u32, a2, 1u32, a3, v40.wrapping_sub(v41));
			break 'b3;
		} else {
			v45 = (words1(v31)[first(&v3) & 7] as u32);
			v46 = (fp as u64).wrapping_add(44288);
			v47 = (fp as u64).wrapping_add(100864);
			i5141742507aeb56d(cx, fp.wrapping_add(69120), v3, v33, v45, 0u32, a2, 1u32, a3, v46.wrapping_sub(v47));
			break 'b3;
		}
	}
	v51 = fla((fp as u64).wrapping_add(56832), 4);
	v53 = fla((fp as u64).wrapping_add(22016), 4);
	cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(44288), &v3, 384);
	v56 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(36864), v3, v29);
	(v58, v59, v60) = (v3, v56, splat(0u32 as u32));
	'l4: loop {
		'b9: {
			v61 = any(&v58);
			if v61 {
				v67 = cne_r(v59, splat(4294967295u32 as u32));
				v68 = and_r(v58, v67);
				v69 = any(&v68);
				if v69 {
					'b16: {
						v72 = i52cad9aa296a655d(cx, fp.wrapping_add(36864), v68, a0, a1, splat(a4 as u32), a5, v59);
						v74 = ceq_r(v72, R([vdupq_n_u32(0); 1]));
						v75 = and_r(v68, v74);
						v76 = bic_r(v68, v75);
						v77 = any(&v76);
						if v77 {
							'b20: {
								v80 = lda_u32(v30, v76);
								v81 = i2a8758219f01828e(cx, fp.wrapping_add(44544), v76, a0, v80, v59, splat(2u32 as u32));
								v82 = lda_u32(v30, v76);
								v83 = i2a8758219f01828e(cx, fp.wrapping_add(44544), v76, a0, v82, v59, splat(3u32 as u32));
								v84 = lda_u32(v30, v76);
								v85 = i2a8758219f01828e(cx, fp.wrapping_add(36864), v76, a0, v84, v59, splat(4u32 as u32));
								v86 = lda_u32(v30, v76);
								v87 = i2a8758219f01828e(cx, fp.wrapping_add(36864), v76, a0, v86, v59, splat(5u32 as u32));
								v88 = i5b2156cf2fa26ed3(cx, fp.wrapping_add(36864), v76, a0, a2, a3, v81, v83);
								v90 = bsl_r(v76, add_r(v60, splat(1u32 as u32)), v60);
								v92 = lda_u32(add64(a1, splat64(432u64 as u64)), v76);
								v95 = eq64(v85, cat_w(v92, R([vdupq_n_u32(0); 1])));
								v96 = and_r(v76, v95);
								v97 = bic_r(v76, v95);
								v98 = any(&v96);
								if v98 {
									'b25: {
										v103 = ic854a832a0115589(cx, fp.wrapping_add(36864), v96, a1, a6, a7, v81);
										v105 = ceq_r(v103, splat(4294967295u32 as u32));
										v106 = bic_r(v96, v105);
										v107 = any(&v106);
										if v107 {
											v115 = lda_u32(add64(a1, cat_w(add_r(v103, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v106);
											v116 = bsl_r(v106, v115, splat(0u32 as u32));
											v119 = v116;
											break 'b25;
										} else {
											v119 = splat(0u32 as u32);
											break 'b25;
										}
									}
									v120 = add_r(v119, splat(1u32 as u32));
									v121 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
									{ let v = add_r(v121, v120); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v96, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v124 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
									{ let v = add_r(v124, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v96, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v127 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
									{ let v = add_r(v127, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v96, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									break 'b20;
								} else {
									break 'b20;
								}
							}
							v110 = any(&v97);
							if v110 {
								'b33: {
									v132 = lda_u32(add64(a1, splat64(428u64 as u64)), v97);
									v135 = eq64(v85, cat_w(v132, R([vdupq_n_u32(0); 1])));
									v136 = and_r(v97, v135);
									v137 = bic_r(v97, v135);
									v138 = any(&v136);
									if v138 {
										'b34: {
											v142 = ceq_r(v88, splat(0u32 as u32));
											v143 = bic_r(v136, v142);
											v146 = i75ce41c148197ac2(cx, fp.wrapping_add(36864), v136, a1, v87, bsl_r(v143, sub_r(v88, splat(1u32 as u32)), splat(0u32 as u32)));
											v148 = ceq_r(v146, splat(4294967295u32 as u32));
											v149 = bic_r(v136, v148);
											v150 = any(&v149);
											if v150 {
												v155 = i60462584b62be695(cx, fp.wrapping_add(36864), v149, a1, v146);
												v156 = bsl_r(v149, v155, v88);
												v159 = v156;
												break 'b34;
											} else {
												v159 = v88;
												break 'b34;
											}
										}
										v161 = cgt_r(v159, v88);
										v162 = bic_r(v136, v161);
										v163 = bsl_r(v162, v88, v159);
										v164 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
										{ let v = add_r(v164, v163); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v136, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										break 'b33;
									} else {
										break 'b33;
									}
								}
								v153 = any(&v137);
								if v153 {
									v168 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
									{ let v = add_r(v168, v88); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v137, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v172 = lda_u32(add64(a1, splat64(424u64 as u64)), v137);
									v175 = ne64(v85, cat_w(v172, R([vdupq_n_u32(0); 1])));
									v176 = and_r(v137, v175);
									v177 = any(&v176);
									if v177 {
										v180 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
										{ let v = add_r(v180, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v176, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v183 = i367b1137230b68c8(cx, fp.wrapping_add(36864), v176, a1, v87, v88);
										v185 = ceq_r(v183, splat(4294967295u32 as u32));
										v186 = and_r(v176, v185);
										v187 = any(&v186);
										if v187 {
											v190 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
											{ let v = add_r(v190, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v186, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
											v101 = v90;
											break 'b16;
										} else {
											v101 = v90;
											break 'b16;
										}
									} else {
										v101 = v90;
										break 'b16;
									}
								} else {
									v101 = v90;
									break 'b16;
								}
							} else {
								v101 = v90;
								break 'b16;
							}
						} else {
							v101 = v60;
							break 'b16;
						}
					}
					if v69 {
						v195 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(36864), v68, v29);
						(v58, v59, v60) = (v68, v195, v101);
						continue 'l4;
					} else {
						v63 = v101;
						break 'b9;
					}
				} else {
					v63 = v60;
					break 'b9;
				}
			} else {
				v63 = v60;
				break 'b9;
			}
		}
		'b17: {
			v64 = (a4 == 2u32);
			if v64 {
				v201 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
				v202 = cne_r(v201, splat(0u32 as u32));
				v205 = v202;
				break 'b17;
			} else {
				v205 = splat(if v64 { u32::MAX } else { 0 });
				break 'b17;
			}
		}
		'b28: {
			v206 = v205;
			v207 = and_r(v3, v206);
			v208 = any(&v207);
			if v208 {
				v211 = bsl_r(v207, add_r(v63, splat(1u32 as u32)), v63);
				v215 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v207);
				v216 = R([{ let r = 0usize; vpopcntq_u32(v215.0[r]) }]);
				v217 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
				{ let v = add_r(v217, v216); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v207, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v220 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
				{ let v = add_r(v220, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v207, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v223 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
				{ let v = add_r(v223, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v207, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v228 = v211;
				break 'b28;
			} else {
				v228 = v63;
				break 'b28;
			}
		}
		return v228;
	}
}

/// `atoms_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f443269d13acb74(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	let mut v23: R<1>;
	let mut v26: R<1>;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v23 = add_r(splat(v21 as u32), mul_r(splat(8u32 as u32), a1));
	v26 = ldg_u32_o((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v2, v23), 1);
	return v26;
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f4d61ce4c56a9c0(cx: Cx) {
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
	i956f635bb985d85c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `own_alive`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f565ab91fe77d24(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v16 = ceq_r(v14, R([vdupq_n_u32(0); 1]));
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v26 = lda_u32(add64(a0, splat64(44u64 as u64)), v18);
					v27 = sub_r(a1, v26);
					v28 = lda_u64(a0, v18);
					v29 = i0be8547395787b90(cx, fp.wrapping_add(3584), v18, v28, v27);
					v30 = v29;
					v31 = and_r(v18, v30);
					v32 = any(&v31);
					if v32 {
						v35 = lda_u64(a0, v31);
						v36 = i83d2d52038cc554c(cx, fp.wrapping_add(3584), v31, v35, v27);
						v38 = bsl_r(v31, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v29);
						v41 = v38;
						break 'b8;
					} else {
						v41 = v29;
						break 'b8;
					}
				}
				v42 = bsl_r(v18, v41, splat(if true { u32::MAX } else { 0 }));
				v23 = v42;
				break 'b5;
			} else {
				v23 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v21 = i5c6e69f236830f1d(cx, fp.wrapping_add(0), v1, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `wave_head_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f7867ceed4efff5(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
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
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v58, v64);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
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
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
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
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fba1ecdc183208d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v18: i32;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v38: bool;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v40: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v73: R<1>;
	let mut v74: u64;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v70: u32;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v112: R<1>;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v115: bool;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v117: R<1>;
	let mut v150: u64;
	let mut v152: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v141: u32;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v18 = 0i32;
		v19 = (l64(a0)[first(&v5) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v5, v21);
		v23 = (l64(a1)[first(&v5) & 7] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v5, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			(v35, v36, v37) = (v5, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v38 = any(&v35);
					if v38 {
						v57 = lda_u32(add64(a1, splat64(56u64 as u64)), v35);
						v59 = clt_r(splat(v36 as u32), v57);
						v60 = and_r(v35, v59);
						v61 = any(&v60);
						if v61 {
							v64 = iaeac84f1e04a0895(cx, fp.wrapping_add(8192), v60, a1, a2, splat(v36 as u32));
							v66 = i6d9471bc24792f2c(cx, fp.wrapping_add(8192), v60, 0u64, 0u32, v37, v64);
							v67 = bsl_w(v60, v66, v37);
							if v61 {
								v70 = v36.wrapping_add(1u32);
								(v35, v36, v37) = (v60, v70, v67);
								continue 'l3;
							} else {
								v40 = v67;
								break 'b9;
							}
						} else {
							v40 = v37;
							break 'b9;
						}
					} else {
						v40 = v37;
						break 'b9;
					}
				}
				v41 = i86097075667e1903(cx, fp.wrapping_add(8192), v5, 0u64, 0u32, v40, 24301u64);
				v42 = lda_u64(a0, v5);
				v44 = lda_u64_o(add64(v42, splat64(616u64 as u64)), v5);
				v46 = add64(v42, v44);
				v47 = lda_u64(a0, v5);
				v49 = lda_u32_o(add64(v47, splat64(632u64 as u64)), v5);
				v50 = cat_w(v49, R([vdupq_n_u32(0); 1]));
				v51 = add64(v50, splat64(1u64 as u64));
				v54 = cat_w(and_r((lo::<1, 2>(v41)), v49), R([vdupq_n_u32(0); 1]));
				(v73, v74, v75, v76, v77) = (v5, 0u64, v54, splat(v18 as u32), v9);
				'l12: loop {
					'b17: {
						v78 = any(&v73);
						if v78 {
							v86 = lt64(splat64(v74 as u64), v51);
							v87 = and_r(v73, v86);
							v88 = any(&v87);
							if v88 {
								'b21: {
									v91 = lo::<1, 2>(v75);
									v95 = { let mut b = bits(&v87); let mut o = [0; 8]; if b != 0 { let a = l64(add64(v46, mul64(cat_w(v91, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v97 = ceq_r(v95, splat(0u32 as u32));
									v98 = and_r(v87, v97);
									v99 = bsl_r(v98, splat((0i64 as i32) as u32), v76);
									v100 = orr_r(v77, v98);
									v101 = bic_r(v87, v100);
									v102 = any(&v101);
									if v102 {
										(v112, v113, v114) = (v101, 0u32, splat(if true { u32::MAX } else { 0 }));
										'l20: loop {
											'b28: {
												v115 = any(&v112);
												if v115 {
													v123 = lda_u32(add64(a1, splat64(56u64 as u64)), v112);
													v126 = and_r(clt_r(splat(v113 as u32), v123), v114);
													v127 = and_r(v112, v126);
													v128 = any(&v127);
													if v128 {
														v131 = lda_u64(a0, v127);
														v133 = ie0d6af2f688b4a7e(cx, fp.wrapping_add(8192), v127, v131, sub_r(v95, splat(1u32 as u32)), splat(v113 as u32));
														v134 = iaeac84f1e04a0895(cx, fp.wrapping_add(8192), v127, a1, a2, splat(v113 as u32));
														v136 = bsl_r(v127, eq64(v133, v134), v114);
														v137 = bic_r(v127, v100);
														v138 = any(&v137);
														if v138 {
															v141 = v113.wrapping_add(1u32);
															(v112, v113, v114) = (v137, v141, v136);
															continue 'l20;
														} else {
															v117 = v136;
															break 'b28;
														}
													} else {
														v117 = v114;
														break 'b28;
													}
												} else {
													v117 = v114;
													break 'b28;
												}
											}
											v118 = v117;
											v119 = and_r(v101, v118);
											v120 = any(&v119);
											if v120 {
												v144 = lda_u64(a0, v119);
												v145 = i5b64bcb3e21158fa(cx, fp.wrapping_add(8192), v119, v144, v91);
												v146 = bsl_r(v119, v145, v99);
												v147 = orr_r(v100, v119);
												(v107, v108) = (v147, v146);
												break 'b21;
											} else {
												(v107, v108) = (v100, v99);
												break 'b21;
											}
										}
									} else {
										(v107, v108) = (v100, v99);
										break 'b21;
									}
								}
								v109 = bic_r(v87, v107);
								v110 = any(&v109);
								if v110 {
									v150 = v74.wrapping_add(1u64);
									v152 = and_r(add64(v75, splat64(1u64 as u64)), v50);
									(v73, v74, v75, v76, v77) = (v109, v150, v152, v108, v107);
									continue 'l12;
								} else {
									(v80, v81) = (v107, v108);
									break 'b17;
								}
							} else {
								(v80, v81) = (v77, v76);
								break 'b17;
							}
						} else {
							(v80, v81) = (v77, v76);
							break 'b17;
						}
					}
					v82 = bic_r(v5, v80);
					v83 = bsl_r(v82, splat((0i64 as i32) as u32), v81);
					v33 = v83;
					break 'b4;
				}
			}
		} else {
			v31 = i0ec7d9b85d97d2c4(cx, fp.wrapping_add(0), v5, v19, v23, a2);
			v33 = v31;
			break 'b4;
		}
	}
	return v33;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fed760ccd6e7ad1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8018084604c7c31a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = ia49072bc4a784a84(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]));
			v32 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(4608), v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<1, 2>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i03d55cb37b4b29b9(cx, fp.wrapping_add(2560), v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<1, 2>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = icfd37085948d1c45(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

