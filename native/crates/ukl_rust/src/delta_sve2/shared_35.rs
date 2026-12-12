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
pub(super) unsafe fn i63af7957685a1c04(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v34: R<2>;
	let mut v94: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v102: R<4>;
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
	let mut v139: R<2>;
	let mut v144: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v151: u64;
	let mut v152: u64;
	let mut v155: R<4>;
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
	let mut v196: R<4>;
	let mut v197: u64;
	let mut v172: u32;
	let mut v175: u32;
	let mut v179: u32;
	let mut v183: u32;
	let mut v221: R<2>;
	let mut v242: u32;
	let mut v213: u32;
	let mut v217: u32;
	let mut v218: bool;
	let mut v224: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v244: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v250: bool;
	let mut v230: bool;
	let mut v231: R<2>;
	let mut v234: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v266: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v276: u32;
	let mut v280: u32;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v303: u32;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v305: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: bool;
	let mut v290: u32;
	let mut v322: u32;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v390: u32;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v392: u32;
	let mut v395: u64;
	let mut v396: u32;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v295: u32;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v413: u32;
	let mut v431: R<2>;
	let mut v432: u32;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v444: u32;
	let mut v447: u32;
	let mut v451: u32;
	let mut v455: u32;
	let mut v648: R<2>;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v654: R<2>;
	let mut v656: R<2>;
	let mut v658: R<2>;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v343: u64;
	let mut v344: u32;
	let mut v423: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v490: bool;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v349: u32;
	let mut v350: bool;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v492: bool;
	let mut v665: R<2>;
	let mut v666: u32;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v706: R<2>;
	let mut v707: bool;
	let mut v355: u32;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v639: u32;
	let mut v685: u32;
	let mut v688: u32;
	let mut v692: u32;
	let mut v696: u32;
	let mut v1092: u64;
	let mut v1093: R<2>;
	let mut v1120: u64;
	let mut v1125: u64;
	let mut v1135: R<2>;
	let mut v1136: R<2>;
	let mut v1137: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v495: R<2>;
	let mut v496: u32;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v735: R<2>;
	let mut v736: R<4>;
	let mut v737: R<2>;
	let mut v738: R<4>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v753: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v369: R<2>;
	let mut v512: u32;
	let mut v513: u32;
	let mut v731: R<2>;
	let mut v732: bool;
	let mut v755: bool;
	let mut v1148: u64;
	let mut v1149: u32;
	let mut v1153: R<2>;
	let mut v1154: R<2>;
	let mut v1155: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v1084: u32;
	let mut v376: u64;
	let mut v377: u32;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v538: bool;
	let mut v758: R<2>;
	let mut v759: u32;
	let mut v760: R<2>;
	let mut v761: R<2>;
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
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v773: u32;
	let mut v778: u32;
	let mut v782: u32;
	let mut v783: u32;
	let mut v784: u32;
	let mut v382: u32;
	let mut v631: u32;
	let mut v544: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: bool;
	let mut v560: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v812: bool;
	let mut v595: u64;
	let mut v597: u32;
	let mut v598: u64;
	let mut v602: u32;
	let mut v603: u64;
	let mut v607: u32;
	let mut v608: bool;
	let mut v611: R<2>;
	let mut v565: R<2>;
	let mut v804: R<2>;
	let mut v805: bool;
	let mut v815: u64;
	let mut v817: u32;
	let mut v820: R<2>;
	let mut v821: u32;
	let mut v822: R<2>;
	let mut v628: R<2>;
	let mut v618: u64;
	let mut v622: u32;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v615: R<2>;
	let mut v570: R<2>;
	let mut v1076: u32;
	let mut v823: bool;
	let mut v629: R<2>;
	let mut v575: R<2>;
	let mut v851: bool;
	let mut v825: R<2>;
	let mut v580: R<2>;
	let mut v855: R<2>;
	let mut v858: R<2>;
	let mut v826: R<2>;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v837: R<2>;
	let mut v840: u64;
	let mut v841: u32;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: u32;
	let mut v846: R<2>;
	let mut v847: u32;
	let mut v849: R<2>;
	let mut v585: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v886: R<2>;
	let mut v888: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v590: R<2>;
	let mut v593: R<2>;
	let mut v905: bool;
	let mut v908: R<2>;
	let mut v910: R<2>;
	let mut v915: bool;
	let mut v871: u32;
	let mut v878: R<2>;
	let mut v1042: R<2>;
	let mut v917: u64;
	let mut v919: u64;
	let mut v923: u32;
	let mut v924: u64;
	let mut v926: u32;
	let mut v927: bool;
	let mut v930: R<2>;
	let mut v875: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v1030: R<2>;
	let mut v1031: u32;
	let mut v947: R<2>;
	let mut v937: u64;
	let mut v941: u32;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: bool;
	let mut v882: u32;
	let mut v1032: R<2>;
	let mut v1035: R<2>;
	let mut v1040: R<2>;
	let mut v948: R<2>;
	let mut v951: R<2>;
	let mut v953: R<2>;
	let mut v959: R<2>;
	let mut v1050: u32;
	let mut v960: bool;
	let mut v1058: R<2>;
	let mut v1060: R<4>;
	let mut v1061: R<2>;
	let mut v1071: bool;
	let mut v965: R<2>;
	let mut v967: R<2>;
	let mut v975: R<2>;
	let mut v977: R<2>;
	let mut v985: R<2>;
	let mut v987: R<2>;
	let mut v995: R<2>;
	let mut v997: R<2>;
	let mut v1005: R<2>;
	let mut v1007: R<2>;
	let mut v1015: R<2>;
	let mut v1017: R<2>;
	let mut v1023: R<2>;
	let mut v1025: R<2>;
	v34 = k;
	v94 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v97 = (((a3 as u64)) as *const u32).read_unaligned();
	v98 = (fp as u64).wrapping_add(7936);
	v99 = (fp as u64).wrapping_add(66560);
	i9c8e94a77e689ade(cx, fp.wrapping_add(49664), v34, v98.wrapping_sub(v99));
	v102 = fla((fp as u64).wrapping_add(7936), 176);
	v103 = (l64(v102)[first(&v34) & 7] as u64);
	core::ptr::copy((v103 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	v105 = ia215259217eebe44(cx, fp.wrapping_add(49664), v34, a27);
	if ((v105 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v109 = i6506bd37c82c5674(cx, fp.wrapping_add(49664), v34, v105);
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
					i53fa0114472c34ed(cx, fp.wrapping_add(49664), v148, v98, v116, v151.wrapping_sub(v152));
					v155 = fla((fp as u64).wrapping_add(26880), 216);
					v156 = (l64(v155)[first(&v148) & 7] as u64);
					core::ptr::copy((v156 as u64) as *const u8, (v151 as u64) as *mut u8, 216);
					v159 = (((v151.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v161 = (((v113.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v162 = if4d177b29973b08b(cx, fp.wrapping_add(49664), v148, v98, v161);
					v163 = i625d7f8605467784(cx, fp.wrapping_add(49664), v148, v98, v116);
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
												v230 = ia0b503ca5bd77804(cx, fp.wrapping_add(49664), v148, v162, v213);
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
								(((v224 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32)))[last(&v148)] as u32));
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
					i013e98ff1b7f0f54(cx, fp.wrapping_add(49664), v148, v162, v163, v165, v191, v192.wrapping_sub(v193));
					v196 = fla((fp as u64).wrapping_add(39168), 24);
					v197 = (l64(v196)[first(&v148) & 7] as u64);
					core::ptr::copy((v197 as u64) as *const u8, (v192 as u64) as *mut u8, 24);
					i10a4d9e6ceddf2fd(cx, fp.wrapping_add(49664), v148, v192);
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
										v281 = ib1a8ffb34c04d5eb(cx, fp.wrapping_add(49664), v148, v192, v270, v280, true);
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
										v332 = i90579c8a161562a8(cx, fp.wrapping_add(49664), v329, v192, v303);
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
										v365 = i6de50ff03758bfde(cx, fp.wrapping_add(49664), v362, v192, v303);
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
					i10a4d9e6ceddf2fd(cx, fp.wrapping_add(49664), v148, v192);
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
											v492 = ia9cdcd7d7eaffcb5(cx, fp.wrapping_add(49664), v431, v192, v432);
											if v490 {
												if ((0u32 < v451)) {
													(v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506) = (v431, 0u32, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
													'l119: loop {
														'b143: {
															'b137: {
																v512 = (((base_on(&v495, (v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v447.wrapping_add(v496))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v513 = ibb123537e9c55eb6(cx, fp.wrapping_add(49664), v495, v162, v512);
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
																				v625 = ib1a8ffb34c04d5eb(cx, fp.wrapping_add(52224), v495, v595, v602, v607, ((((v622 & 255u32)) == 255u32)));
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
											v736 = idb83b33b47ff2eb7(cx, fp.wrapping_add(49664), v665, v98, v159, v666, 0u32);
											v737 = lo::<2, 4>(v736);
											v738 = idb83b33b47ff2eb7(cx, fp.wrapping_add(49664), v665, v98, v159, v666, 1u32);
											v739 = lo::<2, 4>(v738);
											v740 = ceq_r(v668, splat(0u32 as u32));
											v742 = orr_r(v740, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v737.0[r]), vreinterpretq_s32_u32(v669.0[r])); r += 1; } R(_o) }));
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
												v755 = ia9cdcd7d7eaffcb5(cx, fp.wrapping_add(49664), v665, v192, v666);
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
																	v784 = ibb123537e9c55eb6(cx, fp.wrapping_add(49664), v758, v162, v778);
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
																			if any(&v826) { (((v162.wrapping_add(((v778.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v825)[last(&v826)] as u32)); }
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
																			v847 = i970536bf45044709(cx, fp.wrapping_add(49664), v826, v162, v778);
																			v849 = bsl_r(v826, add_r(v762, splat(v847 as u32)), v762);
																			if v832 {
																				v886 = bsl_r(v826, add_r(v763, splat(1u32 as u32)), v763);
																				v888 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v763));
																				{ let i = words2(v888); stj_u32(v826, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v886, v764, v765, v766, v767, v768, v769, v770, v771, v772);
																				break 'b209;
																			} else {
																				if ((v784 == 1u32)) {
																					v908 = bsl_r(v826, add_r(v764, splat(1u32 as u32)), v764);
																					v910 = add_r(v648, mul_r(splat(4u32 as u32), v764));
																					{ let i = words2(v910); stj_u32(v826, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																									v944 = ib1a8ffb34c04d5eb(cx, fp.wrapping_add(52224), v826, v917, v923, v926, ((((v941 & 255u32)) == 255u32)));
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
																							{ let i = words2(v953); stj_u32(v932, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																							{ let i = words2(v967); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v965, v767, v768, v769, v770, v771, v772);
																							break 'b209;
																						} else {
																							if ((v784 == 3u32)) {
																								v975 = bsl_r(v933, add_r(v767, splat(1u32 as u32)), v767);
																								v977 = add_r(v652, mul_r(splat(4u32 as u32), v767));
																								{ let i = words2(v977); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v975, v768, v769, v770, v771, v772);
																								break 'b209;
																							} else {
																								if ((v784 == 4u32)) {
																									v985 = bsl_r(v933, add_r(v768, splat(1u32 as u32)), v768);
																									v987 = add_r(v654, mul_r(splat(4u32 as u32), v768));
																									{ let i = words2(v987); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v985, v769, v770, v771, v772);
																									break 'b209;
																								} else {
																									if ((v784 == 5u32)) {
																										v995 = bsl_r(v933, add_r(v769, splat(1u32 as u32)), v769);
																										v997 = add_r(v656, mul_r(splat(4u32 as u32), v769));
																										{ let i = words2(v997); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v995, v770, v771, v772);
																										break 'b209;
																									} else {
																										if ((v784 == 6u32)) {
																											v1005 = bsl_r(v933, add_r(v770, splat(1u32 as u32)), v770);
																											v1007 = add_r(v658, mul_r(splat(4u32 as u32), v770));
																											{ let i = words2(v1007); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v1005, v771, v772);
																											break 'b209;
																										} else {
																											if ((v784 == 7u32)) {
																												v1015 = bsl_r(v933, add_r(v771, splat(1u32 as u32)), v771);
																												v1017 = add_r(v660, mul_r(splat(4u32 as u32), v771));
																												{ let i = words2(v1017); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v770, v1015, v772);
																												break 'b209;
																											} else {
																												v1023 = bsl_r(v933, add_r(v772, splat(1u32 as u32)), v772);
																												v1025 = add_r(v662, mul_r(splat(4u32 as u32), v772));
																												{ let i = words2(v1025); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																				v1071 = ib4c7a34c0d1e5999(cx, fp.wrapping_add(49664), v826, v162, v778);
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
																		v1060 = add64(splat64(v162 as u64), cat_w(v1058, R([vdupq_n_u32(0); 2])));
																		v1061 = ld_u32(base_on(&v826, 0u64.wrapping_add((v162 as u64))), ix_on(v826, v1058), 1);
																		{ let i = words2(v1058); stj_u32(v826, orr_r(v1061, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
							v1093 = ieeff00b5b879e876(cx, fp.wrapping_add(49664), v706, v162, v163, true, v192);
							(((v1092 as u64)) as *mut u32).write_unaligned((words2(v1093)[last(&v706)] as u32));
							(((v162.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v699)[last(&v706)] as u32));
							(((v162.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v700)[last(&v706)] as u32));
							(((v162.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v458)[last(&v706)] as u32));
							(((v166 as u64)) as *mut u32).write_unaligned(v167);
							(((v162.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words2(v459)[last(&v706)] as u32));
							(((v162.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words2(v648)[last(&v706)] as u32));
							(((v162.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words2(v460)[last(&v706)] as u32));
							(((v162.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words2(v650)[last(&v706)] as u32));
							(((v162.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words2(v461)[last(&v706)] as u32));
							(((v162.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words2(v652)[last(&v706)] as u32));
							(((v162.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v701)[last(&v706)] as u32));
							(((v162.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words2(v466)[last(&v706)] as u32));
							(((v162.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words2(v702)[last(&v706)] as u32));
							v1120 = v162.wrapping_add(576u64);
							(((v1120 as u64)) as *mut u32).write_unaligned((words2(add_r(v462, v463))[last(&v706)] as u32));
							(((v162.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words2(v654)[last(&v706)] as u32));
							v1125 = v162.wrapping_add(592u64);
							(((v1125 as u64)) as *mut u32).write_unaligned((words2(add_r(v464, v465))[last(&v706)] as u32));
							(((v162.wrapping_add(596u64) as u64)) as *mut u32).write_unaligned((words2(v658)[last(&v706)] as u32));
							(((v162.wrapping_add(600u64) as u64)) as *mut u32).write_unaligned((words2(v467)[last(&v706)] as u32));
							(((v162.wrapping_add(604u64) as u64)) as *mut u32).write_unaligned((words2(v662)[last(&v706)] as u32));
							v1135 = cne_r(v703, splat(0u32 as u32));
							v1136 = and_r(v706, v1135);
							v1137 = any(&v1136);
							if v1137 {
								(((v162.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v703)[last(&v1136)] as u32));
								(((v162.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words2(v704)[last(&v1136)] as i32));
								(((v162.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v705)[last(&v1136)] as u32));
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
							(((v125 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v703))[last(&v1154)] as u32));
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

/// `kill_place_pass`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i63bb0cbdf6dc20e0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = ibc2a6e5503fb44ea(cx, fp.wrapping_add(3584), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i63d4ed76c17fa5d3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = i5ca7bb0157efcb52(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(40u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(36u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32_o(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = ie5c5050b2e1a04c2(cx, fp.wrapping_add(0), v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `merge_passes_again_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i63e7772fcc3a07d4(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v36: R<2>;
	let mut v47: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v100: R<2>;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v111: R<2>;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v117: R<2>;
	let mut v112: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v125: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v147: u64;
	let mut v148: R<4>;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: bool;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v160: u32;
	let mut v179: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v173: u32;
	let mut v176: u32;
	v6 = k;
	v36 = R([vdupq_n_u32(0); 2]);
	v47 = 0u32;
	v48 = 0u64;
	v50 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7680);
	v57 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7680), 176);
	v61 = (l64(v60)[first(&v6) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v64 = cne_r(a27, splat(0u32 as u32));
	v65 = and_r(v6, v64);
	v66 = bic_r(v6, v65);
	v67 = any(&v66);
	if v67 {
		'b7: {
			if v67 {
				if ((0u32 < v50)) {
					(v71, v72, v73) = (0u32, splat(v47 as u32), splat64(v48 as u64));
					'l8: loop {
						'b13: {
							v79 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v85 = v80.wrapping_add((((32u32.wrapping_add(v51) as u64)).wrapping_mul(4u64)));
							v86 = (((v85 as u64)) as *const u32).read_unaligned();
							v87 = (v86 == 0u32);
							if v87 {
								v100 = splat(if v87 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v111 = splat(if v98 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v107 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v109 = bsl_r(v66, splat(if ((v107 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v111 = v109;
										break 'b18;
									}
								}
								v112 = bsl_r(v66, v111, splat(if v87 { u32::MAX } else { 0 }));
								v100 = v112;
								break 'b13;
							}
						}
						'b19: {
							v101 = v100;
							v102 = and_r(v66, v101);
							v103 = any(&v102);
							if v103 {
								i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v102, v80, 0u32);
								v117 = v102;
								break 'b19;
							} else {
								v117 = v36;
								break 'b19;
							}
						}
						'b24: {
							v118 = bic_r(v66, v117);
							v119 = bic_r(v118, v65);
							v120 = any(&v119);
							if v120 {
								'b25: {
									v125 = a1.wrapping_add((((v71.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
									v128 = a2.wrapping_add(((v71.wrapping_mul(v55) as u64)));
									v129 = (fp as u64).wrapping_add(20480);
									core::ptr::copy((v56 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
									v131 = (fp as u64).wrapping_add(34816);
									v132 = (fp as u64).wrapping_add(66560);
									i3e5a1de908f58da4(cx, fp.wrapping_add(46592), v119, v129, v125, v128, false, v131.wrapping_sub(v132));
									v136 = (((v131.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
									v137 = bsl_r(v119, splat(v136 as u32), v72);
									v138 = v125.wrapping_add(4u64);
									v139 = (((v138 as u64)) as *const u32).read_unaligned();
									v140 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v119, v129, v139);
									v141 = v136;
									v142 = (fp as u64).wrapping_add(43776);
									v143 = (fp as u64).wrapping_add(49664);
									i8b1c1eabb9d53f55(cx, fp.wrapping_add(46592), v119, v140, v141, v142.wrapping_sub(v143));
									v147 = (((v142.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
									v148 = bsl_w(v119, splat64(v147 as u64), v73);
									v149 = (((v138 as u64)) as *const u32).read_unaligned();
									v150 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v119, v129, v149);
									v151 = v147;
									v152 = ide78373eb76b91f0(cx, fp.wrapping_add(46592), v119, v151, 12u32, v141);
									if v152 {
										v160 = 1u32;
										break 'b25;
									} else {
										v160 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v85 as u64)) as *mut u32).write_unaligned(v160);
									if v152 {
										v166 = v80.wrapping_add((((160u32.wrapping_add(v51) as u64)).wrapping_mul(4u64)));
										v167 = (((v166 as u64)) as *const u32).read_unaligned();
										(((v166 as u64)) as *mut u32).write_unaligned(v167.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v152 {
										v173 = ieb428f7004800ab1(cx, fp.wrapping_add(20480), v119, v56, v125, v128, v80, v81);
										v176 = v173;
										break 'b37;
									} else {
										v176 = 0u32;
										break 'b37;
									}
								}
								i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v119, v80, v176);
								(v155, v156) = (v137, v148);
								break 'b24;
							} else {
								(v155, v156) = (v72, v73);
								break 'b24;
							}
						}
						if v67 {
							v179 = v71.wrapping_add(1u32);
							if v67 {
								if ((v179 < v50)) {
									(v71, v72, v73) = (v179, v155, v156);
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v67 {
			ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v66);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_xvalue`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6403e8081387b523(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v20: i64;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<4>;
	let mut v83: R<4>;
	'b5: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v21 = (l64(a0)[first(&v2) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v28 = lda_u64(add64(a0, splat64(280u64 as u64)), v2);
				v29 = ne64(v28, splat64(0u64 as u64));
				v30 = v29;
				v31 = and_r(v2, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u64(add64(a0, splat64(176u64 as u64)), v31);
					v40 = add64(a0, splat64(192u64 as u64));
					v41 = lda_u64(v40, v31);
					v42 = lda_u64(v40, v31);
					v44 = lda_u32_o(add64(v42, splat64(324u64 as u64)), v31);
					v51 = lda_u32_o(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v44, a1), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v31);
					v52 = i8aebd8cb7b6b32e1(cx, fp.wrapping_add(12288), v31, v39, v51);
					v53 = ceq_r(v52, splat(0u32 as u32));
					v55 = orr_r(v53, ceq_r(v52, splat(5u32 as u32)));
					v57 = orr_r(v55, ceq_r(v52, splat(6u32 as u32)));
					v59 = orr_r(v57, ceq_r(v52, splat(10u32 as u32)));
					v62 = bsl_r(v31, orr_r(v59, ceq_r(v52, splat(11u32 as u32))), v29);
					v65 = v62;
					break 'b6;
				} else {
					v65 = v29;
					break 'b6;
				}
			}
			'b9: {
				v70 = and_r(v65, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(254u32 as u32)));
				v71 = and_r(v2, v70);
				v72 = any(&v71);
				if v72 {
					v74 = i513e5447506511c6(cx, fp.wrapping_add(10752), v71, a0, a1, a2);
					(v77, v78) = (v71, v74);
					break 'b9;
				} else {
					(v77, v78) = (v6, splat64(v20 as u64));
					break 'b9;
				}
			}
			v79 = bic_r(v2, v77);
			v80 = any(&v79);
			if v80 {
				v82 = ia53909772382bb6a(cx, fp.wrapping_add(10752), v79, a0, a1, a2);
				v83 = bsl_w(v79, v82, v78);
				v36 = v83;
				break 'b5;
			} else {
				v36 = v78;
				break 'b5;
			}
		} else {
			v34 = i74f70ccc22f02e0e(cx, fp.wrapping_add(0), v2, v21, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i64502a03869a586a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = id9d704f930f295da(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i176a8c2196843303(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i64970395a7f31a6e(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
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
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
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
								v141 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v58, v86, v148);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

