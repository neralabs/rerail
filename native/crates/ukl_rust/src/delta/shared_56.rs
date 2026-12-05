//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe fn if2813413be1bb1bc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v59: R<2>;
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
	let mut v119: R<2>;
	let mut v124: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v147: R<2>;
	let mut v143: u32;
	let mut v145: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v159: u64;
	let mut v161: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v178: R<2>;
	let mut v179: u32;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v250: R<2>;
	let mut v251: u32;
	let mut v189: u32;
	let mut v192: u32;
	let mut v196: u32;
	let mut v200: u32;
	let mut v201: bool;
	let mut v252: bool;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v302: R<2>;
	let mut v303: u32;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v261: u32;
	let mut v264: u64;
	let mut v265: u32;
	let mut v267: bool;
	let mut v304: bool;
	let mut v217: u32;
	let mut v221: u32;
	let mut v222: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v272: u32;
	let mut v277: u32;
	let mut v281: u32;
	let mut v282: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v352: R<2>;
	let mut v353: u32;
	let mut v240: bool;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v231: u64;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v235: u32;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v313: u32;
	let mut v317: u32;
	let mut v318: bool;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v324: u32;
	let mut v326: bool;
	let mut v354: bool;
	let mut v245: R<2>;
	let mut v247: u32;
	let mut v291: u32;
	let mut v329: bool;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v387: R<2>;
	let mut v388: u32;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v363: u32;
	let mut v367: u32;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v394: bool;
	let mut v299: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v409: u32;
	let mut v412: u32;
	let mut v416: u32;
	let mut v420: u32;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v349: u32;
	let mut v384: u32;
	let mut v429: bool;
	let mut v440: R<2>;
	let mut v441: u32;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v569: u32;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v447: bool;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v582: bool;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v557: u32;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v460: u32;
	let mut v464: u32;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v478: u32;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v484: u32;
	let mut v599: u32;
	let mut v602: u32;
	let mut v606: u32;
	let mut v610: u32;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v618: R<2>;
	let mut v619: u64;
	let mut v620: u32;
	let mut v621: u64;
	let mut v623: u32;
	let mut v624: u64;
	let mut v626: u64;
	let mut v628: i64;
	let mut v629: i32;
	let mut v630: u32;
	let mut v632: u32;
	let mut v635: i64;
	let mut v636: u32;
	let mut v637: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: bool;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v660: bool;
	let mut v674: R<2>;
	let mut v675: u32;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v1019: u64;
	let mut v1021: u32;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1027: bool;
	let mut v554: u32;
	let mut v505: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v684: bool;
	let mut v671: R<2>;
	let mut v672: bool;
	let mut v1029: u64;
	let mut v513: bool;
	let mut v516: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: bool;
	let mut v977: u32;
	let mut v530: u32;
	let mut v534: u32;
	let mut v535: bool;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v541: R<2>;
	let mut v521: R<2>;
	let mut v524: R<2>;
	let mut v692: u32;
	let mut v697: u32;
	let mut v701: u32;
	let mut v702: u32;
	let mut v706: u32;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v720: u32;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v726: u32;
	let mut v547: bool;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v552: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v748: u64;
	let mut v749: u32;
	let mut v752: R<2>;
	let mut v753: u32;
	let mut v754: R<2>;
	let mut v974: u32;
	let mut v755: bool;
	let mut v780: bool;
	let mut v757: R<2>;
	let mut v784: R<2>;
	let mut v787: R<2>;
	let mut v758: R<2>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v772: u64;
	let mut v773: u32;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: u32;
	let mut v778: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v816: R<2>;
	let mut v818: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v792: bool;
	let mut v895: R<2>;
	let mut v896: u32;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v832: R<2>;
	let mut v834: R<2>;
	let mut v839: bool;
	let mut v800: u32;
	let mut v802: R<2>;
	let mut v805: R<2>;
	let mut v899: bool;
	let mut v844: u32;
	let mut v845: u32;
	let mut v846: bool;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: bool;
	let mut v852: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: bool;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: bool;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v858: bool;
	let mut v859: R<2>;
	let mut v862: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: bool;
	let mut v812: u32;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v931: R<2>;
	let mut v934: R<2>;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: bool;
	let mut v863: R<2>;
	let mut v866: R<2>;
	let mut v868: R<2>;
	let mut v874: R<2>;
	let mut v943: R<2>;
	let mut v944: u32;
	let mut v945: u32;
	let mut v946: bool;
	let mut v947: R<2>;
	let mut v950: R<2>;
	let mut v966: R<2>;
	let mut v968: R<4>;
	let mut v969: R<2>;
	let mut v875: bool;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v954: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: bool;
	let mut v963: u32;
	let mut v880: R<2>;
	let mut v882: R<2>;
	let mut v888: R<2>;
	let mut v890: R<2>;
	v28 = k;
	v59 = R([vdupq_n_u32(0); 2]);
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (cx.fp as u64).wrapping_add(7936);
	v92 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v94 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v94 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	core::ptr::copy((v92 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v97 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v97 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v101 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v97);
			v105 = a1.wrapping_add((((v97.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v108 = a2.wrapping_add(((v97.wrapping_mul(v89) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = a4.wrapping_add(v114);
			v116 = a5.wrapping_add(v114);
			v119 = add_r(splat(a27.wrapping_sub(v101).wrapping_mul(8u32) as u32), a28);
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
				v158 = (cx.fp as u64).wrapping_add(19968);
				v159 = (cx.fp as u64).wrapping_add(26624);
				ib62032ab51178294(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v154, v91, v108);
				v161 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v161 as u64) as *const u8, (v159 as u64) as *mut u8, 208);
				core::ptr::copy((v159 as u64) as *const u8, (v158 as u64) as *mut u8, 208);
				v165 = (((v105.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v166 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v154, v91, v165);
				v167 = iee00458a732f3ac3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v154, v91, v108);
				v169 = (((v166.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v171 = (((v166.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v173 = (((v166.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v174 = v166.wrapping_add(504u64);
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				(v178, v179) = (v154, 0u32);
				'l13: loop {
					'b18: {
						v180 = any(&v178);
						if v180 {
							v183 = splat(if ((v179 < v167)) { u32::MAX } else { 0 });
							v184 = and_r(v178, v183);
							v185 = any(&v184);
							if v185 {
								'b23: {
									v189 = 1200u32.wrapping_add(16u32.wrapping_mul(v179));
									v192 = (((v166.wrapping_add(((v189 as u64))) as u64)) as *const u32).read_unaligned();
									v196 = (((v166.wrapping_add(((v189.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v200 = (((v166.wrapping_add(((v189.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v201 = (v200 == 0u32);
									if v201 {
										v205 = bsl_r(v184, splat(if ((v196 > 0u32)) { u32::MAX } else { 0 }), splat(if v201 { u32::MAX } else { 0 }));
										v208 = v205;
										break 'b23;
									} else {
										v208 = splat(if v201 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								'b35: {
									v209 = v208;
									v210 = and_r(v184, v209);
									v211 = any(&v210);
									if v211 {
										'b40: {
											v217 = (((v166.wrapping_add(((v173.wrapping_add(4u32.wrapping_mul(v192)) as u64))) as u64)) as *const u32).read_unaligned();
											v221 = (((v166.wrapping_add(((v217.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v222 = (v221 != 0u32);
											v223 = splat(if v222 { u32::MAX } else { 0 });
											v224 = and_r(v210, v223);
											v225 = any(&v224);
											if v225 {
												v240 = ia300525d37735e87(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v224, v166, v217);
												v241 = bsl_r(v224, splat(if v240 { u32::MAX } else { 0 }), splat(if v222 { u32::MAX } else { 0 }));
												v244 = v241;
												break 'b40;
											} else {
												v244 = splat(if v222 { u32::MAX } else { 0 });
												break 'b40;
											}
										}
										v245 = bsl_r(v210, v244, splat(if false { u32::MAX } else { 0 }));
										v228 = v245;
										break 'b35;
									} else {
										v228 = splat(if false { u32::MAX } else { 0 });
										break 'b35;
									}
								}
								v231 = v166.wrapping_add(((v189.wrapping_add(8u32) as u64)));
								v232 = v228;
								v233 = bic_r(v184, v232);
								v235 = (words2(bsl_r(v233, splat(0u32 as u32), splat(1u32 as u32)))[first(&v184) & 7] as u32);
								(((v231 as u64)) as *mut u32).write_unaligned(v235);
								v237 = bic_r(v184, v153);
								v238 = any(&v237);
								if v238 {
									v247 = v179.wrapping_add(1u32);
									(v178, v179) = (v237, v247);
									continue 'l13;
								} else {
									(v250, v251) = (v154, 0u32);
									break 'b18;
								}
							} else {
								(v250, v251) = (v154, 0u32);
								break 'b18;
							}
						} else {
							(v250, v251) = (v154, 0u32);
							break 'b18;
						}
					}
					'l18: loop {
						'b26: {
							v252 = any(&v250);
							if v252 {
								v255 = splat(if ((v251 < v167)) { u32::MAX } else { 0 });
								v256 = and_r(v250, v255);
								v257 = any(&v256);
								if v257 {
									'b36: {
										v261 = 1200u32.wrapping_add(16u32.wrapping_mul(v251));
										v264 = v166.wrapping_add(((v261.wrapping_add(8u32) as u64)));
										v265 = (((v264 as u64)) as *const u32).read_unaligned();
										v267 = (((v265 & 1u32)) != 0u32);
										if v267 {
											v272 = (((v166.wrapping_add(((v261 as u64))) as u64)) as *const u32).read_unaligned();
											v277 = (((v166.wrapping_add(((v173.wrapping_add(4u32.wrapping_mul(v272)) as u64))) as u64)) as *const u32).read_unaligned();
											v281 = (((v166.wrapping_add(((v277.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v282 = ic3b92b2ee0685223(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v256, v166, v167, v173, v281, v281);
											v283 = bsl_r(v256, splat(if v282 { u32::MAX } else { 0 }), splat(if v267 { u32::MAX } else { 0 }));
											v286 = v283;
											break 'b36;
										} else {
											v286 = splat(if v267 { u32::MAX } else { 0 });
											break 'b36;
										}
									}
									'b49: {
										v287 = v286;
										v288 = and_r(v256, v287);
										v289 = any(&v288);
										if v289 {
											v291 = (((v264 as u64)) as *const u32).read_unaligned();
											(((v264 as u64)) as *mut u32).write_unaligned(((v291 | 2u32)));
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v296 = bic_r(v256, v153);
									v297 = any(&v296);
									if v297 {
										v299 = v251.wrapping_add(1u32);
										(v250, v251) = (v296, v299);
										continue 'l18;
									} else {
										(v302, v303) = (v154, 0u32);
										break 'b26;
									}
								} else {
									(v302, v303) = (v154, 0u32);
									break 'b26;
								}
							} else {
								(v302, v303) = (v154, 0u32);
								break 'b26;
							}
						}
						'l26: loop {
							'b39: {
								v304 = any(&v302);
								if v304 {
									v307 = splat(if ((v303 < v167)) { u32::MAX } else { 0 });
									v308 = and_r(v302, v307);
									v309 = any(&v308);
									if v309 {
										'b50: {
											v313 = 1200u32.wrapping_add(16u32.wrapping_mul(v303));
											v317 = (((v166.wrapping_add(((v313.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v318 = (v317 == 0u32);
											v319 = splat(if v318 { u32::MAX } else { 0 });
											v320 = and_r(v308, v319);
											v324 = (((base_on(&v320, (v166.wrapping_add(((v313.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v326 = (v318 & ((v324 > 0u32)));
											if v326 {
												v329 = iaacfdeb5f9665486(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v308, v166, v167, v173, v303);
												v330 = bsl_r(v308, splat(if v329 { u32::MAX } else { 0 }), splat(if v326 { u32::MAX } else { 0 }));
												v333 = v330;
												break 'b50;
											} else {
												v333 = splat(if v326 { u32::MAX } else { 0 });
												break 'b50;
											}
										}
										'b62: {
											v334 = v333;
											v335 = and_r(v308, v334);
											v336 = any(&v335);
											if v336 {
												v340 = v166.wrapping_add(((v313.wrapping_add(8u32) as u64)));
												v341 = (((v340 as u64)) as *const u32).read_unaligned();
												(((v340 as u64)) as *mut u32).write_unaligned(((v341 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v346 = bic_r(v308, v153);
										v347 = any(&v346);
										if v347 {
											v349 = v303.wrapping_add(1u32);
											(v302, v303) = (v346, v349);
											continue 'l26;
										} else {
											(v352, v353) = (v154, 0u32);
											break 'b39;
										}
									} else {
										(v352, v353) = (v154, 0u32);
										break 'b39;
									}
								} else {
									(v352, v353) = (v154, 0u32);
									break 'b39;
								}
							}
							'l39: loop {
								'b53: {
									v354 = any(&v352);
									if v354 {
										v357 = splat(if ((v353 < v167)) { u32::MAX } else { 0 });
										v358 = and_r(v352, v357);
										v359 = any(&v358);
										if v359 {
											'b63: {
												v363 = 1200u32.wrapping_add(16u32.wrapping_mul(v353));
												v367 = (((v166.wrapping_add(((v363.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v370 = splat(if ((((v367 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v371 = and_r(v358, v370);
												v372 = any(&v371);
												if v372 {
													(((v166.wrapping_add(((v363.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v381 = bic_r(v358, v153);
											v382 = any(&v381);
											if v382 {
												v384 = v353.wrapping_add(1u32);
												(v352, v353) = (v381, v384);
												continue 'l39;
											} else {
												(v387, v388, v389, v390, v391, v392, v393) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v387, v388, v389, v390, v391, v392, v393) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v387, v388, v389, v390, v391, v392, v393) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v394 = any(&v387);
										if v394 {
											v403 = splat(if ((v388 < v167)) { u32::MAX } else { 0 });
											v404 = and_r(v387, v403);
											v405 = any(&v404);
											if v405 {
												'b76: {
													v409 = 1200u32.wrapping_add(16u32.wrapping_mul(v388));
													v412 = (((v166.wrapping_add(((v409 as u64))) as u64)) as *const u32).read_unaligned();
													v416 = (((v166.wrapping_add(((v409.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v420 = (((v166.wrapping_add(((v409.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v422 = splat(if ((v420 != 0u32)) { u32::MAX } else { 0 });
													v423 = and_r(v404, v422);
													v424 = bic_r(v404, v423);
													v425 = bic_r(v424, v153);
													v426 = any(&v425);
													if v426 {
														v429 = i64b5c7ba69cf3b1b(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v425, v166, v167, v173, v388);
														(v440, v441, v442, v443, v444, v445, v446) = (v425, 0u32, v389, v390, v391, v392, v393);
														'l75: loop {
															v447 = any(&v440);
															if v447 {
																v450 = splat(if ((v441 < v416)) { u32::MAX } else { 0 });
																v451 = and_r(v440, v450);
																v452 = any(&v451);
																if v452 {
																	'b101: {
																		'b97: {
																			v460 = (((v166.wrapping_add(((v173.wrapping_add(4u32.wrapping_mul(v412.wrapping_add(v441))) as u64))) as u64)) as *const u32).read_unaligned();
																			v464 = (((v166.wrapping_add(((v460.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v466 = splat(if ((v464 == 0u32)) { u32::MAX } else { 0 });
																			v467 = and_r(v451, v466);
																			v468 = bic_r(v451, v467);
																			v470 = splat(if ((v464 == 2u32)) { u32::MAX } else { 0 });
																			v471 = and_r(v468, v470);
																			v472 = bsl_r(v471, splat(3u32 as u32), splat(0u32 as u32));
																			v473 = orr_r(v467, v471);
																			v474 = bic_r(v468, v473);
																			v478 = (((base_on(&v474, (v166.wrapping_add(((v460.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v480 = splat(if ((v478 == 4294967295u32)) { u32::MAX } else { 0 });
																			v481 = bic_r(v474, v480);
																			v484 = (words2(bsl_r(v474, bsl_r(v481, splat(2u32 as u32), splat(1u32 as u32)), v472))[first(&v451) & 7] as u32);
																			if v429 {
																				if ((v484 == 3u32)) {
																					(v493, v494, v495, v496, v497) = (v442, v443, v444, v445, v446);
																					break 'b101;
																				} else {
																					break 'b97;
																				}
																			} else {
																				break 'b97;
																			}
																		}
																		if v452 {
																			'b115: {
																				if ((v484 == 0u32)) {
																					v505 = bsl_r(v451, add_r(v442, splat(1u32 as u32)), v442);
																					(v509, v510, v511, v512) = (v505, v443, v444, v445);
																					break 'b115;
																				} else {
																					if ((v484 == 1u32)) {
																						v516 = bsl_r(v451, add_r(v443, splat(1u32 as u32)), v443);
																						(v509, v510, v511, v512) = (v442, v516, v444, v445);
																						break 'b115;
																					} else {
																						if ((v484 == 2u32)) {
																							v521 = bsl_r(v451, add_r(v444, splat(1u32 as u32)), v444);
																							(v509, v510, v511, v512) = (v442, v443, v521, v445);
																							break 'b115;
																						} else {
																							v524 = bsl_r(v451, add_r(v445, splat(1u32 as u32)), v445);
																							(v509, v510, v511, v512) = (v442, v443, v444, v524);
																							break 'b115;
																						}
																					}
																				}
																			}
																			'b130: {
																				v513 = (v484 == 2u32);
																				if v513 {
																					'b133: {
																						v530 = (((v166.wrapping_add(((v460.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v534 = (((v166.wrapping_add(((v460.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v535 = (v530 == v534);
																						v536 = splat(if v535 { u32::MAX } else { 0 });
																						v537 = bic_r(v451, v536);
																						v538 = any(&v537);
																						if v538 {
																							v547 = ic3b92b2ee0685223(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v537, v166, v167, v173, v530, v534);
																							v548 = bsl_r(v537, splat(if v547 { u32::MAX } else { 0 }), splat(if v535 { u32::MAX } else { 0 }));
																							v551 = v548;
																							break 'b133;
																						} else {
																							v551 = splat(if v535 { u32::MAX } else { 0 });
																							break 'b133;
																						}
																					}
																					v552 = bsl_r(v451, v551, splat(if v513 { u32::MAX } else { 0 }));
																					v541 = v552;
																					break 'b130;
																				} else {
																					v541 = splat(if v513 { u32::MAX } else { 0 });
																					break 'b130;
																				}
																			}
																			v542 = v541;
																			v543 = and_r(v451, v542);
																			v545 = bsl_r(v543, add_r(v446, splat(1u32 as u32)), v446);
																			(v493, v494, v495, v496, v497) = (v509, v510, v511, v512, v545);
																			break 'b101;
																		} else {
																			(v493, v494, v495, v496, v497) = (v442, v443, v444, v445, v446);
																			break 'b101;
																		}
																	}
																	v498 = bic_r(v451, v153);
																	v499 = any(&v498);
																	if v499 {
																		v554 = v441.wrapping_add(1u32);
																		(v440, v441, v442, v443, v444, v445, v446) = (v498, v554, v493, v494, v495, v496, v497);
																		continue 'l75;
																	} else {
																		(v432, v433, v434, v435, v436) = (v493, v494, v495, v496, v497);
																		break 'b76;
																	}
																} else {
																	(v432, v433, v434, v435, v436) = (v442, v443, v444, v445, v446);
																	break 'b76;
																}
															} else {
																(v432, v433, v434, v435, v436) = (v442, v443, v444, v445, v446);
																break 'b76;
															}
														}
													} else {
														(v432, v433, v434, v435, v436) = (v389, v390, v391, v392, v393);
														break 'b76;
													}
												}
												v437 = bic_r(v404, v153);
												v438 = any(&v437);
												if v438 {
													v557 = v388.wrapping_add(1u32);
													(v387, v388, v389, v390, v391, v392, v393) = (v437, v557, v432, v433, v434, v435, v436);
													continue 'l53;
												} else {
													(v396, v397, v398, v399, v400) = (v432, v433, v434, v436, v435);
													break 'b66;
												}
											} else {
												(v396, v397, v398, v399, v400) = (v389, v390, v391, v393, v392);
												break 'b66;
											}
										} else {
											(v396, v397, v398, v399, v400) = (v389, v390, v391, v393, v392);
											break 'b66;
										}
									}
									if v155 {
										v561 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), v396));
										v563 = add_r(v561, mul_r(splat(4u32 as u32), v397));
										v565 = add_r(v563, mul_r(splat(4u32 as u32), v398));
										(v568, v569, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v399, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v582 = any(&v568);
												if v582 {
													v593 = splat(if ((v569 < v167)) { u32::MAX } else { 0 });
													v594 = and_r(v568, v593);
													v595 = any(&v594);
													if v595 {
														'b98: {
															v599 = 1200u32.wrapping_add(16u32.wrapping_mul(v569));
															v602 = (((v166.wrapping_add(((v599 as u64))) as u64)) as *const u32).read_unaligned();
															v606 = (((v166.wrapping_add(((v599.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v610 = (((v166.wrapping_add(((v599.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v612 = splat(if ((v610 != 0u32)) { u32::MAX } else { 0 });
															v613 = and_r(v594, v612);
															v614 = any(&v613);
															if v614 {
																v618 = bsl_r(v613, add_r(v570, splat(1u32 as u32)), v570);
																v619 = (cx.fp as u64).wrapping_add(20144);
																v620 = (((v619 as u64)) as *const u32).read_unaligned();
																v621 = (cx.fp as u64).wrapping_add(45568);
																core::ptr::copy((v91 as u64) as *const u8, (v621 as u64) as *mut u8, 176);
																v623 = i2f3d2bc6c36b997e(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v621, v620, v569);
																v624 = (cx.fp as u64).wrapping_add(51968);
																i1ab6337c4d831cea(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v621, v623);
																v626 = (cx.fp as u64).wrapping_add(64000);
																core::ptr::copy((v626 as u64) as *const u8, (v624 as u64) as *mut u8, 80);
																v628 = ia43c9a601ab6770c(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v624, v569, 0u32);
																v629 = (v628 as i32);
																v630 = (((v619 as u64)) as *const u32).read_unaligned();
																core::ptr::copy((v91 as u64) as *const u8, (v621 as u64) as *mut u8, 176);
																v632 = i2f3d2bc6c36b997e(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v621, v630, v569);
																i1ab6337c4d831cea(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v621, v632);
																core::ptr::copy((v626 as u64) as *const u8, (v624 as u64) as *mut u8, 80);
																v635 = ia43c9a601ab6770c(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v624, v569, 1u32);
																v636 = (v635 as u32);
																v637 = ceq_r(v571, splat(0u32 as u32));
																v639 = orr_r(v637, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v629 as u32).0[r]), vreinterpretq_s32_u32(v572.0[r])))));
																v640 = ceq_r(splat(v629 as u32), v572);
																v644 = orr_r(v639, and_r(v640, clt_r(splat(v636 as u32), v573)));
																v645 = and_r(v613, v644);
																v646 = bsl_r(v645, splat(v629 as u32), v572);
																v647 = bsl_r(v645, splat(v636 as u32), v573);
																v648 = bsl_r(v645, splat(v610 as u32), v571);
																(v651, v652, v653, v654, v655) = (v613, v618, v648, v646, v647);
																break 'b98;
															} else {
																(v651, v652, v653, v654, v655) = (v59, v570, v571, v572, v573);
																break 'b98;
															}
														}
														'b112: {
															v656 = bic_r(v594, v651);
															v657 = bic_r(v656, v153);
															v658 = any(&v657);
															if v658 {
																v660 = i64b5c7ba69cf3b1b(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v657, v166, v167, v173, v569);
																(v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v657, 0u32, v574, v575, v576, v577, v578, v579, v580, v581);
																'l111: loop {
																	v684 = any(&v674);
																	if v684 {
																		v687 = splat(if ((v675 < v606)) { u32::MAX } else { 0 });
																		v688 = and_r(v674, v687);
																		v689 = any(&v688);
																		if v689 {
																			'b137: {
																				'b136: {
																					v692 = v602.wrapping_add(v675);
																					v697 = (((v166.wrapping_add(((v173.wrapping_add(4u32.wrapping_mul(v692)) as u64))) as u64)) as *const u32).read_unaligned();
																					v701 = (((v166.wrapping_add(((v697.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v702 = v697.wrapping_add(48u32);
																					v706 = (((v166.wrapping_add(((v697.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v708 = splat(if ((v706 == 0u32)) { u32::MAX } else { 0 });
																					v709 = and_r(v688, v708);
																					v710 = bic_r(v688, v709);
																					v712 = splat(if ((v706 == 2u32)) { u32::MAX } else { 0 });
																					v713 = and_r(v710, v712);
																					v714 = bsl_r(v713, splat(3u32 as u32), splat(0u32 as u32));
																					v715 = orr_r(v709, v713);
																					v716 = bic_r(v710, v715);
																					v720 = (((base_on(&v716, (v166.wrapping_add(((v697.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v722 = splat(if ((v720 == 4294967295u32)) { u32::MAX } else { 0 });
																					v723 = bic_r(v716, v722);
																					v726 = (words2(bsl_r(v716, bsl_r(v723, splat(2u32 as u32), splat(1u32 as u32)), v714))[first(&v688) & 7] as u32);
																					if v660 {
																						if ((v726 == 3u32)) {
																							(v735, v736, v737, v738, v739, v740, v741, v742) = (v676, v677, v678, v679, v680, v681, v682, v683);
																							break 'b137;
																						} else {
																							break 'b136;
																						}
																					} else {
																						break 'b136;
																					}
																				}
																				if v689 {
																					v748 = v166.wrapping_add(((v697.wrapping_add(8u32) as u64)));
																					v749 = (((v748 as u64)) as *const u32).read_unaligned();
																					(v752, v753, v754) = (v688, 0u32, splat(4294967295u32 as u32));
																					'l142: loop {
																						'b147: {
																							v755 = any(&v752);
																							if v755 {
																								'b148: {
																									v780 = (v753 < 8u32);
																									if v780 {
																										v784 = bsl_r(v752, ceq_r(v754, splat(4294967295u32 as u32)), splat(if v780 { u32::MAX } else { 0 }));
																										v787 = v784;
																										break 'b148;
																									} else {
																										v787 = splat(if v780 { u32::MAX } else { 0 });
																										break 'b148;
																									}
																								}
																								v788 = v787;
																								v789 = and_r(v752, v788);
																								v790 = any(&v789);
																								if v790 {
																									'b161: {
																										v792 = (v749 != 0u32);
																										if v792 {
																											v800 = (((v166.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v753))) as u64))) as u64)) as *const u32).read_unaligned();
																											v802 = bsl_r(v789, splat(if ((v800 == v749)) { u32::MAX } else { 0 }), splat(if v792 { u32::MAX } else { 0 }));
																											v805 = v802;
																											break 'b161;
																										} else {
																											v805 = splat(if v792 { u32::MAX } else { 0 });
																											break 'b161;
																										}
																									}
																									v806 = v805;
																									v807 = and_r(v789, v806);
																									v808 = bsl_r(v807, splat(v753 as u32), v754);
																									v809 = bic_r(v789, v153);
																									v810 = any(&v809);
																									if v810 {
																										v812 = v753.wrapping_add(1u32);
																										(v752, v753, v754) = (v809, v812, v808);
																										continue 'l142;
																									} else {
																										v757 = v808;
																										break 'b147;
																									}
																								} else {
																									v757 = v754;
																									break 'b147;
																								}
																							} else {
																								v757 = v754;
																								break 'b147;
																							}
																						}
																						'b153: {
																							v758 = bic_r(v688, v153);
																							if any(&v758) { (((v166.wrapping_add(((v697.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v757)[last(&v758)] as u32)); }
																							v763 = ceq_r(v757, splat(4294967295u32 as u32));
																							v764 = (v726 == 0u32);
																							v766 = and_r(v763, splat(if v764 { u32::MAX } else { 0 }));
																							v767 = and_r(v758, v766);
																							v769 = bsl_r(v767, add_r(v676, splat(1u32 as u32)), v676);
																							v772 = v166.wrapping_add(((v697.wrapping_add(28u32) as u64)));
																							v773 = (((base_on(&v758, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																							v775 = cgt_r(splat(v773 as u32), v677);
																							v776 = and_r(v758, v775);
																							v777 = (((base_on(&v776, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																							v778 = bsl_r(v776, splat(v777 as u32), v677);
																							if v764 {
																								v816 = bsl_r(v758, add_r(v678, splat(1u32 as u32)), v678);
																								v818 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), v678));
																								{ let i = words2(v818); stj_u32(v758, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v825, v826, v827, v828, v829) = (v816, v679, v680, v681, v682);
																								break 'b153;
																							} else {
																								if ((v726 == 1u32)) {
																									v832 = bsl_r(v758, add_r(v679, splat(1u32 as u32)), v679);
																									v834 = add_r(v561, mul_r(splat(4u32 as u32), v679));
																									{ let i = words2(v834); stj_u32(v758, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v825, v826, v827, v828, v829) = (v678, v832, v680, v681, v682);
																									break 'b153;
																								} else {
																									'b166: {
																										v839 = (v726 == 2u32);
																										if v839 {
																											'b172: {
																												v844 = (((base_on(&v758, (v166.wrapping_add(((v702.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v845 = (((base_on(&v758, (v748 as u64)) as u64)) as *const u32).read_unaligned();
																												v846 = (v844 == v845);
																												v847 = splat(if v846 { u32::MAX } else { 0 });
																												v848 = bic_r(v758, v847);
																												v849 = any(&v848);
																												if v849 {
																													v858 = ic3b92b2ee0685223(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v848, v166, v167, v173, v844, v845);
																													v859 = bsl_r(v848, splat(if v858 { u32::MAX } else { 0 }), splat(if v846 { u32::MAX } else { 0 }));
																													v862 = v859;
																													break 'b172;
																												} else {
																													v862 = splat(if v846 { u32::MAX } else { 0 });
																													break 'b172;
																												}
																											}
																											v863 = bsl_r(v758, v862, splat(if v839 { u32::MAX } else { 0 }));
																											v852 = v863;
																											break 'b166;
																										} else {
																											v852 = splat(if v839 { u32::MAX } else { 0 });
																											break 'b166;
																										}
																									}
																									'b179: {
																										v853 = v852;
																										v854 = and_r(v758, v853);
																										v855 = bic_r(v758, v853);
																										v856 = any(&v854);
																										if v856 {
																											v866 = bsl_r(v854, add_r(v680, splat(1u32 as u32)), v680);
																											v868 = add_r(v563, mul_r(splat(4u32 as u32), v680));
																											{ let i = words2(v868); stj_u32(v854, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v874 = v866;
																											break 'b179;
																										} else {
																											v874 = v680;
																											break 'b179;
																										}
																									}
																									v875 = any(&v855);
																									if v875 {
																										if v839 {
																											v880 = bsl_r(v855, add_r(v681, splat(1u32 as u32)), v681);
																											v882 = add_r(v563, mul_r(splat(4u32 as u32), v681));
																											{ let i = words2(v882); stj_u32(v855, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v825, v826, v827, v828, v829) = (v678, v679, v874, v880, v682);
																											break 'b153;
																										} else {
																											v888 = bsl_r(v855, add_r(v682, splat(1u32 as u32)), v682);
																											v890 = add_r(v565, mul_r(splat(4u32 as u32), v682));
																											{ let i = words2(v890); stj_u32(v855, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v825, v826, v827, v828, v829) = (v678, v679, v874, v681, v888);
																											break 'b153;
																										}
																									} else {
																										(v825, v826, v827, v828, v829) = (v678, v679, v874, v681, v682);
																										break 'b153;
																									}
																								}
																							}
																						}
																						(v895, v896, v897, v898) = (v758, 0u32, splat(v702 as u32), v683);
																						'l158: loop {
																							'b171: {
																								v899 = any(&v895);
																								if v899 {
																									v905 = splat(if ((v896 < v701)) { u32::MAX } else { 0 });
																									v906 = and_r(v895, v905);
																									v907 = any(&v906);
																									if v907 {
																										'b180: {
																											v912 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v897), 1);
																											v913 = add_r(v897, splat(4u32 as u32));
																											v916 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v913), 1);
																											v917 = add_r(v897, splat(8u32 as u32));
																											v920 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v917), 1);
																											v921 = add_r(v897, splat(12u32 as u32));
																											v924 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v921), 1);
																											v925 = add_r(v897, splat(28u32 as u32));
																											v928 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v925), 1);
																											v929 = cne_r(v912, splat(5u32 as u32));
																											v931 = and_r(v929, cne_r(v912, splat(7u32 as u32)));
																											v934 = and_r(v931, ceq_r(and_r(v924, splat(255u32 as u32)), splat(255u32 as u32)));
																											v936 = and_r(v934, cne_r(v928, splat(0u32 as u32)));
																											v937 = v936;
																											v938 = and_r(v906, v937);
																											v939 = any(&v938);
																											if v939 {
																												v943 = orr_r(v920, R(core::array::from_fn(|r| vshlq_u32(v928.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v944 = (words2(v916)[first(&v938) & 7] as u32);
																												v945 = (words2(v943)[first(&v938) & 7] as u32);
																												v946 = i0da1c33545a799dd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v938, v166, v169, v171, v944, v945);
																												v947 = bsl_r(v938, splat(if v946 { u32::MAX } else { 0 }), v936);
																												v950 = v947;
																												break 'b180;
																											} else {
																												v950 = v936;
																												break 'b180;
																											}
																										}
																										v951 = v950;
																										v952 = and_r(v906, v951);
																										v954 = bsl_r(v952, add_r(v898, splat(1u32 as u32)), v898);
																										v959 = bsl_r(v906, add_r(v897, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v920)))), v897);
																										v960 = bic_r(v906, v153);
																										v961 = any(&v960);
																										if v961 {
																											v963 = v896.wrapping_add(1u32);
																											(v895, v896, v897, v898) = (v960, v963, v959, v954);
																											continue 'l158;
																										} else {
																											(v901, v902) = (v959, v954);
																											break 'b171;
																										}
																									} else {
																										(v901, v902) = (v897, v898);
																										break 'b171;
																									}
																								} else {
																									(v901, v902) = (v897, v898);
																									break 'b171;
																								}
																							}
																							if v660 {
																								v966 = add_r(v901, splat(12u32 as u32));
																								v968 = add64(splat64(v166 as u64), cat_w(v966, R([vdupq_n_u32(0); 2])));
																								v969 = ld_u32(base_on(&v758, 0u64.wrapping_add((v166 as u64))), ix_on(v758, v966), 1);
																								{ let i = words2(v966); stj_u32(v758, orr_r(v969, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v735, v736, v737, v738, v739, v740, v741, v742) = (v769, v778, v825, v826, v827, v828, v829, v902);
																								break 'b137;
																							} else {
																								(v735, v736, v737, v738, v739, v740, v741, v742) = (v769, v778, v825, v826, v827, v828, v829, v902);
																								break 'b137;
																							}
																						}
																					}
																				} else {
																					(v735, v736, v737, v738, v739, v740, v741, v742) = (v676, v677, v678, v679, v680, v681, v682, v683);
																					break 'b137;
																				}
																			}
																			v743 = bic_r(v688, v153);
																			v744 = any(&v743);
																			if v744 {
																				v974 = v675.wrapping_add(1u32);
																				(v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v743, v974, v735, v736, v737, v738, v739, v740, v741, v742);
																				continue 'l111;
																			} else {
																				(v663, v664, v665, v666, v667, v668, v669, v670) = (v735, v736, v737, v738, v739, v740, v741, v742);
																				break 'b112;
																			}
																		} else {
																			(v663, v664, v665, v666, v667, v668, v669, v670) = (v676, v677, v678, v679, v680, v681, v682, v683);
																			break 'b112;
																		}
																	} else {
																		(v663, v664, v665, v666, v667, v668, v669, v670) = (v676, v677, v678, v679, v680, v681, v682, v683);
																		break 'b112;
																	}
																}
															} else {
																(v663, v664, v665, v666, v667, v668, v669, v670) = (v574, v575, v576, v577, v578, v579, v580, v581);
																break 'b112;
															}
														}
														v671 = bic_r(v594, v153);
														v672 = any(&v671);
														if v672 {
															v977 = v569.wrapping_add(1u32);
															(v568, v569, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581) = (v671, v977, v652, v653, v654, v655, v663, v664, v665, v666, v667, v668, v669, v670);
															continue 'l77;
														} else {
															(v584, v585, v586, v587, v588, v589, v590) = (v670, v652, v664, v663, v653, v654, v655);
															break 'b88;
														}
													} else {
														(v584, v585, v586, v587, v588, v589, v590) = (v581, v570, v575, v574, v571, v572, v573);
														break 'b88;
													}
												} else {
													(v584, v585, v586, v587, v588, v589, v590) = (v581, v570, v575, v574, v571, v572, v573);
													break 'b88;
												}
											}
											if v155 {
												'b106: {
													(((v166.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v584)[last(&v154)] as u32));
													(((v166.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v585)[last(&v154)] as u32));
													(((v166.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v586)[last(&v154)] as u32));
													(((v166.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v396)[last(&v154)] as u32));
													(((v174 as u64)) as *mut u32).write_unaligned(v175);
													(((v166.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v397)[last(&v154)] as u32));
													(((v166.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v561)[last(&v154)] as u32));
													(((v166.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v398)[last(&v154)] as u32));
													(((v166.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v563)[last(&v154)] as u32));
													(((v166.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v400)[last(&v154)] as u32));
													(((v166.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v565)[last(&v154)] as u32));
													(((v166.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v587)[last(&v154)] as u32));
													(((v166.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v399)[last(&v154)] as u32));
													v1006 = cne_r(v588, splat(0u32 as u32));
													v1007 = and_r(v154, v1006);
													v1008 = any(&v1007);
													if v1008 {
														(((v166.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v588)[last(&v1007)] as u32));
														(((v166.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v589)[last(&v1007)] as i32));
														(((v166.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v590)[last(&v1007)] as u32));
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v1019 = v116.wrapping_add(408u64);
												v1021 = (((v166.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1019 as u64)) as *mut u32).write_unaligned(v1021.wrapping_sub(320u32));
												v1025 = cne_r(v585, splat(0u32 as u32));
												v1026 = and_r(v154, v1025);
												v1027 = any(&v1026);
												if v1027 {
													v1029 = v116.wrapping_add(360u64);
													(((v1029 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v588))[last(&v1026)] as u32));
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

/// `semi_change_clear_items_inner`, called.
pub(super) unsafe fn if2828b0b03d2da08(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v133: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68 as u64)) as *mut u32).write_unaligned(0u32);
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v60, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v60, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v60, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v60, v105);
							if v107 {
								v133 = a1.wrapping_add((((v76.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = ifb76c0ca8293a693(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v43;
								break 'b25;
							}
						}
						v142 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v140 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v83, a3, v142);
						if v61 {
							v145 = v76.wrapping_add(1u32);
							if v61 {
								if ((v145 < v46)) {
									v76 = v145;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_xval`, called.
pub(super) unsafe fn if2a06251aaa2cab3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v10 = add64(a0, splat64(176u64 as u64));
		v11 = lda_u64(v10, v1);
		v14 = lda_u32(add64(v11, cat_w(a1, R([vdupq_n_u32(0); 2]))), v1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = lda_u64(v10, v17);
			v25 = lda_u32(add64(v21, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v17);
			v26 = icc34f8ca76429a34(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v17, a0, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v18);
		if v30 {
			v32 = lda_u64(v10, v18);
			v36 = lda_u32(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v37 = cat_w(v36, R([vdupq_n_u32(0); 2]));
			v41 = lda_u32(add64(v32, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v46 = bsl_w(v18, orr_r(v37, shl64(cat_w(v41, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v29);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v29;
			break 'b6;
		}
	}
	return v49;
}

/// `phase_digests`, called.
pub(super) unsafe fn if30addf4512aca15(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v2: R<2>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: bool;
	let mut v91: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v99: R<4>;
	let mut v101: R<2>;
	v2 = k;
	v19 = lda_u64(a1, v2);
	v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v2);
	(v23, v24) = (0u32, splat64(0u64 as u64));
	'l1: loop {
		'b4: {
			v27 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v23) as u32), a4);
			v29 = clt_r(add_r(splat(v23 as u32), a4), splat(64u32 as u32));
			v32 = and_r(v29, clt_r(v27, v21));
			v33 = and_r(v2, v32);
			v34 = any(&v33);
			if v34 {
				v41 = lda_u64(a1, v33);
				v43 = lda_u32(add64(a1, splat64(36u64 as u64)), v33);
				v44 = mul_r(splat(4u32 as u32), v27);
				v48 = lda_u32(add64(v41, cat_w(add_r(v43, v44), R([vdupq_n_u32(0); 2]))), v33);
				v49 = ib9de666297bed4a7(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v33, a0, v48);
				v50 = bsl_w(v33, v49, splat64(0u64 as u64));
				v51 = lda_u64(a1, v33);
				v53 = lda_u32(add64(a1, splat64(40u64 as u64)), v33);
				v57 = lda_u32(add64(v51, cat_w(add_r(v53, v44), R([vdupq_n_u32(0); 2]))), v33);
				v59 = ceq_r(v57, splat(1u32 as u32));
				v60 = bic_r(v33, v59);
				v63 = bsl_w(v33, bsl_w(v60, sub64(splat64(0u64 as u64), v50), v50), splat64(0u64 as u64));
				v66 = v63;
				break 'b4;
			} else {
				v66 = splat64(0u64 as u64);
				break 'b4;
			}
		}
		'b7: {
			v67 = fla((cx.fp as u64).wrapping_add(14592), 16);
			v68 = fla((cx.fp as u64).wrapping_add(15104), 16);
			if6b0f0434468c804(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v2, v66, a4, a5, a6);
			v70 = fla((cx.fp as u64).wrapping_add(19456), 16);
			cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(19456), &v2, 16);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(15104), &v2, 16);
			if v34 {
				v74 = lda_u64(a2, v33);
				v76 = lda_u32(add64(a2, splat64(8u64 as u64)), v33);
				v80 = add64(v74, cat_w(add_r(v76, mul_r(splat(8u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
				v81 = ld_u64(((cx.fp as u64).wrapping_add(14592)) as *const u8, iota(0), 16);
				sta_u64(v80, v33, add64(v24, v81));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		'b12: {
			v86 = fla((cx.fp as u64).wrapping_add(14600), 16);
			v87 = ld_u64(((cx.fp as u64).wrapping_add(14600)) as *const u8, iota(0), 16);
			v88 = add64(v24, v87);
			v89 = any(&v2);
			if v89 {
				v91 = v23.wrapping_add(a5);
				if v89 {
					if ((v91 < 64u32)) {
						(v23, v24) = (v91, v88);
						continue 'l1;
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
		v37 = ceq_r(a4, splat(0u32 as u32));
		v38 = and_r(v2, v37);
		v39 = any(&v38);
		if v39 {
			v99 = lda_u64(a2, v38);
			v101 = lda_u32(add64(a2, splat64(12u64 as u64)), v38);
			sta_u64(add64(v99, cat_w(add_r(v101, splat(8u32.wrapping_mul(a3) as u32)), R([vdupq_n_u32(0); 2]))), v38, v88);
			return ;
		} else {
			return ;
		}
	}
}

/// `phase_encwords`, called.
pub(super) unsafe fn if3258295891d84ff(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v2: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v116: R<4>;
	let mut v120: R<4>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v159: R<4>;
	let mut v163: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<4>;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	v2 = k;
	v21 = add64(a0, splat64(240u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(300u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 2]))), v2);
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
					v106 = lda_u32(add64(v98, cat_w(add_r(add_r(v100, mul_r(v97, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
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
			v41 = lda_u32(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 2]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v72 = sub_r(a2, v71);
			v73 = fla((cx.fp as u64).wrapping_add(14336), 32);
			v75 = ceq_r(v51, splat(1u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = bsl_r(v76, v56, splat(0u32 as u32));
			v79 = ceq_r(v51, splat(2u32 as u32));
			v80 = bic_r(v2, v79);
			v81 = bsl_r(v80, v61, splat(0u32 as u32));
			v82 = fla((cx.fp as u64).wrapping_add(15360), 32);
			v83 = (l64(v21)[first(&v2) & 7] as u64);
			v85 = eq64(v21, splat64(v83 as u64));
			v86 = bic_r(v2, v85);
			v87 = any(&v86);
			if v87 {
				i188e6830dfb1bddf(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v21, v77, v81, v66);
				v116 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			} else {
				i4c866704357c4359(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v83, v77, v81, v66);
				v120 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			}
		}
		'b14: {
			cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(15360), &v2, 32);
			v124 = and_r(v2, v75);
			v125 = any(&v124);
			if v125 {
				'b15: {
					v127 = fla((cx.fp as u64).wrapping_add(16384), 32);
					v128 = (l64(v21)[first(&v124) & 7] as u64);
					v130 = eq64(v21, splat64(v128 as u64));
					v131 = bic_r(v124, v130);
					v132 = any(&v131);
					if v132 {
						i27c835b3d50b7b0e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v21, v56, v61);
						v159 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					} else {
						ifd3d0e3a3f967393(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v128, v56, v61);
						v163 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(16384), &v124, 32);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v136 = ceq_r(v46, splat(0u32 as u32));
		v137 = bic_r(v2, v136);
		v139 = add_r(v41, bsl_r(v137, splat(56u32 as u32), splat(48u32 as u32)));
		v142 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
		v145 = lda_u32(add64(a1, cat_w(v139, R([vdupq_n_u32(0); 2]))), v2);
		v149 = lo::<2, 4>(add64(v142, mul64(sx64(v145), splat64((8i64 as i64) as u64))));
		v153 = add64(a1, cat_w(add_r(v149, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 2])));
		v155 = i7f301510a8b8ac6b(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, a1, v41, v73, v46, bsl_r(v80, splat(0u32 as u32), v61), v72);
		sta_u64(v153, v2, v155);
		return ;
	}
}

/// `runs_get`, called.
pub(super) unsafe fn if338e60b710b9b91(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<2>;
	let mut v26: R<4>;
	let mut v36: R<4>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ld_u64((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `sk_add_shared`, called.
pub(super) unsafe fn if345c9e908fe28dd(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v11: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v41: R<2>;
	let mut v43: u64;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v118: R<4>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<4>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<4>;
	let mut v98: i64;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	v11 = k;
	v27 = a1;
	v28 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<2, 4>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			icb4a413ca2f6c61a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<2, 4>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words2(v55); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<2, 4>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 2]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

/// `wv_head_col`, called.
pub(super) unsafe fn if383fe2aa886f44b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> i64 {
	let mut v2: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v63: i64;
	let mut v93: i64;
	let mut v65: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v85: u64;
	let mut v86: i64;
	let mut v91: i64;
	'b3: {
		v2 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v29 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a7).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v31 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a1.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v29)) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = (((a1.wrapping_add(((v36.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v40 != 0u32)) {
			v43 = (cx.fp as u64).wrapping_add(37376);
			core::ptr::copy((a0 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
			v45 = (cx.fp as u64).wrapping_add(37552);
			(((v45 as u64)) as *mut u64).write_unaligned(a1);
			v47 = (cx.fp as u64).wrapping_add(37560);
			(((v47 as u64)) as *mut u64).write_unaligned(a4);
			v49 = (cx.fp as u64).wrapping_add(37568);
			(((v49 as u64)) as *mut u64).write_unaligned(a6);
			v51 = (cx.fp as u64).wrapping_add(37576);
			(((v51 as u64)) as *mut u32).write_unaligned(a7);
			v53 = v43.wrapping_add(208u64);
			core::ptr::copy((a5 as u64) as *const u8, (v53 as u64) as *mut u8, 48);
			v55 = (cx.fp as u64).wrapping_add(45568);
			core::ptr::copy((v43 as u64) as *const u8, (v55 as u64) as *mut u8, 256);
			v57 = (cx.fp as u64).wrapping_add(9216);
			core::ptr::copy((v55 as u64) as *const u8, (v57 as u64) as *mut u8, 256);
			v63 = if225e022fb79233c(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v2, v57, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v93 = v63;
			break 'b3;
		} else {
			v65 = (((v21 as u64)) as *const u32).read_unaligned();
			v72 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v65.wrapping_mul(a7).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v73 = (cx.fp as u64).wrapping_add(17664);
			v74 = (cx.fp as u64).wrapping_add(23040);
			i2d6485a1f71b4c23(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v2, a0, a2, v72, a3);
			v76 = (cx.fp as u64).wrapping_add(40960);
			core::ptr::copy((v76 as u64) as *const u8, (v74 as u64) as *mut u8, 168);
			core::ptr::copy((v74 as u64) as *const u8, (v73 as u64) as *mut u8, 168);
			v85 = (((a2.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v72).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
			v86 = (v85 as i64);
			v91 = i0be51a0ff4ade83f(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v2, a1, v73, v86, a6, a7, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v93 = v91;
			break 'b3;
		}
	}
	return v93;
}

/// `runs_set`, called.
pub(super) unsafe fn if3928362ccaefdd4(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<4>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
		sta_u32(v40, v23, (lo::<2, 4>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `reach`, called.
pub(super) unsafe fn if3c3f1fec38a7e9d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words2(bsl_r(v29, (lo::<2, 4>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `work_of`, called.
pub(super) unsafe fn if3cbcdcb9b45c477(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v9: u32;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	v1 = k;
	v8 = fla((cx.fp as u64).wrapping_add(512), 64);
	v9 = (!63u32);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(a0.wrapping_add(((((623u32 & v9)) as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(520), 64);
	{ let i = words2(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v16 = fla((cx.fp as u64).wrapping_add(524), 64);
	{ let i = words2(iota(0)); stj_u32(v1, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(528), 64);
	{ let i = words2(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = mul_r(splat(4u32 as u32), a1);
	v26 = and_r(add_r(add_r(splat(64u32 as u32), v23), splat(63u32 as u32)), splat(v9 as u32));
	v27 = fla((cx.fp as u64).wrapping_add(532), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64).wrapping_add(532)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = and_r(add_r(add_r(v26, v23), splat(63u32 as u32)), splat(v9 as u32));
	v32 = fla((cx.fp as u64).wrapping_add(536), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(536)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = and_r(add_r(add_r(v31, v23), splat(63u32 as u32)), splat(v9 as u32));
	v37 = fla((cx.fp as u64).wrapping_add(540), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64).wrapping_add(540)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = ld_u32(((cx.fp as u64).wrapping_add(524)) as *const u8, iota(0), 64);
	v44 = and_r(add_r(add_r(v36, mul_r(splat(4u32 as u32), add_r(v39, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v45 = fla((cx.fp as u64).wrapping_add(544), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64).wrapping_add(544)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v47 = ld_u32(((cx.fp as u64).wrapping_add(524)) as *const u8, iota(0), 64);
	v52 = and_r(add_r(add_r(v44, mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v53 = fla((cx.fp as u64).wrapping_add(548), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v52, |j| (((cx.fp as u64).wrapping_add(548)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v57 = and_r(add_r(add_r(v52, v23), splat(63u32 as u32)), splat(v9 as u32));
	v58 = fla((cx.fp as u64).wrapping_add(552), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v57, |j| (((cx.fp as u64).wrapping_add(552)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = and_r(add_r(add_r(v57, v23), splat(63u32 as u32)), splat(v9 as u32));
	v63 = fla((cx.fp as u64).wrapping_add(556), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v62, |j| (((cx.fp as u64).wrapping_add(556)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v67 = and_r(add_r(add_r(v62, v23), splat(63u32 as u32)), splat(v9 as u32));
	v68 = fla((cx.fp as u64).wrapping_add(560), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64).wrapping_add(560)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v74 = and_r(add_r(add_r(v67, v71), splat(63u32 as u32)), splat(v9 as u32));
	v75 = fla((cx.fp as u64).wrapping_add(564), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v74, |j| (((cx.fp as u64).wrapping_add(564)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v79 = and_r(add_r(add_r(v74, v23), splat(63u32 as u32)), splat(v9 as u32));
	v80 = fla((cx.fp as u64).wrapping_add(568), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v79, |j| (((cx.fp as u64).wrapping_add(568)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v84 = and_r(add_r(add_r(v79, v71), splat(63u32 as u32)), splat(v9 as u32));
	v85 = fla((cx.fp as u64).wrapping_add(572), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v84, |j| (((cx.fp as u64).wrapping_add(572)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = fla((cx.fp as u64).wrapping_add(3072), 64);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(512), &v1, 64);
	return ;
}

/// `wave_source_scan`'s chunk of every lane.
pub(super) unsafe fn if3d8a2cdce62e0ce(cx: Cx) {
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
	i40fbb7e78b3ac6c2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_source_count`'s chunk of every lane.
pub(super) unsafe fn if43f4f3737b4b1bd(cx: Cx) {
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
	ie589d072b1c87777(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `layer_get`, called.
pub(super) unsafe fn if44789cc00c93f01(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v11: i64;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v90: R<4>;
	let mut v91: bool;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	'b5: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v16 = (l64(a0)[first(&v2) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v23 = lda_u64(add64(a0, splat64(72u64 as u64)), v2);
				v25 = ne64(v23, splat64(0u64 as u64));
				v26 = and_r(v2, v25);
				v27 = any(&v26);
				if v27 {
					{ let a = l64(v23); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v26); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v37 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v2), R([vdupq_n_u32(0); 2]));
				v38 = v37;
				v39 = and_r(v2, v38);
				v40 = any(&v39);
				if v40 {
					v42 = lda_u64(a0, v39);
					v44 = lda_u32(add64(a0, splat64(44u64 as u64)), v39);
					v46 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v39, v42, sub_r(a1, v44), a2);
					(v49, v50) = (v39, v46);
					break 'b9;
				} else {
					(v49, v50) = (v6, splat64(v11 as u64));
					break 'b9;
				}
			}
			v51 = bic_r(v2, v49);
			v52 = any(&v51);
			if v52 {
				'b14: {
					v54 = add64(a0, splat64(32u64 as u64));
					v55 = lda_u64(v54, v51);
					v57 = eq64(v55, splat64(0u64 as u64));
					v58 = and_r(v51, v57);
					v59 = any(&v58);
					if v59 {
						v62 = lda_u64(a0, v58);
						v63 = i5c3fafb5cd586474(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v58, v62, 0u32, a1, a2, 0u64);
						v65 = bsl_w(v58, v63, v50);
						v66 = orr_r(v49, v58);
						(v69, v70) = (v66, v65);
						break 'b14;
					} else {
						(v69, v70) = (v49, v50);
						break 'b14;
					}
				}
				v71 = bic_r(v51, v69);
				v72 = any(&v71);
				if v72 {
					'b19: {
						v75 = lda_u32(add64(a0, splat64(40u64 as u64)), v71);
						v77 = ceq_r(v75, splat(2u32 as u32));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							v83 = lda_u64(v54, v78);
							v85 = lda_u32(add64(a0, splat64(44u64 as u64)), v78);
							v87 = if7648ceb25531255(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v78, v83, sub_r(a1, v85), a2);
							v90 = v87;
							break 'b19;
						} else {
							v90 = splat64(v11 as u64);
							break 'b19;
						}
					}
					'b22: {
						v91 = any(&v79);
						if v91 {
							v93 = lda_u64(v54, v79);
							v95 = lda_u32(add64(a0, splat64(44u64 as u64)), v79);
							v97 = i6847af1f9f148629(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v79, v93, sub_r(a1, v95), a2);
							v98 = bsl_w(v79, v97, v90);
							v101 = v98;
							break 'b22;
						} else {
							v101 = v90;
							break 'b22;
						}
					}
					v102 = bsl_w(v71, v101, v70);
					v31 = v102;
					break 'b5;
				} else {
					v31 = v70;
					break 'b5;
				}
			} else {
				v31 = v50;
				break 'b5;
			}
		} else {
			v29 = i0305c6aead5ec368(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, a1, a2);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `clif_bloom_may`, called.
pub(super) unsafe fn if4b323701051786c(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: u32;
	let mut v53: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v53 = splat(1u32 as u32);
			break 'b3;
		} else {
			v25 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v28 = and_r(v25, splat(v17.wrapping_add(((18446744073709551615u64 as u32))) as u32));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v40 = add_r(splat(v38 as u32), R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v43 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v40), 1);
			v44 = i3dbb92d196fbef5a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a0, splat(a1 as u32), a2);
			v49 = cne_r(and_r(eq64(and_r(v43, v44), v44), splat(1)), splat((0i64 as i32) as u32));
			v50 = bic_r(v4, v49);
			v51 = bsl_r(v50, splat(0u32 as u32), splat(1u32 as u32));
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `clif_f17_parent`, called.
pub(super) unsafe fn if501d498e7fd9892(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v25: u32;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v49: R<2>;
	let mut v61: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	'b4: {
		v2 = k;
		v14 = 0u32;
		v17 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v19 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<2, 4>(v17);
		v25 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v28 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v25)) as u32), v20);
		v29 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v19, v28, 1u32);
		v30 = lo::<2, 4>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<2, 4>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v14 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words2(v63)[first(&v58) & 7] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (words2(v38)[first(&v67) & 7] as u32);
					v69 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v67, a0, a1, a2, 4u32, v68);
					v70 = bsl_r(v67, splat(v69 as u32), v60);
					v71 = bic_r(v58, v67);
					(v58, v59, v60) = (v71, v67, v70);
					continue 'l3;
				} else {
					v73 = bsl_r(v44, v60, v41);
					v49 = v73;
					break 'b4;
				}
			}
		} else {
			v49 = v41;
			break 'b4;
		}
	}
	v50 = ceq_r(v49, splat(0u32 as u32));
	v53 = orr_r(v50, cgt_r(v49, v38));
	v54 = bic_r(v2, v53);
	return bsl_r(v54, sub_r(v38, v49), splat(4294967295u32 as u32));
}

/// `runs_same`, called.
pub(super) unsafe fn if531ae44144dd979(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v52: u32;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v11 = (l64(a0)[first(&v3) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v24, v25, v26, v27) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(splat(v25 as u32), v18);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v41 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, splat(v25 as u32));
							v42 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a2, splat(v25 as u32));
							v44 = ne64(v41, v42);
							v45 = and_r(v37, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
							v47 = orr_r(v27, v45);
							v48 = bic_r(v37, v47);
							v49 = any(&v48);
							if v49 {
								v52 = v25.wrapping_add(1u32);
								(v24, v25, v26, v27) = (v48, v52, v46, v47);
								continue 'l3;
							} else {
								(v30, v31) = (v47, v46);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v3, v30);
				v33 = bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v20 = iebd1136bc6127476(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `i128_min`, called.
pub(super) unsafe fn if57421571a470243(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v5: i64;
	let mut v7: i64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: bool;
	let mut v15: bool;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: i64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v5 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v7 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v9 = (((a0 as u64)) as *const u64).read_unaligned();
		v10 = (v5 < v7);
		if v10 {
			v15 = v10;
			break 'b3;
		} else {
			v13 = (v5 == v7);
			if v13 {
				v18 = (v8 < v9);
				v15 = v18;
				break 'b3;
			} else {
				v15 = v13;
				break 'b3;
			}
		}
	}
	'b8: {
		v16 = (cx.fp as u64).wrapping_add(3328);
		if v15 {
			v23 = v8;
			break 'b8;
		} else {
			v23 = v9;
			break 'b8;
		}
	}
	'b11: {
		(((v16 as u64)) as *mut u64).write_unaligned(v23);
		v25 = (cx.fp as u64).wrapping_add(3336);
		if v15 {
			v29 = v5;
			break 'b11;
		} else {
			v29 = v7;
			break 'b11;
		}
	}
	(((v25 as u64)) as *mut i64).write_unaligned(v29);
	v31 = (cx.fp as u64).wrapping_add(4096);
	core::ptr::copy((v16 as u64) as *const u8, (v31 as u64) as *mut u8, 16);
	v33 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::copy((v31 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `wave_head_header_items`'s chunk of every lane.
pub(super) unsafe fn if5d0009ed3fa5a7f(cx: Cx) {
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
	iba9cc52c37b38104(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_ranges`'s chunk of every lane.
pub(super) unsafe fn if5d91146014c7bd4(cx: Cx) {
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
	i83ee30e525b7b0bc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_rel`, called.
pub(super) unsafe fn if5e030ff0364c3df(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
	let mut v16: u32;
	let mut v14: bool;
	let mut v26: u32;
	let mut v18: bool;
	let mut v19: u32;
	let mut v21: bool;
	let mut v39: bool;
	let mut v35: u8;
	let mut v37: bool;
	let mut v56: u8;
	let mut v40: bool;
	let mut v42: u32;
	let mut v49: u32;
	'b3: {
		v2 = k;
		if ((a2 == 0u32)) {
			v16 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v14 = (a1 < 8u32);
				if v14 {
					v26 = a1;
					break 'b6;
				} else {
					v26 = 8u32;
					break 'b6;
				}
			}
			'b10: {
				if ((0u32 < v26)) {
					(v18, v19) = (false, 0u32);
					'l9: loop {
						'b15: {
							if v18 {
								v39 = v18;
								break 'b15;
							} else {
								v35 = (((a0.wrapping_add(((48u32.wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
								v37 = (((v35 as u32)) == a2);
								v39 = v37;
								break 'b15;
							}
						}
						v40 = any(&v2);
						if v40 {
							v42 = v19.wrapping_add(1u32);
							if v40 {
								'b24: {
									if v14 {
										v49 = a1;
										break 'b24;
									} else {
										v49 = 8u32;
										break 'b24;
									}
								}
								if ((v42 < v49)) {
									(v18, v19) = (v39, v42);
									continue 'l9;
								} else {
									v21 = v39;
									break 'b10;
								}
							} else {
								v21 = v39;
								break 'b10;
							}
						} else {
							v21 = v39;
							break 'b10;
						}
					}
				} else {
					v21 = false;
					break 'b10;
				}
			}
			if ((!v21)) {
				v16 = 2u32;
				break 'b3;
			} else {
				v56 = (((a0.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
				if ((((v56 as u32)) == 0u32)) {
					v16 = 1u32;
					break 'b3;
				} else {
					v16 = 0u32;
					break 'b3;
				}
			}
		}
	}
	return v16;
}

/// `bloom_word_at`, called.
pub(super) unsafe fn if605652097b714e1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v42: R<2>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = i8e6a559207f60924(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])));
			v26 = lda_u64(add64(a0, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v21)), R([vdupq_n_u32(0); 2]))), v2);
			v27 = lo::<2, 4>(v26);
			v30 = cat_w(and_r(v27, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v33 = lda_u32(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 2]))), v2);
			v37 = lo::<2, 4>(add64(v30, mul64(sx64(v33), splat64((8i64 as i64) as u64))));
			v40 = add_r(v37, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
			v44 = v40;
			break 'b3;
		} else {
			v42 = i410151171c9aa647(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2, a3);
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

