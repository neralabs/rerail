//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `bestSplitAndAssignBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb9766389e72cb04(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v10: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v79: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v93: u32;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v97: u32;
	let mut v102: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u32;
	let mut v123: u32;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: bool;
	let mut v146: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v147: u16;
	let mut v148: u32;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: u16;
	let mut v159: u16;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v192: u32;
	let mut v195: u64;
	let mut v196: i32;
	let mut v197: bool;
	let mut v204: R<1>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v217: u64;
	let mut v220: u16;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: u32;
	let mut v235: u32;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v226: i32;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v570: u32;
	let mut v259: R<1>;
	let mut v257: R<1>;
	let mut v576: u32;
	let mut v260: f32;
	let mut v261: i16;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v531: R<1>;
	let mut v532: u32;
	let mut v533: u32;
	let mut v534: u32;
	let mut v538: R<1>;
	let mut v525: u32;
	let mut v578: u32;
	let mut v581: u32;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v527: u16;
	let mut v588: u32;
	let mut v586: u32;
	let mut v582: u32;
	let mut v319: u32;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v549: R<2>;
	let mut v552: u32;
	let mut v553: R<1>;
	let mut v546: u32;
	let mut v589: u32;
	let mut v591: bool;
	let mut v290: u32;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v360: bool;
	let mut v560: bool;
	let mut v599: bool;
	let mut v594: u32;
	let mut v596: u32;
	let mut v597: bool;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v364: R<1>;
	let mut v367: R<1>;
	let mut v600: bool;
	let mut v325: u32;
	let mut v343: R<2>;
	let mut v347: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v382: R<1>;
	let mut v612: u64;
	let mut v403: R<1>;
	let mut v384: R<1>;
	let mut v385: u32;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v455: R<2>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v475: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v623: u32;
	let mut v393: u32;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v425: R<1>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v432: R<2>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v626: i16;
	let mut v627: u32;
	let mut v628: u32;
	let mut v644: u32;
	let mut v645: u32;
	let mut v410: u32;
	let mut v435: u32;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v630: i32;
	let mut v635: R<1>;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v646: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v923: u64;
	let mut v437: u64;
	let mut v438: R<2>;
	let mut v440: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v869: bool;
	let mut v929: u32;
	let mut v927: u32;
	let mut v445: u32;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v676: R<2>;
	let mut v678: R<1>;
	let mut v679: R<2>;
	let mut v682: R<2>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<2>;
	let mut v704: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v657: u32;
	let mut v659: R<1>;
	let mut v660: u32;
	let mut v661: u32;
	let mut v662: u32;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v749: u32;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v756: R<2>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v762: R<1>;
	let mut v763: R<2>;
	let mut v764: R<1>;
	let mut v768: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: bool;
	let mut v883: R<1>;
	let mut v884: R<2>;
	let mut v872: u32;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v940: R<1>;
	let mut v942: R<1>;
	let mut v944: R<1>;
	let mut v946: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v730: bool;
	let mut v786: R<2>;
	let mut v776: u32;
	let mut v777: u32;
	let mut v780: i16;
	let mut v892: R<1>;
	let mut v897: bool;
	let mut v733: R<1>;
	let mut v735: R<1>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v738: R<2>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v746: R<1>;
	let mut v795: bool;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v798: R<2>;
	let mut v905: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v912: R<1>;
	let mut v810: R<2>;
	let mut v815: bool;
	let mut v823: R<1>;
	let mut v826: R<2>;
	let mut v827: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: u32;
	let mut v832: R<1>;
	let mut v835: R<1>;
	let mut v840: R<2>;
	let mut v841: R<1>;
	let mut v844: R<2>;
	let mut v849: R<2>;
	let mut v851: R<1>;
	let mut v854: R<2>;
	let mut v855: R<1>;
	let mut v859: R<1>;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 1]);
		v11 = (*cx.argv.add(0) as u64);
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u32).read_unaligned();
		v40 = R([vdupq_n_u32(0); 1]);
		v41 = (cx.tg as u64).wrapping_add(32);
		v62 = (((v11 as u64)) as *const u32).read_unaligned();
		v64 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v11.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v11.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v74 = (((v11.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v76 = (((v11.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0)) {
			v79 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v83 = (((v32.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v79 >= v83)) {
				return;
			} else {
				v88 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v93 = (((v32.wrapping_add((((v33.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v88 >= v93)) {
					return;
				} else {
					v97 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v102 = (((v32.wrapping_add((((v33.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v97 >= v102)) {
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
	v107 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v108 = iota(cx.lid0);
	v109 = and_r(v108, splat(0xffff));
	if ((v107 >= v62)) {
		return;
	} else {
		'b16: {
			v113 = (v107 as u64);
			v114 = v113.wrapping_mul(28u64);
			v115 = v12.wrapping_add(v114);
			v116 = v15.wrapping_add(v114);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v119 = (((v117 as u16)) as u32);
			if ((v119 != 0u32)) {
				v123 = (((v116.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v123 != 0u32)) {
					v129 = ceq_r(v109, splat(0u32 as u32));
					v130 = any(&v129);
					if v130 {
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b21: {
			v133 = (v119 == 0u32);
			if v133 {
				v146 = 1u32;
				break 'b21;
			} else {
				v142 = (((v116.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v144 = (((v142 as u16)) as u32);
				v146 = v144;
				break 'b21;
			}
		}
		v147 = (v146 as u16);
		v148 = (v147 as u32);
		if ((v148 == 0u32)) {
			v153 = ceq_r(v109, splat(0u32 as u32));
			v154 = any(&v153);
			if v154 {
				(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v157 = (((v115.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v159 = (((v115.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v160 = v107.wrapping_mul(v72);
				v164 = v16.wrapping_add((((v160.wrapping_mul(v68) as u64)).wrapping_mul(32u64)));
				v165 = (v160 as u64);
				v167 = v18.wrapping_add(v165.wrapping_mul(4u64));
				v169 = v23.wrapping_add(v165.wrapping_mul(8u64));
				v170 = v24.wrapping_add(v165);
				v174 = v25.wrapping_add((((v107.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v175 = v165.wrapping_mul(2u64);
				v176 = v26.wrapping_add(v175);
				v177 = v27.wrapping_add(v175);
				v178 = v109;
				v180 = ceq_r(v178, splat(0u32 as u32));
				v181 = any(&v180);
				if v181 {
					'b31: {
						if v133 {
							(((v116.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v204 = { let b = bits(&v180); let x = (v148 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
					(((v41.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words1(v204)[last(&v180)] as u32));
					v207 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v180, 8);
					{ let i = words1(iota(0)); stj_u32(v180, v204, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v210 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v180, splat(v148 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v217 = v22.wrapping_add((((v64.wrapping_add(v107).wrapping_mul(v66).wrapping_add(v119) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v180) & 7] as *const u8, (v217 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v192 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v195 = v19.wrapping_add((((v192 as u64)).wrapping_mul(40u64)));
				v196 = (v147 as i32);
				v197 = ((0i64 as i32) < v196);
				if v197 {
					(v220, v221, v222, v223, v224, v225) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v226 = (v220 as i32);
							v229 = and_r(add_r(splat(v226 as u32), v109), splat(0xffff));
							v230 = v229;
							v232 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v230.0[r]), vreinterpretq_s32_u32(splat(v196 as u32).0[r])) }]);
							v233 = any(&v232);
							if v233 {
								'b45: {
									if v133 {
										v259 = splat(1u32 as u32);
										break 'b45;
									} else {
										v257 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v167 as u64))) as *const u32, v229.0[r], v232.0[r]) }]);
										v259 = v257;
										break 'b45;
									}
								}
								'b61: {
									v260 = f32::from_bits(2139095040u32 as u32);
									v261 = ((-1i64 as i32) as i16);
									v262 = fla((fp as u64).wrapping_add(31232), 12);
									zrob((fp as u64).wrapping_add(31232), &v232, 12);
									zro(at((fp as u64).wrapping_add(31232), iota(0), 12), &v232, 8);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v266 = fla((fp as u64).wrapping_add(31236), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31236)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v268 = fla((fp as u64).wrapping_add(31240), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31240)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v270 = fla((fp as u64).wrapping_add(31744), 12);
									zrob((fp as u64).wrapping_add(31744), &v232, 12);
									zro(at((fp as u64).wrapping_add(31744), iota(0), 12), &v232, 8);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31744)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v274 = fla((fp as u64).wrapping_add(31748), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31748)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v276 = fla((fp as u64).wrapping_add(31752), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31752)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v279 = cne_r(v259, splat(0u32 as u32));
									v280 = and_r(v232, v279);
									v281 = any(&v280);
									if v281 {
										'b70: {
											if v281 {
												v319 = (v157 as u32);
												if ((0u32 < v319)) {
													(v290, v291, v292) = (0u32, splat(v260.to_bits()), splat((-1i64 as i32) as u32));
													'l76: loop {
														v297 = add64(splat64(v164 as u64), mul64(sx64(mul_r(v230, splat(((v157 as i32)) as u32))), splat64(32u64 as u64)));
														v300 = add64(v297, splat64((((v290 as u64)).wrapping_mul(32u64)) as u64));
														v302 = lda_i16(add64(v300, splat64(6u64 as u64)), v280);
														v305 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v302.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
														v306 = and_r(v280, v305);
														v307 = bic_r(v280, v306);
														v308 = lda_u32(v300, v307);
														v310 = R([{ let r = 0usize; vfcmpltq_f32_bits(v308.0[r], v291.0[r]) }]);
														v311 = and_r(v307, v310);
														v312 = bsl_r(v311, v308, v291);
														v314 = bsl_r(v311, splat(((v290 as i32)) as u32), v292);
														if v281 {
															v325 = v290.wrapping_add(1u32);
															if v281 {
																if ((v325 < v319)) {
																	(v290, v291, v292) = (v325, v312, v314);
																	continue 'l76;
																} else {
																	(v316, v317) = (v314, v312);
																	break 'b70;
																}
															} else {
																(v316, v317) = (v314, v312);
																break 'b70;
															}
														} else {
															(v316, v317) = (v314, v312);
															break 'b70;
														}
													}
												} else {
													(v316, v317) = (splat((-1i64 as i32) as u32), splat(v260.to_bits()));
													break 'b70;
												}
											} else {
												(v316, v317) = (splat((-1i64 as i32) as u32), splat(v260.to_bits()));
												break 'b70;
											}
										}
										if v281 {
											v334 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v316.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v335 = and_r(v280, v334);
											v336 = any(&v335);
											if v336 {
												v343 = add64(splat64(v164 as u64), mul64(sx64(mul_r(v230, splat(((v157 as i32)) as u32))), splat64(32u64 as u64)));
												v347 = add64(v343, mul64(cat_w(v316, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
												v349 = lda_i16(add64(v347, splat64(4u64 as u64)), v335);
												v350 = bsl_r(v335, v349, splat(v261 as i32 as u32));
												v352 = lda_i16(add64(v347, splat64(6u64 as u64)), v335);
												v353 = bsl_r(v335, v352, splat(v261 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(31232), iota(0), 12), l64(add64(v347, splat64(8u64 as u64))), &v335, 12);
												cpy(at((fp as u64).wrapping_add(31744), iota(0), 12), l64(add64(v347, splat64(20u64 as u64))), &v335, 12);
												(v285, v286, v287, v288) = (v316, v350, v317, v353);
												break 'b61;
											} else {
												(v285, v286, v287, v288) = (v316, splat(v261 as i32 as u32), v317, splat(v261 as i32 as u32));
												break 'b61;
											}
										} else {
											(v285, v286, v287, v288) = (v316, splat(v261 as i32 as u32), v317, splat(v261 as i32 as u32));
											break 'b61;
										}
									} else {
										(v285, v286, v287, v288) = (splat((-1i64 as i32) as u32), splat(v261 as i32 as u32), splat(v260.to_bits()), splat(v261 as i32 as u32));
										break 'b61;
									}
								}
								if v233 {
									'b88: {
										v360 = (v76 != 0u32);
										if v360 {
											v364 = bsl_r(v232, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v285.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v360 { u32::MAX } else { 0 }));
											v367 = v364;
											break 'b88;
										} else {
											v367 = splat(if v360 { u32::MAX } else { 0 });
											break 'b88;
										}
									}
									'b103: {
										v368 = v367;
										v369 = and_r(v232, v368);
										v373 = lda_u32(add64(splat64(v14 as u64), mul64(sx64(v286), splat64(4u64 as u64))), v369);
										v376 = and_r(v367, ceq_r(v373, splat(2u32 as u32)));
										v377 = and_r(v232, v376);
										v378 = any(&v377);
										if v378 {
											'b107: {
												if v378 {
													if ((0u32 < v70)) {
														(v384, v385, v386, v387) = (v377, 0u32, splat(0u32 as u32), v40);
														'l112: loop {
															v393 = (((base_on(&v384, (v13.wrapping_add((((v107.wrapping_mul(v70).wrapping_add(v385) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v396 = ceq_r(splat(v393 as u32), v285);
															v397 = and_r(v384, v396);
															v398 = bsl_r(v397, splat(v385 as u32), v386);
															v399 = orr_r(v387, v397);
															v400 = bic_r(v384, v399);
															v401 = any(&v400);
															if v401 {
																v410 = v385.wrapping_add(1u32);
																if v401 {
																	if ((v410 < v70)) {
																		(v384, v385, v386, v387) = (v400, v410, v398, v399);
																		continue 'l112;
																	} else {
																		v403 = v398;
																		break 'b107;
																	}
																} else {
																	v403 = v398;
																	break 'b107;
																}
															} else {
																v403 = v398;
																break 'b107;
															}
														}
													} else {
														v403 = splat(0u32 as u32);
														break 'b107;
													}
												} else {
													v403 = splat(0u32 as u32);
													break 'b107;
												}
											}
											if v378 {
												v419 = { let b = bits(&v377); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
												v420 = bsl_r(v377, v419, splat(4294967295u32 as u32));
												v425 = mul_r(add_r(mul_r(add_r(splat(v160 as u32), v229), splat(v70 as u32)), v403), splat(16u32 as u32));
												v428 = add64(splat64(v17 as u64), mul64(cat_w(v425, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v429 = mul_r(v420, splat(16u32 as u32));
												v432 = add64(splat64(v20 as u64), mul64(cat_w(v429, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												if v378 {
													v435 = 0u32;
													'l132: loop {
														v437 = ((v435 as u64)).wrapping_mul(4u64);
														v438 = add64(v432, splat64(v437 as u64));
														v440 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64)).wrapping_add((v437 as u64))) as *const u32, v425.0[r], v377.0[r]) }]);
														{ let i = words1(v429); stj_u32(v377, v440, |j| ((0u64.wrapping_add((v20 as u64)).wrapping_add((v437 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v378 {
															v445 = v435.wrapping_add(1u32);
															if v378 {
																if ((v445 < 16u32)) {
																	v435 = v445;
																	continue 'l132;
																} else {
																	v382 = v420;
																	break 'b103;
																}
															} else {
																v382 = v420;
																break 'b103;
															}
														} else {
															v382 = v420;
															break 'b103;
														}
													}
												} else {
													v382 = v420;
													break 'b103;
												}
											} else {
												v382 = splat(4294967295u32 as u32);
												break 'b103;
											}
										} else {
											v382 = splat(4294967295u32 as u32);
											break 'b103;
										}
									}
									if v233 {
										v455 = add64(splat64(v195 as u64), mul64(cat_w(v229, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										{ let i = words1(v229); stj_u32(v232, v287, |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v229); stj_u16(v232, v286, |j| ((0u64.wrapping_add((v195 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v229); stj_u16(v232, v288, |j| ((0u64.wrapping_add((v195 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										cpy(at(0u64.wrapping_add((v195 as u64)).wrapping_add(8u64), v229, 40), at((fp as u64).wrapping_add(31232), iota(0), 12), &v232, 12);
										cpy(at(0u64.wrapping_add((v195 as u64)).wrapping_add(20u64), v229, 40), at((fp as u64).wrapping_add(31744), iota(0), 12), &v232, 12);
										{ let i = words1(v229); stj_u32(v232, v259, |j| ((0u64.wrapping_add((v195 as u64)).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v229); stj_u32(v232, v382, |j| ((0u64.wrapping_add((v195 as u64)).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										v469 = fla((fp as u64).wrapping_add(34048), 4);
										zrob((fp as u64).wrapping_add(34048), &v232, 4);
										{ let i = words1(iota(0)); stj_u16(v232, splat(v261 as i32 as u32), |j| (((fp as u64).wrapping_add(34048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v472 = fla((fp as u64).wrapping_add(34050), 4);
										{ let i = words1(iota(0)); stj_u16(v232, splat(v261 as i32 as u32), |j| (((fp as u64).wrapping_add(34050)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v475 = add_r(splat(v192 as u32), v229);
										cpy(at(0u64.wrapping_add((v21 as u64)), v475, 4), at((fp as u64).wrapping_add(34048), iota(0), 4), &v232, 4);
										v481 = ceq_r(v286, splat((-1i64 as i32) as u32));
										v482 = v481;
										v483 = bic_r(v232, v482);
										v484 = ld_u32(((fp as u64).wrapping_add(31232)) as *const u8, iota(0), 12);
										v485 = ceq_r(v484, splat((0i64 as i32) as u32));
										v486 = v485;
										v487 = bic_r(v483, v486);
										v488 = ld_u32(((fp as u64).wrapping_add(31236)) as *const u8, iota(0), 12);
										v490 = orr_r(v485, ceq_r(v488, splat((0i64 as i32) as u32)));
										v491 = v490;
										v492 = and_r(v483, v491);
										v493 = ld_u32(((fp as u64).wrapping_add(31744)) as *const u8, iota(0), 12);
										v494 = ceq_r(v493, splat((0i64 as i32) as u32));
										v495 = v494;
										v496 = bic_r(v492, v495);
										v497 = ld_u32(((fp as u64).wrapping_add(31748)) as *const u8, iota(0), 12);
										v501 = orr_r(v481, and_r(v490, orr_r(v494, ceq_r(v497, splat((0i64 as i32) as u32)))));
										v502 = bsl_r(v232, v501, splat(if false { u32::MAX } else { 0 }));
										if ((v226 == (0i64 as i32))) {
											v506 = bsl_r(v232, v259, v221);
											v507 = bsl_r(v232, v501, v222);
											v509 = ceq_r(v502, R([vdupq_n_u32(0); 1]));
											v510 = and_r(v232, v509);
											v511 = any(&v510);
											if v511 {
												v514 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v515 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v516 = { let (_a, _b) = (v514, v515); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
												v518 = bsl_r(v510, v516, v223);
												v519 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v520 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v522 = bsl_r(v510, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v519.0[r]), vreinterpretq_s32_u32(v520.0[r])) }]), v224);
												(v246, v247, v248, v249, v250) = (v502, v506, v507, v518, v522);
												break 'b42;
											} else {
												(v246, v247, v248, v249, v250) = (v502, v506, v507, v223, v224);
												break 'b42;
											}
										} else {
											(v246, v247, v248, v249, v250) = (v502, v221, v222, v223, v224);
											break 'b42;
										}
									} else {
										(v246, v247, v248, v249, v250) = (splat(if false { u32::MAX } else { 0 }), v221, v222, v223, v224);
										break 'b42;
									}
								} else {
									(v246, v247, v248, v249, v250) = (splat(if false { u32::MAX } else { 0 }), v221, v222, v223, v224);
									break 'b42;
								}
							} else {
								(v246, v247, v248, v249, v250) = (splat(if false { u32::MAX } else { 0 }), v221, v222, v223, v224);
								break 'b42;
							}
						}
						'b55: {
							if ((v74 != 0u32)) {
								'b64: {
									v531 = v246;
									v532 = bits(&v531) as u32;
									v533 = (v532.count_ones() as u32);
									v534 = bits(&v531) as u32;
									v538 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v534 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v178.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
									if v233 {
										'b73: {
											v541 = and_r(v232, v531);
											v542 = bic_r(v232, v531);
											v543 = any(&v541);
											if v543 {
												v549 = add64(splat64(v170 as u64), cat_w(v229, R([vdupq_n_u32(0); 1])));
												{ let i = words1(v229); stj_u8(v541, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v552 = v225.wrapping_add(0u32);
												v553 = add_r(splat(v552 as u32), v538);
												{ let i = words1(v553); stj_u16(v541, v229, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v560 = any(&v542);
										if v560 {
											{ let i = words1(v229); stj_u8(v542, splat(0u8 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b64;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								}
								v546 = v225.wrapping_add(v533);
								v525 = v546;
								break 'b55;
							} else {
								v525 = v225;
								break 'b55;
							}
						}
						v527 = (v226.wrapping_add((8i64 as i32)) as u16);
						if ((((v527 as i32)) < v196)) {
							(v220, v221, v222, v223, v224, v225) = (v527, v247, v248, v249, v250, v525);
							continue 'l34;
						} else {
							(v235, v236, v237, v238, v239) = (v525, v248, v247, v249, v250);
							break 'b35;
						}
					}
				} else {
					(v235, v236, v237, v238, v239) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v74 == 0u32)) {
				return;
			} else {
				'b48: {
					v570 = v148.wrapping_sub(v235);
					if ((v570 == 0u32)) {
						v576 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v570 > v235)) {
								v578 = v570.wrapping_sub(v235);
								v581 = v578;
								break 'b58;
							} else {
								v581 = 0u32;
								break 'b58;
							}
						}
						v582 = v148.wrapping_add(v581);
						v576 = v582;
						break 'b48;
					}
				}
				'b67: {
					if v133 {
						v588 = 0u32;
						break 'b67;
					} else {
						v586 = (((v116.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v588 = v586;
						break 'b67;
					}
				}
				'b83: {
					v589 = v588.wrapping_add(v148);
					v591 = (v576 > ((v159 as u32)));
					if v591 {
						v599 = v591;
						break 'b83;
					} else {
						v594 = v589.wrapping_add(v576);
						v596 = (((v115.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v597 = (v594 > v596);
						v599 = v597;
						break 'b83;
					}
				}
				v600 = v599;
				if v600 {
					if v181 {
						(((v116.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b104: {
						if v181 {
							v612 = v174.wrapping_add(0u64);
							(((v174.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v612 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b119: {
						if ((v570 > 0u32)) {
							'b127: {
								if v197 {
									(v626, v627, v628) = ((0i64 as i16), 0u32, 0u32);
									'l126: loop {
										'b144: {
											v630 = (((v626 as u16)) as i32);
											v635 = and_r(R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v630 as u32), v109), splat(0xffff)).0[r])))) }]), splat(0xffff));
											v636 = cat_w(v635, R([vdupq_n_u32(0); 1]));
											v638 = add64(splat64(v169 as u64), mul64(v636, splat64(8u64 as u64)));
											v639 = v635;
											v641 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v639.0[r]), vreinterpretq_s32_u32(splat(v196 as u32).0[r])) }]);
											v642 = any(&v641);
											if v642 {
												if ((v630 == (0i64 as i32))) {
													'b163: {
														v669 = bsl_r(v641, v236, splat(if true { u32::MAX } else { 0 }));
														v670 = v669;
														v671 = and_r(v641, v670);
														v672 = bic_r(v641, v670);
														v673 = any(&v671);
														if v673 {
															{ let i = words1(v635); stj_u32(v671, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v635); stj_u32(v671, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b163;
														} else {
															break 'b163;
														}
													}
													v721 = bsl_r(v672, v237, splat((0i64 as i32) as u32));
													v722 = bsl_r(v672, v238, splat(0u32 as u32));
													v723 = bsl_r(v672, v239, splat(if false { u32::MAX } else { 0 }));
													(v653, v654, v655, v656) = (v722, v669, v723, v721);
													break 'b144;
												} else {
													'b164: {
														v676 = add64(splat64(v195 as u64), mul64(v636, splat64(40u64 as u64)));
														v678 = ld_i16((0u64.wrapping_add((v195 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v641, v635), 40);
														v679 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), at(0u64.wrapping_add((v195 as u64)).wrapping_add(8u64), v635, 40), &v641, 12);
														v682 = fla((fp as u64).wrapping_add(33536), 12);
														cpy(at((fp as u64).wrapping_add(33536), iota(0), 12), at(0u64.wrapping_add((v195 as u64)).wrapping_add(20u64), v635, 40), &v641, 12);
														v686 = ceq_r(v678, splat((-1i64 as i32) as u32));
														v687 = v686;
														v688 = bic_r(v641, v687);
														v689 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v690 = ceq_r(v689, splat((0i64 as i32) as u32));
														v691 = v690;
														v692 = bic_r(v688, v691);
														v693 = fla((fp as u64).wrapping_add(33028), 12);
														v694 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v696 = orr_r(v690, ceq_r(v694, splat((0i64 as i32) as u32)));
														v697 = v696;
														v698 = and_r(v688, v697);
														v699 = ld_u32(((fp as u64).wrapping_add(33536)) as *const u8, iota(0), 12);
														v700 = ceq_r(v699, splat((0i64 as i32) as u32));
														v701 = v700;
														v702 = bic_r(v698, v701);
														v703 = fla((fp as u64).wrapping_add(33540), 12);
														v704 = ld_u32(((fp as u64).wrapping_add(33540)) as *const u8, iota(0), 12);
														v709 = bsl_r(v641, orr_r(v686, and_r(v696, orr_r(v700, ceq_r(v704, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v710 = v709;
														v711 = and_r(v641, v710);
														v712 = bic_r(v641, v710);
														v713 = any(&v711);
														if v713 {
															{ let i = words1(v635); stj_u32(v711, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v635); stj_u32(v711, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b164;
														} else {
															break 'b164;
														}
													}
													v730 = any(&v712);
													if v730 {
														v733 = ld_u32((0u64.wrapping_add((v195 as u64)).wrapping_add(32u64)) as *const u8, ix_on(v712, v635), 40);
														v735 = bsl_r(v712, v733, splat((0i64 as i32) as u32));
														v736 = fla((fp as u64).wrapping_add(33032), 12);
														v737 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v738 = fla((fp as u64).wrapping_add(33544), 12);
														v739 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v740 = { let (_a, _b) = (v737, v739); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
														v742 = bsl_r(v712, v740, splat(0u32 as u32));
														v743 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v744 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v746 = bsl_r(v712, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v743.0[r]), vreinterpretq_s32_u32(v744.0[r])) }]), splat(if false { u32::MAX } else { 0 }));
														(v653, v654, v655, v656) = (v742, v709, v746, v735);
														break 'b144;
													} else {
														(v653, v654, v655, v656) = (splat(0u32 as u32), v709, splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
														break 'b144;
													}
												}
											} else {
												(v653, v654, v655, v656) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
												break 'b144;
											}
										}
										'b167: {
											v657 = { let mut _a = v653.0[0]; for _r in 1..1 { _a = vaddq_u32(_a, v653.0[_r]); } vaddvq_u32(_a) };
											v659 = ceq_r(v654, R([vdupq_n_u32(0); 1]));
											v660 = bits(&v659) as u32;
											v661 = (v660.count_ones() as u32);
											v662 = bits(&v659) as u32;
											v666 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v662 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v178.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
											v667 = any(&v659);
											if v667 {
												'b173: {
													v749 = v627.wrapping_add(0u32);
													v750 = add_r(splat(v749 as u32), v666);
													v752 = clt_r(v750, splat(v235 as u32));
													v753 = and_r(v659, v752);
													v754 = bic_r(v659, v752);
													v756 = mul64(cat_w(v750, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
													v758 = ld_u16(base_on(&v753, 0u64.wrapping_add((v31 as u64))), ix_on(v753, v750), 2);
													v759 = v758;
													v762 = bsl_r(v754, add_r(splat(v148 as u32), sub_r(v750, splat(v235 as u32))), v759);
													v763 = add64(splat64(v176 as u64), v756);
													v764 = and_r(v762, splat(0xffff));
													{ let i = words1(v750); stj_u16(v659, v764, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words1(v750); stj_u16(v659, v635, |j| ((0u64.wrapping_add((v177 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v768 = add_r(splat(1u32 as u32), v750);
													v770 = clt_r(v768, splat(255u32 as u32));
													v771 = and_r(v659, v770);
													v772 = bic_r(v659, v770);
													v773 = any(&v771);
													if v773 {
														v786 = add64(splat64(v170 as u64), cat_w(v762, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v762); stj_u8(v771, and_r(v768, splat(0xff)), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words1(v768); stj_u16(v771, v764, |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b173;
													} else {
														break 'b173;
													}
												}
												'b182: {
													v795 = any(&v772);
													if v795 {
														v798 = add64(splat64(v170 as u64), cat_w(v762, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v762); stj_u8(v772, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b182;
													} else {
														break 'b182;
													}
												}
												'b187: {
													v804 = ceq_r(v655, R([vdupq_n_u32(0); 1]));
													v805 = and_r(v659, v804);
													v806 = bic_r(v659, v804);
													v807 = any(&v805);
													if v807 {
														{ let i = words1(v635); stj_u32(v805, v639, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v810 = add64(v638, splat64(4u64 as u64));
														{ let i = words1(v635); stj_u32(v805, v762, |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b187;
													} else {
														break 'b187;
													}
												}
												'b190: {
													v815 = any(&v806);
													if v815 {
														{ let i = words1(v635); stj_u32(v806, v762, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words1(v635); stj_u32(v806, v639, |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												v823 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v659, v635), 8);
												v826 = add64(splat64(v167 as u64), mul64(sx64(v823), splat64(4u64 as u64)));
												v827 = v656;
												v829 = ceq_r(v827, splat(0u32 as u32));
												v830 = bic_r(v659, v829);
												v831 = ((-1i64 as i32) as u32);
												v832 = R([{ let r = 0usize; vclzq_u32(v827.0[r]) }]);
												v835 = bsl_r(v830, sub_r(splat(31u32 as u32), v832), splat(v831 as u32));
												sta_u32(v826, v659, add_r(v827, R([{ let r = 0usize; vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v835.0[r], vdupq_n_u32(31)))) }])));
												v840 = add64(v638, splat64(4u64 as u64));
												v841 = ld_u32((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v659, v635), 8);
												v844 = add64(splat64(v167 as u64), mul64(sx64(v841), splat64(4u64 as u64)));
												sta_u32(v844, v659, add_r(v827, R([{ let r = 0usize; vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v835.0[r], vdupq_n_u32(31)))) }])));
												v849 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v659, 4);
												v851 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v659, v635), 8);
												{ let i = words1(iota(0)); stj_u16(v659, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v851.0[r])))) }]), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v854 = fla((fp as u64).wrapping_add(35586), 4);
												v855 = ld_u32((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v659, v635), 8);
												{ let i = words1(iota(0)); stj_u16(v659, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v855.0[r])))) }]), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v859 = add_r(splat(v192 as u32), v635);
												cpy(at(0u64.wrapping_add((v21 as u64)), v859, 4), at((fp as u64).wrapping_add(35584), iota(0), 4), &v659, 4);
												break 'b167;
											} else {
												break 'b167;
											}
										}
										v776 = v628.wrapping_add(v657);
										v777 = v627.wrapping_add(v661);
										v780 = (((v630.wrapping_add((8i64 as i32)) as u16)) as i16);
										if ((((((v780 as u16)) as i32)) < v196)) {
											(v626, v627, v628) = (v780, v777, v776);
											continue 'l126;
										} else {
											(v644, v645) = (v777, v776);
											break 'b127;
										}
									}
								} else {
									(v644, v645) = (0u32, 0u32);
									break 'b127;
								}
							}
							v646 = add_r(splat(v644 as u32), v178);
							(v867, v868) = (v10, v646);
							'l135: loop {
								'b158: {
									v869 = any(&v867);
									if v869 {
										v875 = clt_r(v868, splat(v235 as u32));
										v876 = and_r(v867, v875);
										v877 = any(&v876);
										if v877 {
											v883 = ld_u16((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v876, v868), 2);
											v884 = cat_w(v883, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v883); stj_u8(v876, splat(0u8 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words1(v883); stj_u32(v876, splat(0u32 as u32), |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v877 {
												v892 = add_r(v868, splat(8u32 as u32));
												(v867, v868) = (v876, v892);
												continue 'l135;
											} else {
												break 'b158;
											}
										} else {
											break 'b158;
										}
									} else {
										break 'b158;
									}
								}
								v872 = 255u32.min(v576.checked_div(2u32).unwrap_or(0));
								(v895, v896) = (v10, v646);
								'l170: loop {
									v897 = any(&v895);
									if v897 {
										v900 = clt_r(v896, splat(v872 as u32));
										v901 = and_r(v895, v900);
										v902 = any(&v901);
										if v902 {
											v905 = add_r(v896, splat(1u32 as u32));
											{ let i = words1(v905); stj_u16(v901, splat(0u16 as u32), |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v902 {
												v912 = add_r(v896, splat(8u32 as u32));
												(v895, v896) = (v901, v912);
												continue 'l170;
											} else {
												v623 = v645;
												break 'b119;
											}
										} else {
											v623 = v645;
											break 'b119;
										}
									} else {
										v623 = v645;
										break 'b119;
									}
								}
							}
						} else {
							v623 = 0u32;
							break 'b119;
						}
					}
					if v181 {
						'b147: {
							(((v116.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v148);
							(((v116.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v576);
							(((v116.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v623);
							(((v116.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v192);
							v923 = v116.wrapping_add(12u64);
							if v133 {
								v929 = 0u32;
								break 'b147;
							} else {
								v927 = (((v923 as u64)) as *const u32).read_unaligned();
								v929 = v927;
								break 'b147;
							}
						}
						(((v923 as u64)) as *mut u32).write_unaligned(v929.wrapping_add(v148));
						(((v116 as u64)) as *mut u32).write_unaligned(v119.wrapping_add(1u32));
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v570);
						if ((v576 > 0u32)) {
							{ let b = bits(&v180); let xs = words1(splat(1u32 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r | x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v180); let xs = words1(splat(v576 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v180); let xs = words1(splat(v148 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v180); let xs = words1(splat(v570 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							return;
						} else {
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `categoricalBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id352cac347a5f53e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v11 = (((v2 as u64)) as *const u32).read_unaligned();
		v13 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v6 != 0)) {
			v16 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v20 = (((v6.wrapping_add((((v7 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v16 >= v20)) {
				return;
			} else {
				v25 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v30 = (((v6.wrapping_add((((v7.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v25 >= v30)) {
					return;
				} else {
					v34 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v39 = (((v6.wrapping_add((((v7.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v34 >= v39)) {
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
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v44, splat(v11 as u32));
	v47 = bic_r(v1, v46);
	v48 = any(&v47);
	if v48 {
		v51 = mul64(cat_w(v44, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v53 = R([{ let r = 0usize; load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(8 * r), v47.0[r]) }]);
		v54 = add64(splat64(v5 as u64), v51);
		v56 = clt_r(v53, splat(v13 as u32));
		v57 = bic_r(v47, v56);
		v58 = bsl_r(v57, splat(v13 as u32), v53);
		v62 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v58.0[r], v47.0[r]) }]);
		{ let v: R<1> = v62; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v47.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `markCodesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddd0b08ff7c7093c(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v10: u32;
	let mut v12: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v33: u32;
	let mut v38: u32;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v10 = (((v2 as u64)) as *const u32).read_unaligned();
		v12 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v15 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v19 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v15 >= v19)) {
				return;
			} else {
				v24 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v29 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v24 >= v29)) {
					return;
				} else {
					v33 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v38 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v33 >= v38)) {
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
	v43 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v45 = cge_r(v43, splat(v10 as u32));
	v46 = and_r(v1, v45);
	v47 = bic_r(v1, v46);
	v48 = any(&v47);
	if v48 {
		v53 = R([{ let r = 0usize; load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(8 * r), v47.0[r]) }]);
		v55 = clt_r(v53, splat(v12 as u32));
		v56 = bic_r(v47, v55);
		v57 = bsl_r(v56, splat(v12 as u32), v53);
		{ let i = words1(v57); stj_u32(v47, splat(1u32 as u32), |j| ((0u64.wrapping_add((v4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

/// `updatePartitionNumbersBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2a0a702de175961(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<1>;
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
	let mut v20: u32;
	let mut v38: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v82: R<1>;
	let mut v72: u32;
	let mut v77: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v91: u32;
	let mut v94: R<1>;
	let mut v95: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v115: u16;
	let mut v117: u16;
	let mut v118: u32;
	let mut v120: u32;
	let mut v124: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u64;
	let mut v144: u64;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v163: u32;
	let mut v160: u32;
	let mut v161: bool;
	let mut v164: bool;
	let mut v176: u32;
	let mut v185: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v619: bool;
	let mut v622: bool;
	let mut v168: u32;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v169: u32;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v204: bool;
	let mut v624: R<1>;
	let mut v627: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: u16;
	let mut v210: i32;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: u32;
	let mut v217: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v246: u32;
	let mut v247: bool;
	let mut v250: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v631: R<1>;
	let mut v270: R<1>;
	let mut v263: u16;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v280: bool;
	let mut v276: R<1>;
	let mut v277: u32;
	let mut v278: bool;
	let mut v506: R<1>;
	let mut v507: u32;
	let mut v508: u32;
	let mut v509: R<1>;
	let mut v510: u32;
	let mut v511: u32;
	let mut v513: u32;
	let mut v519: u32;
	let mut v282: u32;
	let mut v283: u64;
	let mut v285: u64;
	let mut v286: i32;
	let mut v288: i32;
	let mut v291: bool;
	let mut v523: i32;
	let mut v524: u32;
	let mut v530: R<1>;
	let mut v531: u32;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v520: u32;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v541: R<1>;
	let mut v542: u32;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v585: bool;
	let mut v293: R<1>;
	let mut v300: u64;
	let mut v302: u32;
	let mut v303: u32;
	let mut v304: u32;
	let mut v306: u64;
	let mut v308: u32;
	let mut v310: u32;
	let mut v313: u64;
	let mut v315: u32;
	let mut v317: u32;
	let mut v318: bool;
	let mut v407: R<2>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v413: R<2>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v420: R<2>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v439: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v558: R<1>;
	let mut v561: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<1>;
	let mut v573: R<1>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v580: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v321: u32;
	let mut v325: u64;
	let mut v328: u64;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v462: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v329: bool;
	let mut v471: R<1>;
	let mut v475: R<2>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v485: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v468: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v347: R<1>;
	let mut v352: R<1>;
	let mut v499: R<1>;
	let mut v600: u64;
	let mut v603: u32;
	let mut v604: u32;
	let mut v611: u64;
	let mut v615: R<1>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v377: R<1>;
	let mut v384: R<1>;
	let mut v387: R<1>;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 1]);
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(17) as *const u32).read_unaligned();
		v38 = 0u32;
		v45 = (((v3 as u64)) as *const u32).read_unaligned();
		v47 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v51 = (((v3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v52 = (v19 != 0);
		if v52 {
			v54 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v58 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v54 >= v58)) {
				return;
			} else {
				v63 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v68 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v63 >= v68)) {
					return;
				} else {
					v72 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v77 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v72 >= v77)) {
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
	'b12: {
		v82 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v52 {
			v87 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v89 = v87.wrapping_mul(v88);
			v93 = v89;
			break 'b12;
		} else {
			v91 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v93 = v91;
			break 'b12;
		}
	}
	v94 = iota(cx.lid0);
	v95 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	if ((v95 >= v45)) {
		return;
	} else {
		v99 = (v95 as u64);
		v100 = v99.wrapping_mul(28u64);
		v101 = v5.wrapping_add(v100);
		v103 = (((v101.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v103 != 0u32)) {
			return;
		} else {
			v108 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v108 == 0u32)) {
				return;
			} else {
				'b22: {
					v112 = v4.wrapping_add(v100);
					v113 = (((v101 as u64)) as *const u32).read_unaligned();
					v115 = (v113.wrapping_sub(1u32) as u16);
					v117 = (((v112.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
					v118 = (v117 as u32);
					v120 = v47.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
					v124 = v6.wrapping_add((((v95.wrapping_mul(v47) as u64)).wrapping_mul(2u64)));
					v128 = v7.wrapping_add((((v95.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
					v130 = v8.wrapping_add(v99.wrapping_mul(4u64));
					v134 = v9.wrapping_add((((v95.wrapping_mul(v120) as u64)).wrapping_mul(16u64)));
					v136 = (v95.wrapping_mul(v49) as u64);
					v137 = v10.wrapping_add(v136);
					v139 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v142 = v11.wrapping_add((((v139 as u64)).wrapping_mul(40u64)));
					v144 = v13.wrapping_add(v136.wrapping_mul(8u64));
					v149 = v18.wrapping_add((((v118.wrapping_mul(v47).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
					v151 = { let mut _a = [0u32; 8]; vst1q_u32(_a.as_mut_ptr(), R([{ let r = 0usize; vshlq_u32(v82.0[r], vdupq_n_s32(-3)) }]).0[0]); splat(_a[0]) };
					v152 = v93.checked_div(8u32).unwrap_or(0);
					v154 = v47.wrapping_add(31u32).wrapping_shr(5u32 as u32);
					v155 = (words1(v151)[first(&v2) & 7] as u32);
					if ((v155 < v154)) {
						(v158, v159) = (v155, 0u32);
						'l21: loop {
							'b31: {
								'b29: {
									v160 = (v115 as u32);
									v161 = (v160 != 0u32);
									if v161 {
										v176 = (((v128.wrapping_add((((v158.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((((v176.wrapping_shr(((v158 & 31u32)) as u32) & 1u32)) == 0u32)) {
											v168 = v159;
											break 'b31;
										} else {
											(v185, v186, v187) = (0u32, 0u32, v159);
											break 'b29;
										}
									} else {
										(v185, v186, v187) = (0u32, 0u32, v159);
										break 'b29;
									}
								}
								'l29: loop {
									'b38: {
										v189 = v158.wrapping_mul(32u32).wrapping_add(v185);
										v190 = add_r(splat(v189 as u32), v94);
										v191 = clt_r(v190, splat(v47 as u32));
										v192 = v191;
										v193 = bic_r(v2, v192);
										v196 = add64(splat64(v124 as u64), mul64(cat_w(v190, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
										v197 = ld_i16(base_on(&v192, 0u64.wrapping_add((v124 as u64))), ix_on(v192, v190), 2);
										v200 = and_r(bsl_r(v193, splat(0u32 as u32), v197), splat(0xffff));
										if v161 {
											v202 = v200;
											v206 = v202;
											break 'b38;
										} else {
											'b44: {
												v204 = any(&v192);
												if v204 {
													v217 = mul_r(splat(2u32 as u32), v190);
													v221 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v217.0[r], v192.0[r]) }]);
													v222 = v221;
													v223 = and_r(v222, splat((2147483647i64 as i32) as u32));
													v224 = add_r(v217, splat(1u32 as u32));
													v228 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v224.0[r], v192.0[r]) }]);
													v229 = v228;
													v233 = bsl_r(v192, ceq_r(orr_r(v223, and_r(v229, splat((2147483647i64 as i32) as u32))), splat((0i64 as i32) as u32)), v191);
													v236 = v233;
													break 'b44;
												} else {
													v236 = v191;
													break 'b44;
												}
											}
											v237 = v236;
											v238 = bic_r(v2, v237);
											v241 = bsl_r(v238, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
											v206 = v241;
											break 'b38;
										}
									}
									'b49: {
										v207 = and_r(v206, splat(0xffff));
										v208 = v207;
										v209 = ((-1i64 as i32) as u16);
										v210 = (v209 as i32);
										v212 = and_r(v191, cne_r(v208, splat(v210 as u32)));
										v213 = v212;
										v214 = bits(&v213) as u32;
										if ((v214 != 0u32)) {
											'b50: {
												v246 = ((((v214 & 0u32.wrapping_sub(v214))).wrapping_sub(1u32)).count_ones() as u32);
												v247 = (v160 == 0u32);
												if v247 {
													v270 = splat(0u32 as u32);
													break 'b50;
												} else {
													v263 = (v246 as u16);
													v264 = v207;
													v266 = { let v = words1(v264); let l = words1(splat(((v263 as u32)) as u32)); let b = bits(&v2); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) };
													v268 = v266;
													v270 = v268;
													break 'b50;
												}
											}
											'b56: {
												if v247 {
													v280 = v247;
													break 'b56;
												} else {
													v276 = and_r(v212, cne_r(v207, v270));
													v277 = bits(&v276) as u32;
													v278 = (v277 == 0u32);
													v280 = v278;
													break 'b56;
												}
											}
											if v280 {
												'b73: {
													v282 = (words1(v270)[first(&v2) & 7] as u32);
													v283 = (v282 as u64);
													v285 = v144.wrapping_add(v283.wrapping_mul(8u64));
													v286 = (((v285 as u64)) as *const i32).read_unaligned();
													v288 = (((v285.wrapping_add(4u64) as u64)) as *const i32).read_unaligned();
													if ((v286 == (-1i64 as i32))) {
														break 'b73;
													} else {
														if ((v288 == (-1i64 as i32))) {
															break 'b73;
														} else {
															'b88: {
																v300 = v142.wrapping_add(v283.wrapping_mul(40u64));
																v302 = (((v300.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																v303 = (v302 & 65535u32);
																v304 = v302.wrapping_shr(16u32 as u32);
																v306 = ((v303 as u64)).wrapping_mul(4u64);
																v308 = (((v17.wrapping_add(v306) as u64)) as *const u32).read_unaligned();
																v310 = (((v15.wrapping_add(v306) as u64)) as *const u32).read_unaligned();
																v313 = v14.wrapping_add((((v310 as u64)).wrapping_mul(4u64)));
																v315 = (((v16.wrapping_add(v306) as u64)) as *const u32).read_unaligned();
																v317 = 1u32.wrapping_shl(v315 as u32).wrapping_sub(1u32);
																v318 = (v308 == 2u32);
																if v318 {
																	v321 = (((v300.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v325 = v12.wrapping_add((((v321.wrapping_mul(16u32) as u64)).wrapping_mul(4u64)));
																	v328 = v325;
																	break 'b88;
																} else {
																	v328 = v12;
																	break 'b88;
																}
															}
															v329 = any(&v213);
															if v329 {
																'b101: {
																	v331 = mul_r(splat(v315 as u32), v190);
																	v332 = R([{ let r = 0usize; vshlq_u32(v331.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
																	v333 = and_r(v331, splat(31u32 as u32));
																	v337 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v313 as u64))) as *const u32, v332.0[r], v213.0[r]) }]);
																	v338 = R([{ let r = 0usize; vshlq_u32(v337.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v333.0[r], vdupq_n_u32(31))))) }]);
																	v341 = cgt_r(add_r(v333, splat(v315 as u32)), splat(32u32 as u32));
																	v342 = and_r(v213, v341);
																	v343 = add_r(v332, splat(1u32 as u32));
																	v347 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v313 as u64))) as *const u32, v343.0[r], v342.0[r]) }]);
																	v352 = and_r(bsl_r(v342, orr_r(v338, R([{ let r = 0usize; vshlq_u32(v347.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v333).0[r], vdupq_n_u32(31)))) }])), v338), splat(v317 as u32));
																	if ((v308 == 1u32)) {
																		v357 = and_r(cge_r(v352, splat(v304 as u32)), splat(1));
																		v360 = v357;
																		break 'b101;
																	} else {
																		if v318 {
																			v369 = and_r(v352, splat(0xffff));
																			v370 = clt_r(v369, splat(512u32 as u32));
																			v371 = v370;
																			v372 = and_r(v213, v371);
																			v373 = R([{ let r = 0usize; vshlq_u32(v369.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
																			v377 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v328 as u64))) as *const u32, v373.0[r], v372.0[r]) }]);
																			v384 = and_r(ceq_r(and_r(v370, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v377.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v369, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
																			v360 = v384;
																			break 'b101;
																		} else {
																			v387 = and_r(cne_r(v352, splat(v304 as u32)), splat(1));
																			v360 = v387;
																			break 'b101;
																		}
																	}
																}
																v362 = cne_r(v360, R([vdupq_n_u32(0); 1]));
																v363 = bic_r(v213, v362);
																v366 = bsl_r(v213, and_r(bsl_r(v363, splat(v286 as u32), splat(v288 as u32)), splat(0xffff)), v207);
																v250 = v366;
																break 'b49;
															} else {
																v250 = v207;
																break 'b49;
															}
														}
													}
												}
												v293 = bsl_r(v213, splat(v209 as u32), v207);
												v250 = v293;
												break 'b49;
											} else {
												v291 = any(&v213);
												if v291 {
													v391 = add64(splat64(v144 as u64), mul64(cat_w(v207, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
													v392 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v213, v207), 8);
													v394 = ld_u32((0u64.wrapping_add((v144 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v213, v207), 8);
													v395 = ceq_r(v392, splat((-1i64 as i32) as u32));
													v398 = orr_r(v395, ceq_r(v394, splat((-1i64 as i32) as u32)));
													v399 = and_r(v213, v398);
													v400 = bic_r(v213, v398);
													v401 = bsl_r(v399, splat(v209 as u32), v207);
													v402 = any(&v400);
													if v402 {
														'b91: {
															v407 = add64(splat64(v142 as u64), mul64(cat_w(v401, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
															v409 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v400, v401), 40);
															v410 = and_r(v409, splat(65535u32 as u32));
															v411 = R([{ let r = 0usize; vshlq_u32(v409.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]);
															v413 = mul64(cat_w(v410, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
															v415 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v410.0[r], v400.0[r]) }]);
															v417 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v15 as u64))) as *const u32, v410.0[r], v400.0[r]) }]);
															v420 = add64(splat64(v14 as u64), mul64(cat_w(v417, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v422 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v16 as u64))) as *const u32, v410.0[r], v400.0[r]) }]);
															v423 = mul_r(v422, v190);
															v424 = R([{ let r = 0usize; vshlq_u32(v423.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
															v425 = and_r(v423, splat(31u32 as u32));
															v429 = lda_u32(add64(v420, mul64(cat_w(v424, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v400);
															v430 = R([{ let r = 0usize; vshlq_u32(v429.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v425.0[r], vdupq_n_u32(31))))) }]);
															v433 = cgt_r(add_r(v425, v422), splat(32u32 as u32));
															v434 = and_r(v400, v433);
															v439 = lda_u32(add64(v420, mul64(cat_w(add_r(v424, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v434);
															v443 = bsl_r(v434, orr_r(v430, R([{ let r = 0usize; vshlq_u32(v439.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v425).0[r], vdupq_n_u32(31)))) }])), v430);
															v446 = and_r(v443, sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v422.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32)));
															v448 = ceq_r(v415, splat(1u32 as u32));
															v449 = bic_r(v400, v448);
															v451 = and_r(cge_r(v446, v411), splat(1));
															v452 = any(&v449);
															if v452 {
																'b96: {
																	v456 = ceq_r(v415, splat(2u32 as u32));
																	v457 = and_r(v449, v456);
																	v458 = bic_r(v449, v456);
																	v459 = any(&v457);
																	if v459 {
																		v471 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v457, v401), 40);
																		v475 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v471, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v477 = and_r(v446, splat(0xffff));
																		v478 = clt_r(v477, splat(512u32 as u32));
																		v479 = v478;
																		v480 = and_r(v457, v479);
																		v485 = lda_u32(add64(v475, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v477.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v480);
																		v492 = and_r(ceq_r(and_r(v478, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v485.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v477, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
																		v495 = v492;
																		break 'b96;
																	} else {
																		v495 = splat(v38 as u32);
																		break 'b96;
																	}
																}
																v499 = bsl_r(v449, bsl_r(v458, and_r(cne_r(v446, v411), splat(1)), v495), v451);
																v462 = v499;
																break 'b91;
															} else {
																v462 = v451;
																break 'b91;
															}
														}
														v464 = cne_r(v462, R([vdupq_n_u32(0); 1]));
														v465 = bic_r(v400, v464);
														v468 = bsl_r(v400, and_r(bsl_r(v465, v392, v394), splat(0xffff)), v401);
														v250 = v468;
														break 'b49;
													} else {
														v250 = v401;
														break 'b49;
													}
												} else {
													v250 = v207;
													break 'b49;
												}
											}
										} else {
											v250 = v207;
											break 'b49;
										}
									}
									'b55: {
										v251 = v250;
										v253 = and_r(v191, cne_r(v251, v208));
										v254 = cne_r(v251, splat(v210 as u32));
										v255 = and_r(v253, v254);
										v259 = and_r(v191, cne_r(v251, v200));
										v260 = any(&v259);
										if v260 {
											stj_u16(v259, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v250.0[r])))) }]), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(((((v189 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
											break 'b55;
										} else {
											break 'b55;
										}
									}
									'b63: {
										v506 = and_r(v191, v254);
										v507 = bits(&v506) as u32;
										v508 = (v186 | v507);
										v509 = v255;
										v510 = bits(&v509) as u32;
										v511 = (v510.count_ones() as u32);
										v513 = (((v511 as u16)) as u32);
										if ((v513 != 0u32)) {
											'b68: {
												if ((v152 == 1u32)) {
													v523 = (v187 as i32);
													v524 = v187.wrapping_add(v513);
													(v530, v531) = (splat(v523 as u32), v524);
													break 'b68;
												} else {
													'b80: {
														v527 = ceq_r(v94, splat(0u32 as u32));
														v528 = any(&v527);
														if v528 {
															v541 = { let b = bits(&v527); let x = (v513 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v130 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
															v542 = (words1(v541)[first(&v527) & 7] as u32);
															v544 = bsl_r(v527, splat(((v542 as i32)) as u32), splat((0i64 as i32) as u32));
															v547 = v544;
															break 'b80;
														} else {
															v547 = splat((0i64 as i32) as u32);
															break 'b80;
														}
													}
													v549 = { let mut _a = [0u32; 8]; vst1q_u32(_a.as_mut_ptr(), v547.0[0]); splat(_a[0]) };
													v550 = v549;
													(v530, v531) = (v550, v187);
													break 'b68;
												}
											}
											v537 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v510 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v94, splat(0xffff)).0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
											v538 = v537;
											v539 = any(&v509);
											if v539 {
												v554 = ld_u8((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v509, v250), 1);
												v555 = v554;
												v556 = v530;
												v558 = add_r(v556, v538);
												v561 = add64(splat64(v134 as u64), mul64(cat_w(v558, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
												{ let i = words1(v558); stj_u32(v509, v190, |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												{ let i = words1(v558); stj_u16(v509, v250, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												{ let i = words1(v558); stj_u16(v509, v555, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v567 = add64(v561, splat64(8u64 as u64));
												v568 = add64(v567, splat64(0u64 as u64));
												v569 = mul_r(splat(2u32 as u32), v190);
												v573 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v569.0[r], v509.0[r]) }]);
												{ let i = words1(v558); stj_u32(v509, v573, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v575 = add64(v567, splat64(4u64 as u64));
												v576 = add_r(v569, splat(1u32 as u32));
												v580 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v576.0[r], v509.0[r]) }]);
												{ let i = words1(v558); stj_u32(v509, v580, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v519 = v531;
												break 'b63;
											} else {
												v519 = v531;
												break 'b63;
											}
										} else {
											v519 = v187;
											break 'b63;
										}
									}
									v520 = v185.wrapping_add(8u32);
									if ((v520 < 32u32)) {
										(v185, v186, v187) = (v520, v508, v519);
										continue 'l29;
									} else {
										'b87: {
											v585 = (v508 == 0u32);
											if v585 {
												v587 = ceq_r(v94, splat(0u32 as u32));
												v590 = v587;
												break 'b87;
											} else {
												v590 = splat(if v585 { u32::MAX } else { 0 });
												break 'b87;
											}
										}
										v591 = v590;
										v592 = any(&v591);
										if v592 {
											if ((v152 == 1u32)) {
												v600 = v128.wrapping_add((((v158.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
												v603 = (!1u32.wrapping_shl(((v158 & 31u32)) as u32));
												v604 = (((v600 as u64)) as *const u32).read_unaligned();
												(((v600 as u64)) as *mut u32).write_unaligned(((v604 & v603)));
												v168 = v519;
												break 'b31;
											} else {
												v611 = v128.wrapping_add((((v158.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
												{ let b = bits(&v591); let xs = words1(splat(((!1u32.wrapping_shl(((v158 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r & x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v611 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
												v168 = v519;
												break 'b31;
											}
										} else {
											v168 = v519;
											break 'b31;
										}
									}
								}
							}
							v169 = v158.wrapping_add(v152);
							if ((v169 < v154)) {
								(v158, v159) = (v169, v168);
								continue 'l21;
							} else {
								v163 = v168;
								break 'b22;
							}
						}
					} else {
						v163 = 0u32;
						break 'b22;
					}
				}
				'b30: {
					v164 = (v152 == 1u32);
					if v164 {
						v619 = (v163 != 0u32);
						v622 = v619;
						break 'b30;
					} else {
						v622 = v164;
						break 'b30;
					}
				}
				'b41: {
					if v622 {
						v624 = ceq_r(v94, splat(0u32 as u32));
						v627 = v624;
						break 'b41;
					} else {
						v627 = splat(if v622 { u32::MAX } else { 0 });
						break 'b41;
					}
				}
				v628 = v627;
				v629 = any(&v628);
				if v629 {
					{ let b = bits(&v628); if b != 0 { let x = (v163 as u32); let _ = AtomicU32::from_ptr((v130 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
					return;
				} else {
					return;
				}
			}
		}
	}
}

/// `markCodesKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie47a5ad68da817f2(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v10: u32;
	let mut v12: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v33: u32;
	let mut v38: u32;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v10 = (((v2 as u64)) as *const u32).read_unaligned();
		v12 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v15 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v19 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v15 >= v19)) {
				return;
			} else {
				v24 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v29 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v24 >= v29)) {
					return;
				} else {
					v33 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v38 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v33 >= v38)) {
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
	v43 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v45 = cge_r(v43, splat(v10 as u32));
	v46 = bic_r(v1, v45);
	v47 = any(&v46);
	if v47 {
		v52 = R([{ let r = 0usize; load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(8 * r), v46.0[r]) }]);
		v54 = clt_r(v52, splat(v12 as u32));
		v55 = bic_r(v46, v54);
		v56 = bsl_r(v55, splat(v12 as u32), v52);
		{ let i = words1(v56); stj_u32(v46, splat(1u32 as u32), |j| ((0u64.wrapping_add((v4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

/// `clearBucketsBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7f30319d9a42e42(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v91: u32;
	let mut v98: bool;
	let mut v100: bool;
	let mut v103: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v353: u64;
	let mut v357: u32;
	let mut v241: u32;
	let mut v242: u64;
	let mut v246: u64;
	let mut v248: u64;
	let mut v250: u32;
	let mut v254: u64;
	let mut v255: u64;
	let mut v257: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v121: u32;
	let mut v266: u32;
	let mut v127: u32;
	let mut v128: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v270: u16;
	let mut v271: u32;
	let mut v272: bool;
	let mut v152: u32;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v156: u16;
	let mut v157: u32;
	let mut v158: bool;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v288: u64;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v295: u64;
	let mut v298: u64;
	let mut v299: u32;
	let mut v174: u64;
	let mut v306: u64;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v276: u32;
	let mut v309: u32;
	let mut v192: u64;
	let mut v312: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v318: u32;
	let mut v326: u32;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v162: u32;
	let mut v195: u32;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v198: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v212: u32;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v339: u32;
	let mut v225: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 1]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v1 as u64)) as *const u32).read_unaligned();
		v28 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v10 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
	'b12: {
		v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v64 = iota(cx.lid0);
		v65 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v71 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v72 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v73 = v71.wrapping_mul(v72);
			v77 = v73;
			break 'b12;
		} else {
			v75 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v77 = v75;
			break 'b12;
		}
	}
	v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v78 >= v26)) {
		return;
	} else {
		v82 = (v78 as u64);
		v83 = v82.wrapping_mul(28u64);
		v84 = v3.wrapping_add(v83);
		v86 = (((v84.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v86 != 0u32)) {
			return;
		} else {
			v91 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v91 == 0u32)) {
				return;
			} else {
				if ((v63 >= v32)) {
					return;
				} else {
					'b23: {
						v98 = (v65 == 0u32);
						if v98 {
							v100 = (v63 == 0u32);
							v103 = v100;
							break 'b23;
						} else {
							v103 = v98;
							break 'b23;
						}
					}
					'b26: {
						if v103 {
							v105 = ceq_r(v64, splat(0u32 as u32));
							v108 = v105;
							break 'b26;
						} else {
							v108 = splat(if v103 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					v109 = v108;
					v110 = any(&v109);
					v111 = bic_r(v0, v109);
					v112 = any(&v111);
					if v112 {
						'b33: {
							if v110 {
								(((v9.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v121 = (((v5.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							return;
						} else {
							v127 = (((v2.wrapping_add(v83).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v128 = (fp as u64).wrapping_add(13312);
							core::ptr::write_bytes((v128 as u64) as *mut u8, 0, 12);
							core::ptr::write_bytes((v128 as u64) as *mut u8, 0, 8);
							(((v128 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v132 = (fp as u64).wrapping_add(13316);
							(((v132 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v134 = (fp as u64).wrapping_add(13320);
							(((v134 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v136 = v78.wrapping_mul(v30);
							v140 = v6.wrapping_add((((v136.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
							v141 = (v136 as u64);
							v143 = v7.wrapping_add(v141.wrapping_mul(12u64));
							v147 = v8.wrapping_add((((v136.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
							v149 = v4.wrapping_add(v141.wrapping_mul(2u64));
							if ((v65 < v121)) {
								v152 = v65;
								'l43: loop {
									'b49: {
										v156 = (((v149.wrapping_add((((v152 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
										v157 = (v156 as u32);
										v158 = (v63 == 0u32);
										if v158 {
											v165 = ceq_r(v64, splat(0u32 as u32));
											v168 = v165;
											break 'b49;
										} else {
											v168 = splat(if v158 { u32::MAX } else { 0 });
											break 'b49;
										}
									}
									'b55: {
										v169 = v168;
										v170 = any(&v169);
										if v170 {
											v174 = v143.wrapping_add((((v156 as u64)).wrapping_mul(12u64)));
											core::ptr::copy((v128 as u64) as *const u8, (v174 as u64) as *mut u8, 12);
											break 'b55;
										} else {
											break 'b55;
										}
									}
									'b65: {
										v181 = v147.wrapping_add((((v157.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
										v184 = v181.wrapping_add((((v63 as u64)).wrapping_mul(4u64)));
										v185 = (((v184 as u64)) as *const u32).read_unaligned();
										if ((v185 == 0u32)) {
											break 'b65;
										} else {
											'b74: {
												v192 = v140.wrapping_add((((v157.wrapping_mul(v127) as u64)).wrapping_mul(12u64)));
												if ((v185 != 0u32)) {
													v195 = v185;
													'l73: loop {
														v198 = (((v195 & 0u32.wrapping_sub(v195))).leading_zeros() as u32);
														v199 = 31u32.wrapping_sub(v198);
														v201 = (v195 & v195.wrapping_sub(1u32));
														v204 = v63.wrapping_mul(32u32).wrapping_add(v199).wrapping_mul(32u32);
														v212 = 0u32;
														'l77: loop {
															'b85: {
																v214 = add_r(splat(v204.wrapping_add(v212) as u32), v64);
																v216 = clt_r(v214, splat(v127 as u32));
																v217 = any(&v216);
																if v217 {
																	cpy(at(0u64.wrapping_add((v192 as u64)), v214, 12), [(v128 as u64); 8], &v216, 12);
																	break 'b85;
																} else {
																	break 'b85;
																}
															}
															v225 = v212.wrapping_add(8u32);
															if ((v225 < 32u32)) {
																v212 = v225;
																continue 'l77;
															} else {
																if ((v201 != 0u32)) {
																	v195 = v201;
																	continue 'l73;
																} else {
																	break 'b74;
																}
															}
														}
													}
												} else {
													break 'b74;
												}
											}
											v207 = ceq_r(v64, splat(0u32 as u32));
											v208 = any(&v207);
											if v208 {
												(((v184 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b65;
											} else {
												break 'b65;
											}
										}
									}
									v162 = v152.wrapping_add(v77);
									if ((v162 < v121)) {
										v152 = v162;
										continue 'l43;
									} else {
										return;
									}
								}
							} else {
								return;
							}
						}
					} else {
						v353 = v82.wrapping_mul(4u64);
						(((v9.wrapping_add(v353) as u64)) as *mut u32).write_unaligned(0u32);
						v357 = (((v5.wrapping_add(v353) as u64)) as *const u32).read_unaligned();
						if ((v357 == 0u32)) {
							return;
						} else {
							v241 = (((v2.wrapping_add(v83).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v242 = (fp as u64).wrapping_add(13312);
							core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 12);
							core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 8);
							(((v242 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v246 = (fp as u64).wrapping_add(13316);
							(((v246 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v248 = (fp as u64).wrapping_add(13320);
							(((v248 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v250 = v78.wrapping_mul(v30);
							v254 = v6.wrapping_add((((v250.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
							v255 = (v250 as u64);
							v257 = v7.wrapping_add(v255.wrapping_mul(12u64));
							v261 = v8.wrapping_add((((v250.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
							v263 = v4.wrapping_add(v255.wrapping_mul(2u64));
							if ((v65 < v357)) {
								v266 = v65;
								'l38: loop {
									'b44: {
										v270 = (((v263.wrapping_add((((v266 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
										v271 = (v270 as u32);
										v272 = (v63 == 0u32);
										if v272 {
											v279 = ceq_r(v64, splat(0u32 as u32));
											v282 = v279;
											break 'b44;
										} else {
											v282 = splat(if v272 { u32::MAX } else { 0 });
											break 'b44;
										}
									}
									'b50: {
										v283 = v282;
										v284 = any(&v283);
										if v284 {
											v288 = v257.wrapping_add((((v270 as u64)).wrapping_mul(12u64)));
											core::ptr::copy((v242 as u64) as *const u8, (v288 as u64) as *mut u8, 12);
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b56: {
										v295 = v261.wrapping_add((((v271.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
										v298 = v295.wrapping_add((((v63 as u64)).wrapping_mul(4u64)));
										v299 = (((v298 as u64)) as *const u32).read_unaligned();
										if ((v299 == 0u32)) {
											break 'b56;
										} else {
											'b64: {
												v306 = v254.wrapping_add((((v271.wrapping_mul(v241) as u64)).wrapping_mul(12u64)));
												if ((v299 != 0u32)) {
													v309 = v299;
													'l63: loop {
														v312 = (((v309 & 0u32.wrapping_sub(v309))).leading_zeros() as u32);
														v313 = 31u32.wrapping_sub(v312);
														v315 = (v309 & v309.wrapping_sub(1u32));
														v318 = v63.wrapping_mul(32u32).wrapping_add(v313).wrapping_mul(32u32);
														v326 = 0u32;
														'l68: loop {
															'b80: {
																v328 = add_r(splat(v318.wrapping_add(v326) as u32), v64);
																v330 = clt_r(v328, splat(v241 as u32));
																v331 = any(&v330);
																if v331 {
																	cpy(at(0u64.wrapping_add((v306 as u64)), v328, 12), [(v242 as u64); 8], &v330, 12);
																	break 'b80;
																} else {
																	break 'b80;
																}
															}
															v339 = v326.wrapping_add(8u32);
															if ((v339 < 32u32)) {
																v326 = v339;
																continue 'l68;
															} else {
																if ((v315 != 0u32)) {
																	v309 = v315;
																	continue 'l63;
																} else {
																	break 'b64;
																}
															}
														}
													}
												} else {
													break 'b64;
												}
											}
											v321 = ceq_r(v64, splat(0u32 as u32));
											v322 = any(&v321);
											if v322 {
												(((v298 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b56;
											} else {
												break 'b56;
											}
										}
									}
									v276 = v266.wrapping_add(v77);
									if ((v276 < v357)) {
										v266 = v276;
										continue 'l38;
									} else {
										return;
									}
								}
							} else {
								return;
							}
						}
					}
				}
			}
		}
	}
}

/// `rowBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie857f62f348b4b68(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v5: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v123: u32;
	'b5: {
		v5 = R([vdupq_n_u32(u32::MAX); 1]);
		v6 = (*cx.argv.add(0) as u64);
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v19 = R([vdupq_n_u32(0); 1]);
		v21 = (((v6 as u64)) as *const u32).read_unaligned();
		v23 = (((v6.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v6.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v13 != 0)) {
			v28 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v32 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v28 >= v32)) {
				return;
			} else {
				v37 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v42 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v37 >= v42)) {
					return;
				} else {
					v46 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v51 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v46 >= v51)) {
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
	v56 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = cge_r(v56, splat(v23.wrapping_mul(v25) as u32));
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b16: {
			v63 = { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v60); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
			v65 = mul_r(({ let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v60); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }), splat(8u32 as u32));
			v68 = add64(splat64(v7 as u64), mul64(cat_w(v65, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v70 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u32, v65.0[r], v60.0[r]) }]);
			v72 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u32, v65.0[r], v60.0[r]) }]);
			v74 = clt_r(v63, v72);
			v75 = and_r(v60, v74);
			v76 = any(&v75);
			if v76 {
				v79 = mul_r(splat(32u32 as u32), v63);
				v80 = { let w0 = words1(v79); let w1 = words1(v70); let mut _o = [0u32; 8]; let mut _m = bits(&v75); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
				if v76 {
					(v85, v86, v87, v88) = (v75, 0u32, v19, splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v89 = add_r(v80, splat(v86 as u32));
							v90 = cge_r(v89, splat(v21 as u32));
							v91 = mul_r(v89, v70);
							v95 = orr_r(v90, cge_r(v91, add_r(v79, splat(32u32 as u32))));
							v96 = and_r(v85, v95);
							v97 = orr_r(v87, v96);
							v98 = bic_r(v85, v97);
							v99 = bic_r(v98, v59);
							v100 = any(&v99);
							if v100 {
								v104 = v91;
								v106 = sub_r(v104, v79);
								v107 = ib4b4c57b6a3de5f8(cx, fp.wrapping_add(11264), v99, v68, v89);
								v109 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v106.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
								v110 = bic_r(v99, v109);
								v112 = R([{ let r = 0usize; vshlq_u32(v107.0[r], vreinterpretq_s32_u32(vandq_u32(v106.0[r], vdupq_n_u32(31)))) }]);
								v118 = bsl_r(v99, orr_r(v88, bsl_r(v110, R([{ let r = 0usize; vshlq_u32(v107.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v106).0[r], vdupq_n_u32(31))))) }]), v112)), v88);
								v121 = v118;
								break 'b22;
							} else {
								v121 = v88;
								break 'b22;
							}
						}
						if v100 {
							v123 = v86.wrapping_add(1u32);
							if v100 {
								if ((v123 < 34u32)) {
									(v85, v86, v87, v88) = (v99, v123, v97, v121);
									continue 'l17;
								} else {
									v83 = v121;
									break 'b16;
								}
							} else {
								v83 = v121;
								break 'b16;
							}
						} else {
							v83 = v121;
							break 'b16;
						}
					}
				} else {
					v83 = splat(0u32 as u32);
					break 'b16;
				}
			} else {
				v83 = splat(0u32 as u32);
				break 'b16;
			}
		}
		if v61 {
			{ let v: R<1> = v83; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v12 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v60.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

