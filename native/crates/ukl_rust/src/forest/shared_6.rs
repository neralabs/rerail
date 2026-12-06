//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `bestSplitAndAssignBatchKernel`'s chunk of every lane.
pub(super) unsafe fn ic9bec79e930a364b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v10: R<2>;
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
	let mut v40: R<2>;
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
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v97: u32;
	let mut v102: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u32;
	let mut v123: u32;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: bool;
	let mut v146: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v147: u16;
	let mut v148: u32;
	let mut v153: R<2>;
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
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v192: u32;
	let mut v195: u64;
	let mut v196: i32;
	let mut v197: bool;
	let mut v204: R<2>;
	let mut v207: R<4>;
	let mut v210: R<4>;
	let mut v217: u64;
	let mut v220: u16;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: u32;
	let mut v235: u32;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v226: i32;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v570: u32;
	let mut v259: R<2>;
	let mut v257: R<2>;
	let mut v576: u32;
	let mut v260: f32;
	let mut v261: i16;
	let mut v262: R<4>;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v270: R<4>;
	let mut v274: R<4>;
	let mut v276: R<4>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v531: R<2>;
	let mut v532: u32;
	let mut v533: u32;
	let mut v534: u32;
	let mut v538: R<2>;
	let mut v525: u32;
	let mut v578: u32;
	let mut v581: u32;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v527: u16;
	let mut v588: u32;
	let mut v586: u32;
	let mut v582: u32;
	let mut v319: u32;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v549: R<4>;
	let mut v552: u32;
	let mut v553: R<2>;
	let mut v546: u32;
	let mut v589: u32;
	let mut v591: bool;
	let mut v290: u32;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v360: bool;
	let mut v560: bool;
	let mut v599: bool;
	let mut v594: u32;
	let mut v596: u32;
	let mut v597: bool;
	let mut v297: R<4>;
	let mut v300: R<4>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v364: R<2>;
	let mut v367: R<2>;
	let mut v600: bool;
	let mut v325: u32;
	let mut v343: R<4>;
	let mut v347: R<4>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v382: R<2>;
	let mut v612: u64;
	let mut v403: R<2>;
	let mut v384: R<2>;
	let mut v385: u32;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v455: R<4>;
	let mut v469: R<4>;
	let mut v472: R<4>;
	let mut v475: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v623: u32;
	let mut v393: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v425: R<2>;
	let mut v428: R<4>;
	let mut v429: R<2>;
	let mut v432: R<4>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v626: i16;
	let mut v627: u32;
	let mut v628: u32;
	let mut v644: u32;
	let mut v645: u32;
	let mut v410: u32;
	let mut v435: u32;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v630: i32;
	let mut v635: R<2>;
	let mut v636: R<4>;
	let mut v638: R<4>;
	let mut v639: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v646: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v923: u64;
	let mut v437: u64;
	let mut v438: R<4>;
	let mut v440: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v869: bool;
	let mut v929: u32;
	let mut v927: u32;
	let mut v445: u32;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: bool;
	let mut v676: R<4>;
	let mut v678: R<2>;
	let mut v679: R<4>;
	let mut v682: R<4>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<4>;
	let mut v694: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<4>;
	let mut v704: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: bool;
	let mut v657: u32;
	let mut v659: R<2>;
	let mut v660: u32;
	let mut v661: u32;
	let mut v662: u32;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v749: u32;
	let mut v750: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v756: R<4>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v762: R<2>;
	let mut v763: R<4>;
	let mut v764: R<2>;
	let mut v768: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: bool;
	let mut v883: R<2>;
	let mut v884: R<4>;
	let mut v872: u32;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v940: R<2>;
	let mut v942: R<2>;
	let mut v944: R<2>;
	let mut v946: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v730: bool;
	let mut v786: R<4>;
	let mut v776: u32;
	let mut v777: u32;
	let mut v780: i16;
	let mut v892: R<2>;
	let mut v897: bool;
	let mut v733: R<2>;
	let mut v735: R<2>;
	let mut v736: R<4>;
	let mut v737: R<2>;
	let mut v738: R<4>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v746: R<2>;
	let mut v795: bool;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: bool;
	let mut v798: R<4>;
	let mut v905: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: bool;
	let mut v912: R<2>;
	let mut v810: R<4>;
	let mut v815: bool;
	let mut v823: R<2>;
	let mut v826: R<4>;
	let mut v827: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: u32;
	let mut v832: R<2>;
	let mut v835: R<2>;
	let mut v840: R<4>;
	let mut v841: R<2>;
	let mut v844: R<4>;
	let mut v849: R<4>;
	let mut v851: R<2>;
	let mut v854: R<4>;
	let mut v855: R<2>;
	let mut v859: R<2>;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v40 = R([vdupq_n_u32(0); 2]);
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
					v204 = { let b = bits(&v180); let x = (v148 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					(((v41.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words2(v204)[last(&v180)] as u32));
					v207 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v180, 8);
					{ let i = words2(iota(0)); stj_u32(v180, v204, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v210 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words2(iota(0)); stj_u32(v180, splat(v148 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
							v232 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v230.0[r]), vreinterpretq_s32_u32(splat(v196 as u32).0[r]))));
							v233 = any(&v232);
							if v233 {
								'b45: {
									if v133 {
										v259 = splat(1u32 as u32);
										break 'b45;
									} else {
										v257 = ld_u32((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v232, v229), 4);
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
									{ let i = words2(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v266 = fla((fp as u64).wrapping_add(31236), 12);
									{ let i = words2(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31236)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v268 = fla((fp as u64).wrapping_add(31240), 12);
									{ let i = words2(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31240)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v270 = fla((fp as u64).wrapping_add(31744), 12);
									zrob((fp as u64).wrapping_add(31744), &v232, 12);
									zro(at((fp as u64).wrapping_add(31744), iota(0), 12), &v232, 8);
									{ let i = words2(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31744)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v274 = fla((fp as u64).wrapping_add(31748), 12);
									{ let i = words2(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31748)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v276 = fla((fp as u64).wrapping_add(31752), 12);
									{ let i = words2(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31752)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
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
														v305 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v302.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v306 = and_r(v280, v305);
														v307 = bic_r(v280, v306);
														v308 = lda_u32(v300, v307);
														v310 = ({ let w0 = words2(v308); let w1 = words2(v291); regs2(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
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
											v334 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v316.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v335 = and_r(v280, v334);
											v336 = any(&v335);
											if v336 {
												v343 = add64(splat64(v164 as u64), mul64(sx64(mul_r(v230, splat(((v157 as i32)) as u32))), splat64(32u64 as u64)));
												v347 = add64(v343, mul64(cat_w(v316, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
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
											v364 = bsl_r(v232, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v285.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v360 { u32::MAX } else { 0 }));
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
												v419 = { let b = bits(&v377); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v420 = bsl_r(v377, v419, splat(4294967295u32 as u32));
												v425 = mul_r(add_r(mul_r(add_r(splat(v160 as u32), v229), splat(v70 as u32)), v403), splat(16u32 as u32));
												v428 = add64(splat64(v17 as u64), mul64(cat_w(v425, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v429 = mul_r(v420, splat(16u32 as u32));
												v432 = add64(splat64(v20 as u64), mul64(cat_w(v429, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												if v378 {
													v435 = 0u32;
													'l132: loop {
														v437 = ((v435 as u64)).wrapping_mul(4u64);
														v438 = add64(v432, splat64(v437 as u64));
														v440 = ld_u32((0u64.wrapping_add((v17 as u64)).wrapping_add((v437 as u64))) as *const u8, ix_on(v377, v425), 4);
														{ let i = words2(v429); stj_u32(v377, v440, |j| ((0u64.wrapping_add((v20 as u64)).wrapping_add((v437 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
										v455 = add64(splat64(v195 as u64), mul64(cat_w(v229, R([vdupq_n_u32(0); 2])), splat64(40u64 as u64)));
										{ let i = words2(v229); stj_u32(v232, v287, |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words2(v229); stj_u16(v232, v286, |j| ((0u64.wrapping_add((v195 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words2(v229); stj_u16(v232, v288, |j| ((0u64.wrapping_add((v195 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										cpy(at(0u64.wrapping_add((v195 as u64)).wrapping_add(8u64), v229, 40), at((fp as u64).wrapping_add(31232), iota(0), 12), &v232, 12);
										cpy(at(0u64.wrapping_add((v195 as u64)).wrapping_add(20u64), v229, 40), at((fp as u64).wrapping_add(31744), iota(0), 12), &v232, 12);
										{ let i = words2(v229); stj_u32(v232, v259, |j| ((0u64.wrapping_add((v195 as u64)).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words2(v229); stj_u32(v232, v382, |j| ((0u64.wrapping_add((v195 as u64)).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										v469 = fla((fp as u64).wrapping_add(34048), 4);
										zrob((fp as u64).wrapping_add(34048), &v232, 4);
										{ let i = words2(iota(0)); stj_u16(v232, splat(v261 as i32 as u32), |j| (((fp as u64).wrapping_add(34048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v472 = fla((fp as u64).wrapping_add(34050), 4);
										{ let i = words2(iota(0)); stj_u16(v232, splat(v261 as i32 as u32), |j| (((fp as u64).wrapping_add(34050)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
											v509 = ceq_r(v502, R([vdupq_n_u32(0); 2]));
											v510 = and_r(v232, v509);
											v511 = any(&v510);
											if v511 {
												v514 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v515 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v516 = { let w0 = words2(v514); let w1 = words2(v515); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v518 = bsl_r(v510, v516, v223);
												v519 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v520 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v522 = bsl_r(v510, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v519.0[r]), vreinterpretq_s32_u32(v520.0[r])))), v224);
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
									v538 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v534 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v178.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
									if v233 {
										'b73: {
											v541 = and_r(v232, v531);
											v542 = bic_r(v232, v531);
											v543 = any(&v541);
											if v543 {
												v549 = add64(splat64(v170 as u64), cat_w(v229, R([vdupq_n_u32(0); 2])));
												{ let i = words2(v229); stj_u8(v541, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v552 = v225.wrapping_add(0u32);
												v553 = add_r(splat(v552 as u32), v538);
												{ let i = words2(v553); stj_u16(v541, v229, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v560 = any(&v542);
										if v560 {
											{ let i = words2(v229); stj_u8(v542, splat(0u8 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v635 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v630 as u32), v109), splat(0xffff)).0[r])))))), splat(0xffff));
											v636 = cat_w(v635, R([vdupq_n_u32(0); 2]));
											v638 = add64(splat64(v169 as u64), mul64(v636, splat64(8u64 as u64)));
											v639 = v635;
											v641 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v639.0[r]), vreinterpretq_s32_u32(splat(v196 as u32).0[r]))));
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
															{ let i = words2(v635); stj_u32(v671, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words2(v635); stj_u32(v671, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
															{ let i = words2(v635); stj_u32(v711, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words2(v635); stj_u32(v711, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
														v740 = { let w0 = words2(v737); let w1 = words2(v739); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v742 = bsl_r(v712, v740, splat(0u32 as u32));
														v743 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v744 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v746 = bsl_r(v712, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v743.0[r]), vreinterpretq_s32_u32(v744.0[r])))), splat(if false { u32::MAX } else { 0 }));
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
											v657 = { let mut _a = v653.0[0]; for _r in 1..2 { _a = vaddq_u32(_a, v653.0[_r]); } vaddvq_u32(_a) };
											v659 = ceq_r(v654, R([vdupq_n_u32(0); 2]));
											v660 = bits(&v659) as u32;
											v661 = (v660.count_ones() as u32);
											v662 = bits(&v659) as u32;
											v666 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v662 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v178.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v667 = any(&v659);
											if v667 {
												'b173: {
													v749 = v627.wrapping_add(0u32);
													v750 = add_r(splat(v749 as u32), v666);
													v752 = clt_r(v750, splat(v235 as u32));
													v753 = and_r(v659, v752);
													v754 = bic_r(v659, v752);
													v756 = mul64(cat_w(v750, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64));
													v758 = ld_u16(base_on(&v753, 0u64.wrapping_add((v31 as u64))), ix_on(v753, v750), 2);
													v759 = v758;
													v762 = bsl_r(v754, add_r(splat(v148 as u32), sub_r(v750, splat(v235 as u32))), v759);
													v763 = add64(splat64(v176 as u64), v756);
													v764 = and_r(v762, splat(0xffff));
													{ let i = words2(v750); stj_u16(v659, v764, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words2(v750); stj_u16(v659, v635, |j| ((0u64.wrapping_add((v177 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v768 = add_r(splat(1u32 as u32), v750);
													v770 = clt_r(v768, splat(255u32 as u32));
													v771 = and_r(v659, v770);
													v772 = bic_r(v659, v770);
													v773 = any(&v771);
													if v773 {
														v786 = add64(splat64(v170 as u64), cat_w(v762, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v762); stj_u8(v771, and_r(v768, splat(0xff)), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words2(v768); stj_u16(v771, v764, |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b173;
													} else {
														break 'b173;
													}
												}
												'b182: {
													v795 = any(&v772);
													if v795 {
														v798 = add64(splat64(v170 as u64), cat_w(v762, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v762); stj_u8(v772, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b182;
													} else {
														break 'b182;
													}
												}
												'b187: {
													v804 = ceq_r(v655, R([vdupq_n_u32(0); 2]));
													v805 = and_r(v659, v804);
													v806 = bic_r(v659, v804);
													v807 = any(&v805);
													if v807 {
														{ let i = words2(v635); stj_u32(v805, v639, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v810 = add64(v638, splat64(4u64 as u64));
														{ let i = words2(v635); stj_u32(v805, v762, |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b187;
													} else {
														break 'b187;
													}
												}
												'b190: {
													v815 = any(&v806);
													if v815 {
														{ let i = words2(v635); stj_u32(v806, v762, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words2(v635); stj_u32(v806, v639, |j| ((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
												v832 = R(core::array::from_fn::<_, 2, _>(|r| vclzq_u32(v827.0[r])));
												v835 = bsl_r(v830, sub_r(splat(31u32 as u32), v832), splat(v831 as u32));
												sta_u32(v826, v659, add_r(v827, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v835.0[r], vdupq_n_u32(31))))))));
												v840 = add64(v638, splat64(4u64 as u64));
												v841 = ld_u32((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v659, v635), 8);
												v844 = add64(splat64(v167 as u64), mul64(sx64(v841), splat64(4u64 as u64)));
												sta_u32(v844, v659, add_r(v827, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v835.0[r], vdupq_n_u32(31))))))));
												v849 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v659, 4);
												v851 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v659, v635), 8);
												{ let i = words2(iota(0)); stj_u16(v659, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v851.0[r])))))), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v854 = fla((fp as u64).wrapping_add(35586), 4);
												v855 = ld_u32((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v659, v635), 8);
												{ let i = words2(iota(0)); stj_u16(v659, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v855.0[r])))))), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
											v884 = cat_w(v883, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v883); stj_u8(v876, splat(0u8 as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words2(v883); stj_u32(v876, splat(0u32 as u32), |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
											{ let i = words2(v905); stj_u16(v901, splat(0u16 as u32), |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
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
							{ let b = bits(&v180); let xs = words2(splat(1u32 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r | x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v180); let xs = words2(splat(v576 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v180); let xs = words2(splat(v148 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v180); let xs = words2(splat(v570 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `predictValuesForestKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn icd8bfc969580ab2a(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i207607bf6dcf9732(cx, st),
		1 => i9741b3fd49ad17a5(cx, st),
		_ => 4294967295,
	}
}

/// `emitFlatTreesBatchKernel`'s chunk of every lane.
pub(super) unsafe fn id67d98006b44db28(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<2>;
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
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v55: u32;
	let mut v60: u32;
	let mut v65: u32;
	let mut v79: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: i32;
	let mut v122: f32;
	let mut v123: u64;
	let mut v124: i32;
	let mut v126: f32;
	let mut v127: f32;
	let mut v128: u32;
	let mut v132: u64;
	let mut v135: u32;
	let mut v140: u64;
	let mut v143: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: i32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v180: u8;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u8;
	let mut v184: u32;
	let mut v187: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v193: i16;
	let mut v197: u32;
	let mut v199: u16;
	let mut v202: u8;
	let mut v205: u8;
	let mut v206: u64;
	let mut v207: i16;
	let mut v208: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: u32;
	let mut v227: u32;
	let mut v259: u32;
	let mut v230: u32;
	let mut v231: u32;
	let mut v427: u64;
	let mut v428: u64;
	let mut v430: u64;
	let mut v433: u32;
	let mut v435: u64;
	let mut v437: u64;
	let mut v439: u32;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: u32;
	let mut v217: i32;
	let mut v218: u32;
	let mut v263: u64;
	let mut v268: u32;
	let mut v270: u32;
	let mut v232: u32;
	let mut v233: u32;
	let mut v234: u32;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u64;
	let mut v243: u64;
	let mut v245: u64;
	let mut v247: u64;
	let mut v249: u64;
	let mut v253: u64;
	let mut v443: u64;
	let mut v444: i16;
	let mut v461: bool;
	let mut v462: u32;
	let mut v274: u32;
	let mut v276: i32;
	let mut v288: i32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v284: u8;
	let mut v449: u64;
	let mut v452: u64;
	let mut v454: i16;
	let mut v455: u32;
	let mut v456: u64;
	let mut v457: u32;
	let mut v290: u64;
	let mut v292: u64;
	let mut v294: u32;
	let mut v300: u64;
	let mut v307: u64;
	let mut v464: u32;
	let mut v465: i16;
	let mut v467: u32;
	let mut v470: u64;
	let mut v471: u64;
	let mut v473: u64;
	let mut v474: u32;
	let mut v516: u64;
	let mut v517: u64;
	let mut v522: u64;
	let mut v527: u32;
	let mut v529: u32;
	let mut v530: u32;
	let mut v531: u32;
	let mut v532: u64;
	let mut v533: i32;
	let mut v535: f32;
	let mut v536: u64;
	let mut v537: i32;
	let mut v539: f32;
	let mut v540: f32;
	let mut v541: u32;
	let mut v544: u64;
	let mut v550: u64;
	let mut v556: u64;
	let mut v311: i16;
	let mut v328: bool;
	let mut v329: u32;
	let mut v479: u64;
	let mut v480: i16;
	let mut v316: u64;
	let mut v319: u64;
	let mut v321: i16;
	let mut v322: u32;
	let mut v323: u64;
	let mut v324: u32;
	let mut v485: u64;
	let mut v486: i16;
	let mut v331: u32;
	let mut v332: i16;
	let mut v334: u32;
	let mut v337: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v341: u32;
	let mut v383: u64;
	let mut v384: u64;
	let mut v389: u64;
	let mut v394: u32;
	let mut v396: u32;
	let mut v397: u32;
	let mut v398: u32;
	let mut v399: u64;
	let mut v400: i32;
	let mut v402: f32;
	let mut v403: u64;
	let mut v404: i32;
	let mut v406: f32;
	let mut v407: f32;
	let mut v408: u32;
	let mut v411: u64;
	let mut v417: u64;
	let mut v420: u64;
	let mut v491: u64;
	let mut v492: i32;
	let mut v493: u64;
	let mut v494: i32;
	let mut v346: u64;
	let mut v347: i16;
	let mut v499: u64;
	let mut v500: i32;
	let mut v501: u64;
	let mut v502: i32;
	let mut v352: u64;
	let mut v353: i16;
	let mut v507: u64;
	let mut v508: i32;
	let mut v509: u64;
	let mut v510: i32;
	let mut v358: u64;
	let mut v359: i32;
	let mut v360: u64;
	let mut v361: i32;
	let mut v366: u64;
	let mut v367: i32;
	let mut v368: u64;
	let mut v369: i32;
	let mut v374: u64;
	let mut v375: i32;
	let mut v376: u64;
	let mut v377: i32;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 2]);
		v7 = (*cx.argv.add(0) as u64);
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v26 = (cx.tg as u64).wrapping_add(0);
		v27 = (cx.tg as u64).wrapping_add(128);
		v28 = (cx.tg as u64).wrapping_add(256);
		v29 = (cx.tg as u64).wrapping_add(288);
		v44 = (((v7 as u64)) as *const u32).read_unaligned();
		v46 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
			v51 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v55 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v51 >= v55)) {
				return;
			} else {
				v60 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v65 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v60 >= v65)) {
					return;
				} else {
					v69 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v74 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v69 >= v74)) {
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
	v79 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v79 >= v44)) {
		return;
	} else {
		v83 = (fp as u64).wrapping_add(14080);
		v84 = (v79 as u64);
		v86 = v15.wrapping_add(v84.wrapping_mul(32u64));
		core::ptr::copy((v86 as u64) as *const u8, (v83 as u64) as *mut u8, 32);
		v88 = (fp as u64).wrapping_add(14108);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		if ((((v89 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v98 = v15.wrapping_add((((v79.checked_div(v46).unwrap_or(0).wrapping_mul(v46) as u64)).wrapping_mul(32u64)));
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v101 = (((v98.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v103 = (((v98.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v83 as u64)) as *const u32).read_unaligned();
			v105 = v104.wrapping_sub(v99);
			v106 = (fp as u64).wrapping_add(14088);
			v107 = (((v106 as u64)) as *const u32).read_unaligned();
			v108 = v107.wrapping_sub(v101);
			v109 = (fp as u64).wrapping_add(14096);
			v110 = (((v109 as u64)) as *const u32).read_unaligned();
			v111 = v110.wrapping_sub(v103);
			v112 = (fp as u64).wrapping_add(14084);
			v113 = (((v112 as u64)) as *const u32).read_unaligned();
			if ((v113 == 0u32)) {
				v116 = (fp as u64).wrapping_add(17152);
				v118 = v10.wrapping_add(v84.wrapping_mul(12u64));
				core::ptr::copy((v118 as u64) as *const u8, (v116 as u64) as *mut u8, 12);
				v120 = (((v116 as u64)) as *const i32).read_unaligned();
				v122 = (((v120 as f32)) * f32::from_bits(813694976u32));
				v123 = (fp as u64).wrapping_add(17156);
				v124 = (((v123 as u64)) as *const i32).read_unaligned();
				v126 = (((v124 as f32)) * f32::from_bits(813694976u32));
				v127 = (v122 + v126);
				v128 = (((v106 as u64)) as *const u32).read_unaligned();
				v132 = v17.wrapping_add((((v128.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v132 as u64)) as *mut f32).write_unaligned(((v122 / v127)));
				v135 = (((v106 as u64)) as *const u32).read_unaligned();
				v140 = v17.wrapping_add((((v135.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v140 as u64)) as *mut f32).write_unaligned(((v126 / v127)));
				v143 = v86.wrapping_add(24u64);
				(((v143 as u64)) as *mut i32).write_unaligned(((((v108 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v149 = (fp as u64).wrapping_add(17152);
				v151 = v9.wrapping_add(v84.wrapping_mul(28u64));
				core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 28);
				v156 = v11.wrapping_add((((v79.wrapping_mul(v48) as u64)).wrapping_mul(8u64)));
				v157 = (((v149 as u64)) as *const u32).read_unaligned();
				v158 = v26.wrapping_add(0u64);
				v160 = (((v156.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v158 as u64)) as *mut u32).write_unaligned(v160);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v169, v170, v171, v172, v173) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b27: {
						v174 = v169.wrapping_sub(1u32);
						v175 = (v174 as u64);
						v176 = v175.wrapping_mul(4u64);
						v178 = (((v26.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
						v180 = (((v28.wrapping_add(v175) as u64)) as *const u8).read_unaligned();
						v181 = (v180 as u32);
						v182 = v29.wrapping_add(v175);
						v183 = (((v182 as u64)) as *const u8).read_unaligned();
						v184 = (v183 as u32);
						if ((v184 == 0u32)) {
							'b24: {
								v187 = (fp as u64).wrapping_add(21248);
								v188 = (v178 as u64);
								v190 = v12.wrapping_add(v188.wrapping_mul(40u64));
								core::ptr::copy((v190 as u64) as *const u8, (v187 as u64) as *mut u8, 40);
								v192 = (fp as u64).wrapping_add(21252);
								v193 = (((v192 as u64)) as *const i16).read_unaligned();
								v197 = (((v8.wrapping_add((((v193 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v199 = (((v197 & 65535u32)) as u16);
								v202 = (((v197.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v205 = (((v197.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v206 = (fp as u64).wrapping_add(21254);
								v207 = (((v206 as u64)) as *const i16).read_unaligned();
								v208 = (v207 as u32);
								if ((((v205 as u32)) == 2u32)) {
									v221 = v111.wrapping_add(v170);
									v222 = (((v109 as u64)) as *const u32).read_unaligned();
									v224 = v222.wrapping_add(v170).wrapping_mul(16u32);
									v225 = (fp as u64).wrapping_add(21284);
									v226 = (((v225 as u64)) as *const u32).read_unaligned();
									v227 = v226.wrapping_mul(16u32);
									v259 = 0u32;
									'l23: loop {
										v263 = v18.wrapping_add((((v224.wrapping_add(v259) as u64)).wrapping_mul(4u64)));
										v268 = (((v13.wrapping_add((((v227.wrapping_add(v259) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										(((v263 as u64)) as *mut u32).write_unaligned(v268);
										v270 = v259.wrapping_add(1u32);
										if ((v270 < 16u32)) {
											v259 = v270;
											continue 'l23;
										} else {
											v274 = v170.wrapping_add(1u32);
											(v230, v231) = (v221, v274);
											break 'b24;
										}
									}
								} else {
									(v230, v231) = (v208, v170);
									break 'b24;
								}
							}
							'b37: {
								v232 = v171.wrapping_add(1u32);
								v233 = (((v83 as u64)) as *const u32).read_unaligned();
								v234 = v233.wrapping_add(v171);
								v237 = (((v105.wrapping_add(v171) as i32)) as u32);
								v238 = (fp as u64).wrapping_add(24576);
								core::ptr::write_bytes((v238 as u64) as *mut u8, 0, 16);
								(((v238 as u64)) as *mut u16).write_unaligned(v199);
								v241 = (fp as u64).wrapping_add(24578);
								(((v241 as u64)) as *mut u8).write_unaligned(v202);
								v243 = (fp as u64).wrapping_add(24579);
								(((v243 as u64)) as *mut u8).write_unaligned(v205);
								v245 = (fp as u64).wrapping_add(24580);
								(((v245 as u64)) as *mut u32).write_unaligned(v230);
								v247 = (fp as u64).wrapping_add(24584);
								(((v247 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v249 = (fp as u64).wrapping_add(24588);
								(((v249 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v253 = v16.wrapping_add((((v234 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v238 as u64) as *const u8, (v253 as u64) as *mut u8, 16);
								(((v27.wrapping_add(v176) as u64)) as *mut u32).write_unaligned(v234);
								if ((v169 == 1u32)) {
									v276 = (v237 as i32);
									v288 = v276;
									break 'b37;
								} else {
									v279 = (v174.wrapping_sub(1u32) as u64);
									v282 = (((v27.wrapping_add(v279.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									v284 = (((v29.wrapping_add(v279) as u64)) as *const u8).read_unaligned();
									if ((((v284 as u32)) == 1u32)) {
										v300 = v16.wrapping_add((((v282 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										(((v300 as u64)) as *mut i32).write_unaligned(((v237 as i32)));
										v288 = v172;
										break 'b37;
									} else {
										v307 = v16.wrapping_add((((v282 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										(((v307 as u64)) as *mut i32).write_unaligned(((v237 as i32)));
										v288 = v172;
										break 'b37;
									}
								}
							}
							'b50: {
								(((v182 as u64)) as *mut u8).write_unaligned(1u8);
								v290 = (fp as u64).wrapping_add(25344);
								v292 = v14.wrapping_add(v188.wrapping_mul(4u64));
								core::ptr::copy((v292 as u64) as *const u8, (v290 as u64) as *mut u8, 4);
								v294 = v181.wrapping_add(1u32);
								if ((v294 < v157)) {
									v311 = (((v290 as u64)) as *const i16).read_unaligned();
									if ((((v311 as i32)) >= (0i64 as i32))) {
										v316 = (fp as u64).wrapping_add(26112);
										v319 = v156.wrapping_add((((v294 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v319 as u64) as *const u8, (v316 as u64) as *mut u8, 8);
										v321 = (((v290 as u64)) as *const i16).read_unaligned();
										v322 = (v321 as u32);
										v323 = (fp as u64).wrapping_add(26116);
										v324 = (((v323 as u64)) as *const u32).read_unaligned();
										if ((v322 < v324)) {
											v331 = (((v316 as u64)) as *const u32).read_unaligned();
											v332 = (((v290 as u64)) as *const i16).read_unaligned();
											v334 = v331.wrapping_add(((v332 as u32)));
											v337 = v12.wrapping_add((((v334 as u64)).wrapping_mul(40u64)));
											v338 = (fp as u64).wrapping_add(28160);
											core::ptr::copy((v337 as u64) as *const u8, (v338 as u64) as *mut u8, 40);
											v340 = (fp as u64).wrapping_add(28192);
											v341 = (((v340 as u64)) as *const u32).read_unaligned();
											if ((v341 == 0u32)) {
												(v328, v329) = (false, v334);
												break 'b50;
											} else {
												v346 = (fp as u64).wrapping_add(28164);
												v347 = (((v346 as u64)) as *const i16).read_unaligned();
												if ((((v347 as i32)) < (0i64 as i32))) {
													(v328, v329) = (false, v334);
													break 'b50;
												} else {
													v352 = (fp as u64).wrapping_add(28166);
													v353 = (((v352 as u64)) as *const i16).read_unaligned();
													if ((((v353 as i32)) < (0i64 as i32))) {
														(v328, v329) = (false, v334);
														break 'b50;
													} else {
														v358 = (fp as u64).wrapping_add(28176);
														v359 = (((v358 as u64)) as *const i32).read_unaligned();
														v360 = (fp as u64).wrapping_add(28188);
														v361 = (((v360 as u64)) as *const i32).read_unaligned();
														if ((v359.wrapping_add(v361) == (0i64 as i32))) {
															(v328, v329) = (false, v334);
															break 'b50;
														} else {
															v366 = (fp as u64).wrapping_add(28168);
															v367 = (((v366 as u64)) as *const i32).read_unaligned();
															v368 = (fp as u64).wrapping_add(28180);
															v369 = (((v368 as u64)) as *const i32).read_unaligned();
															if ((v367.wrapping_add(v369) == (0i64 as i32))) {
																(v328, v329) = (false, v334);
																break 'b50;
															} else {
																v374 = (fp as u64).wrapping_add(28172);
																v375 = (((v374 as u64)) as *const i32).read_unaligned();
																v376 = (fp as u64).wrapping_add(28184);
																v377 = (((v376 as u64)) as *const i32).read_unaligned();
																if ((v375.wrapping_add(v377) == (0i64 as i32))) {
																	(v328, v329) = (false, v334);
																	break 'b50;
																} else {
																	(v328, v329) = (true, v334);
																	break 'b50;
																}
															}
														}
													}
												}
											}
										} else {
											(v328, v329) = (false, 0u32);
											break 'b50;
										}
									} else {
										(v328, v329) = (false, 0u32);
										break 'b50;
									}
								} else {
									(v328, v329) = (false, 0u32);
									break 'b50;
								}
							}
							if v328 {
								v383 = (v169 as u64);
								v384 = v383.wrapping_mul(4u64);
								(((v26.wrapping_add(v384) as u64)) as *mut u32).write_unaligned(v329);
								(((v27.wrapping_add(v384) as u64)) as *mut u32).write_unaligned(0u32);
								v389 = v28.wrapping_add(v383);
								(((v389 as u64)) as *mut u8).write_unaligned(((v294 as u8)));
								(((v29.wrapping_add(v383) as u64)) as *mut u8).write_unaligned(0u8);
								v394 = v169.wrapping_add(1u32);
								(v214, v215, v216, v217, v218) = (v394, v231, v232, v288, v173);
								break 'b27;
							} else {
								v396 = v173.wrapping_add(1u32);
								v397 = (((v106 as u64)) as *const u32).read_unaligned();
								v398 = v397.wrapping_add(v173);
								v399 = (fp as u64).wrapping_add(21256);
								v400 = (((v399 as u64)) as *const i32).read_unaligned();
								v402 = (((v400 as f32)) * f32::from_bits(813694976u32));
								v403 = (fp as u64).wrapping_add(21260);
								v404 = (((v403 as u64)) as *const i32).read_unaligned();
								v406 = (((v404 as f32)) * f32::from_bits(813694976u32));
								v407 = (v402 + v406);
								v408 = v398.wrapping_mul(2u32);
								v411 = v17.wrapping_add((((v408 as u64)).wrapping_mul(4u64)));
								(((v411 as u64)) as *mut f32).write_unaligned(((v402 / v407)));
								v417 = v17.wrapping_add((((v408.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v417 as u64)) as *mut f32).write_unaligned(((v406 / v407)));
								v420 = v253.wrapping_add(8u64);
								(((v420 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v214, v215, v216, v217, v218) = (v169, v231, v232, v288, v396);
								break 'b27;
							}
						} else {
							if ((v184 == 1u32)) {
								'b34: {
									v427 = (fp as u64).wrapping_add(21248);
									v428 = (v178 as u64);
									v430 = v12.wrapping_add(v428.wrapping_mul(40u64));
									core::ptr::copy((v430 as u64) as *const u8, (v427 as u64) as *mut u8, 40);
									v433 = (((v27.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
									(((v182 as u64)) as *mut u8).write_unaligned(2u8);
									v435 = (fp as u64).wrapping_add(24576);
									v437 = v14.wrapping_add(v428.wrapping_mul(4u64));
									core::ptr::copy((v437 as u64) as *const u8, (v435 as u64) as *mut u8, 4);
									v439 = v181.wrapping_add(1u32);
									if ((v439 < v157)) {
										v443 = (fp as u64).wrapping_add(24578);
										v444 = (((v443 as u64)) as *const i16).read_unaligned();
										if ((((v444 as i32)) >= (0i64 as i32))) {
											v449 = (fp as u64).wrapping_add(25344);
											v452 = v156.wrapping_add((((v439 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v452 as u64) as *const u8, (v449 as u64) as *mut u8, 8);
											v454 = (((v443 as u64)) as *const i16).read_unaligned();
											v455 = (v454 as u32);
											v456 = (fp as u64).wrapping_add(25348);
											v457 = (((v456 as u64)) as *const u32).read_unaligned();
											if ((v455 < v457)) {
												v464 = (((v449 as u64)) as *const u32).read_unaligned();
												v465 = (((v443 as u64)) as *const i16).read_unaligned();
												v467 = v464.wrapping_add(((v465 as u32)));
												v470 = v12.wrapping_add((((v467 as u64)).wrapping_mul(40u64)));
												v471 = (fp as u64).wrapping_add(28160);
												core::ptr::copy((v470 as u64) as *const u8, (v471 as u64) as *mut u8, 40);
												v473 = (fp as u64).wrapping_add(28192);
												v474 = (((v473 as u64)) as *const u32).read_unaligned();
												if ((v474 == 0u32)) {
													(v461, v462) = (false, v467);
													break 'b34;
												} else {
													v479 = (fp as u64).wrapping_add(28164);
													v480 = (((v479 as u64)) as *const i16).read_unaligned();
													if ((((v480 as i32)) < (0i64 as i32))) {
														(v461, v462) = (false, v467);
														break 'b34;
													} else {
														v485 = (fp as u64).wrapping_add(28166);
														v486 = (((v485 as u64)) as *const i16).read_unaligned();
														if ((((v486 as i32)) < (0i64 as i32))) {
															(v461, v462) = (false, v467);
															break 'b34;
														} else {
															v491 = (fp as u64).wrapping_add(28176);
															v492 = (((v491 as u64)) as *const i32).read_unaligned();
															v493 = (fp as u64).wrapping_add(28188);
															v494 = (((v493 as u64)) as *const i32).read_unaligned();
															if ((v492.wrapping_add(v494) == (0i64 as i32))) {
																(v461, v462) = (false, v467);
																break 'b34;
															} else {
																v499 = (fp as u64).wrapping_add(28168);
																v500 = (((v499 as u64)) as *const i32).read_unaligned();
																v501 = (fp as u64).wrapping_add(28180);
																v502 = (((v501 as u64)) as *const i32).read_unaligned();
																if ((v500.wrapping_add(v502) == (0i64 as i32))) {
																	(v461, v462) = (false, v467);
																	break 'b34;
																} else {
																	v507 = (fp as u64).wrapping_add(28172);
																	v508 = (((v507 as u64)) as *const i32).read_unaligned();
																	v509 = (fp as u64).wrapping_add(28184);
																	v510 = (((v509 as u64)) as *const i32).read_unaligned();
																	if ((v508.wrapping_add(v510) == (0i64 as i32))) {
																		(v461, v462) = (false, v467);
																		break 'b34;
																	} else {
																		(v461, v462) = (true, v467);
																		break 'b34;
																	}
																}
															}
														}
													}
												}
											} else {
												(v461, v462) = (false, 0u32);
												break 'b34;
											}
										} else {
											(v461, v462) = (false, 0u32);
											break 'b34;
										}
									} else {
										(v461, v462) = (false, 0u32);
										break 'b34;
									}
								}
								if v461 {
									v516 = (v169 as u64);
									v517 = v516.wrapping_mul(4u64);
									(((v26.wrapping_add(v517) as u64)) as *mut u32).write_unaligned(v462);
									(((v27.wrapping_add(v517) as u64)) as *mut u32).write_unaligned(0u32);
									v522 = v28.wrapping_add(v516);
									(((v522 as u64)) as *mut u8).write_unaligned(((v439 as u8)));
									(((v29.wrapping_add(v516) as u64)) as *mut u8).write_unaligned(0u8);
									v527 = v169.wrapping_add(1u32);
									(v214, v215, v216, v217, v218) = (v527, v170, v171, v172, v173);
									break 'b27;
								} else {
									v529 = v173.wrapping_add(1u32);
									v530 = (((v106 as u64)) as *const u32).read_unaligned();
									v531 = v530.wrapping_add(v173);
									v532 = (fp as u64).wrapping_add(21268);
									v533 = (((v532 as u64)) as *const i32).read_unaligned();
									v535 = (((v533 as f32)) * f32::from_bits(813694976u32));
									v536 = (fp as u64).wrapping_add(21272);
									v537 = (((v536 as u64)) as *const i32).read_unaligned();
									v539 = (((v537 as f32)) * f32::from_bits(813694976u32));
									v540 = (v535 + v539);
									v541 = v531.wrapping_mul(2u32);
									v544 = v17.wrapping_add((((v541 as u64)).wrapping_mul(4u64)));
									(((v544 as u64)) as *mut f32).write_unaligned(((v535 / v540)));
									v550 = v17.wrapping_add((((v541.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v550 as u64)) as *mut f32).write_unaligned(((v539 / v540)));
									v556 = v16.wrapping_add((((v433 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v556 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v214, v215, v216, v217, v218) = (v169, v170, v171, v172, v529);
									break 'b27;
								}
							} else {
								(v214, v215, v216, v217, v218) = (v174, v170, v171, v172, v173);
								break 'b27;
							}
						}
					}
					if ((v214 > 0u32)) {
						(v169, v170, v171, v172, v173) = (v214, v215, v216, v217, v218);
						continue 'l16;
					} else {
						(((v86.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v217);
						return;
					}
				}
			}
		}
	}
}

/// `markCodesKernel`'s chunk of some lanes.
pub(super) unsafe fn idc60c4f01d53157b(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v33: u32;
	let mut v38: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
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
		v53 = ld_u32((0u64.wrapping_add((v3 as u64))) as *const u8, ix_on(v47, v43), 4);
		v55 = clt_r(v53, splat(v12 as u32));
		v56 = bic_r(v47, v55);
		v57 = bsl_r(v56, splat(v12 as u32), v53);
		{ let i = words2(v57); stj_u32(v47, splat(1u32 as u32), |j| ((0u64.wrapping_add((v4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

/// `countFlatTreesBatchKernel`'s chunk of every lane.
pub(super) unsafe fn ideb6488096bbecbf(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v71: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v75: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v103: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: bool;
	let mut v126: u64;
	let mut v138: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v149: bool;
	let mut v153: u64;
	let mut v154: i16;
	let mut v159: u64;
	let mut v160: i16;
	let mut v193: u64;
	let mut v195: u32;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v205: u32;
	let mut v206: u32;
	let mut v165: u64;
	let mut v166: i32;
	let mut v167: u64;
	let mut v168: i32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v213: u8;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u8;
	let mut v217: u32;
	let mut v173: u64;
	let mut v174: i32;
	let mut v175: u64;
	let mut v176: i32;
	let mut v226: u64;
	let mut v230: i16;
	let mut v234: u32;
	let mut v181: u64;
	let mut v182: i32;
	let mut v183: u64;
	let mut v184: i32;
	let mut v220: bool;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v248: u32;
	let mut v352: u64;
	let mut v353: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v244: u32;
	let mut v253: u32;
	let mut v256: u32;
	let mut v357: u64;
	let mut v358: i16;
	let mut v373: bool;
	let mut v374: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v365: u64;
	let mut v366: i16;
	let mut v367: u32;
	let mut v369: u32;
	let mut v263: i16;
	let mut v278: bool;
	let mut v279: u32;
	let mut v376: u32;
	let mut v377: i16;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v428: u64;
	let mut v432: u64;
	let mut v437: u32;
	let mut v439: u32;
	let mut v270: u64;
	let mut v271: i16;
	let mut v272: u32;
	let mut v274: u32;
	let mut v391: u64;
	let mut v392: i16;
	let mut v281: u32;
	let mut v282: i16;
	let mut v284: u32;
	let mut v287: u64;
	let mut v288: u64;
	let mut v290: u64;
	let mut v291: u32;
	let mut v333: u64;
	let mut v337: u64;
	let mut v342: u32;
	let mut v344: u32;
	let mut v397: u64;
	let mut v398: i16;
	let mut v296: u64;
	let mut v297: i16;
	let mut v403: u64;
	let mut v404: i32;
	let mut v405: u64;
	let mut v406: i32;
	let mut v302: u64;
	let mut v303: i16;
	let mut v411: u64;
	let mut v412: i32;
	let mut v413: u64;
	let mut v414: i32;
	let mut v308: u64;
	let mut v309: i32;
	let mut v310: u64;
	let mut v311: i32;
	let mut v419: u64;
	let mut v420: i32;
	let mut v421: u64;
	let mut v422: i32;
	let mut v316: u64;
	let mut v317: i32;
	let mut v318: u64;
	let mut v319: i32;
	let mut v324: u64;
	let mut v325: i32;
	let mut v326: u64;
	let mut v327: i32;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 2]);
		v7 = (*cx.argv.add(0) as u64);
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v20 = (cx.tg as u64).wrapping_add(0);
		v21 = (cx.tg as u64).wrapping_add(128);
		v22 = (cx.tg as u64).wrapping_add(160);
		v36 = (((v7 as u64)) as *const u32).read_unaligned();
		v38 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v14 != 0)) {
			v43 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v47 = (((v14.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v43 >= v47)) {
				return;
			} else {
				v52 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v57 = (((v14.wrapping_add((((v15.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v52 >= v57)) {
					return;
				} else {
					v61 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v66 = (((v14.wrapping_add((((v15.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v61 >= v66)) {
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
	v71 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v71 >= v36)) {
		return;
	} else {
		'b14: {
			v75 = (v71 as u64);
			v77 = v9.wrapping_add(v75.wrapping_mul(28u64));
			v78 = (fp as u64).wrapping_add(10496);
			core::ptr::write_bytes((v78 as u64) as *mut u8, 0, 32);
			(((v78 as u64)) as *mut u32).write_unaligned(0u32);
			v81 = (fp as u64).wrapping_add(10500);
			(((v81 as u64)) as *mut u32).write_unaligned(0u32);
			v83 = (fp as u64).wrapping_add(10504);
			(((v83 as u64)) as *mut u32).write_unaligned(0u32);
			v85 = (fp as u64).wrapping_add(10508);
			(((v85 as u64)) as *mut u32).write_unaligned(0u32);
			v87 = (fp as u64).wrapping_add(10512);
			(((v87 as u64)) as *mut u32).write_unaligned(0u32);
			v89 = (fp as u64).wrapping_add(10516);
			(((v89 as u64)) as *mut u32).write_unaligned(0u32);
			v91 = (fp as u64).wrapping_add(10520);
			(((v91 as u64)) as *mut i32).write_unaligned((0i64 as i32));
			v93 = (fp as u64).wrapping_add(10524);
			(((v93 as u64)) as *mut u32).write_unaligned(0u32);
			v96 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v97 = (v96 != 0u32);
			if v97 {
				v103 = v97;
				break 'b14;
			} else {
				v100 = (((v77 as u64)) as *const u32).read_unaligned();
				v101 = (v100 < v40);
				if v101 {
					v106 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 > 0u32);
					v103 = v107;
					break 'b14;
				} else {
					v103 = v101;
					break 'b14;
				}
			}
		}
		'b19: {
			if v103 {
				v114 = v103;
				break 'b19;
			} else {
				v111 = (((v77 as u64)) as *const u32).read_unaligned();
				v112 = (v111 > 31u32);
				v114 = v112;
				break 'b19;
			}
		}
		'b24: {
			if ((!v114)) {
				'b25: {
					v120 = v10.wrapping_add((((v71.wrapping_mul(v38) as u64)).wrapping_mul(8u64)));
					v121 = (((v77 as u64)) as *const u32).read_unaligned();
					v122 = (v121 > 0u32);
					if v122 {
						v131 = (((v120.wrapping_add(0u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v132 = (v131 > 0u32);
						v135 = v132;
						break 'b25;
					} else {
						v135 = v122;
						break 'b25;
					}
				}
				'b30: {
					if v135 {
						v138 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v141 = v11.wrapping_add((((v138 as u64)).wrapping_mul(40u64)));
						v142 = (fp as u64).wrapping_add(18432);
						core::ptr::copy((v141 as u64) as *const u8, (v142 as u64) as *mut u8, 40);
						v144 = (fp as u64).wrapping_add(18464);
						v145 = (((v144 as u64)) as *const u32).read_unaligned();
						if ((v145 == 0u32)) {
							v149 = false;
							break 'b30;
						} else {
							v153 = (fp as u64).wrapping_add(18436);
							v154 = (((v153 as u64)) as *const i16).read_unaligned();
							if ((((v154 as i32)) < (0i64 as i32))) {
								v149 = false;
								break 'b30;
							} else {
								v159 = (fp as u64).wrapping_add(18438);
								v160 = (((v159 as u64)) as *const i16).read_unaligned();
								if ((((v160 as i32)) < (0i64 as i32))) {
									v149 = false;
									break 'b30;
								} else {
									v165 = (fp as u64).wrapping_add(18448);
									v166 = (((v165 as u64)) as *const i32).read_unaligned();
									v167 = (fp as u64).wrapping_add(18460);
									v168 = (((v167 as u64)) as *const i32).read_unaligned();
									if ((v166.wrapping_add(v168) == (0i64 as i32))) {
										v149 = false;
										break 'b30;
									} else {
										v173 = (fp as u64).wrapping_add(18440);
										v174 = (((v173 as u64)) as *const i32).read_unaligned();
										v175 = (fp as u64).wrapping_add(18452);
										v176 = (((v175 as u64)) as *const i32).read_unaligned();
										if ((v174.wrapping_add(v176) == (0i64 as i32))) {
											v149 = false;
											break 'b30;
										} else {
											v181 = (fp as u64).wrapping_add(18444);
											v182 = (((v181 as u64)) as *const i32).read_unaligned();
											v183 = (fp as u64).wrapping_add(18456);
											v184 = (((v183 as u64)) as *const i32).read_unaligned();
											if ((v182.wrapping_add(v184) == (0i64 as i32))) {
												v149 = false;
												break 'b30;
											} else {
												v149 = true;
												break 'b30;
											}
										}
									}
								}
							}
						}
					} else {
						v149 = v135;
						break 'b30;
					}
				}
				if ((!v149)) {
					(((v85 as u64)) as *mut u32).write_unaligned(1u32);
					(((v93 as u64)) as *mut u32).write_unaligned(2147483648u32);
					break 'b24;
				} else {
					v193 = v20.wrapping_add(0u64);
					v195 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					(((v193 as u64)) as *mut u32).write_unaligned(v195);
					(((v21.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(((v22.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(v202, v203, v204, v205, v206) = (1u32, 0u32, 0u32, 0u32, 0u32);
					'l37: loop {
						'b50: {
							'b55: {
								v207 = v202.wrapping_sub(1u32);
								v208 = (v207 as u64);
								v211 = (((v20.wrapping_add(v208.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
								v213 = (((v21.wrapping_add(v208) as u64)) as *const u8).read_unaligned();
								v214 = (v213 as u32);
								v215 = v22.wrapping_add(v208);
								v216 = (((v215 as u64)) as *const u8).read_unaligned();
								v217 = (v216 as u32);
								if ((v217 == 0u32)) {
									v226 = (v211 as u64);
									v230 = (((v11.wrapping_add(v226.wrapping_mul(40u64)).wrapping_add(4u64) as u64)) as *const i16).read_unaligned();
									v234 = (((v8.wrapping_add((((v230 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v234 & 65535u32)) == 65535u32)) {
										(v220, v221, v222, v223, v224) = (false, v203, v205, v204, v206);
										break 'b50;
									} else {
										'b58: {
											v248 = v203.wrapping_add(1u32);
											if ((((v234.wrapping_shr(24u32 as u32) & 255u32)) == 2u32)) {
												v253 = v204.wrapping_add(1u32);
												v256 = v253;
												break 'b58;
											} else {
												v256 = v204;
												break 'b58;
											}
										}
										'b72: {
											(((v215 as u64)) as *mut u8).write_unaligned(1u8);
											v259 = v12.wrapping_add(v226.wrapping_mul(4u64));
											v260 = v214.wrapping_add(1u32);
											if ((v260 < v121)) {
												v263 = (((v259 as u64)) as *const i16).read_unaligned();
												if ((((v263 as i32)) >= (0i64 as i32))) {
													v270 = v120.wrapping_add((((v260 as u64)).wrapping_mul(8u64)));
													v271 = (((v259 as u64)) as *const i16).read_unaligned();
													v272 = (v271 as u32);
													v274 = (((v270.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v272 < v274)) {
														v281 = (((v270 as u64)) as *const u32).read_unaligned();
														v282 = (((v259 as u64)) as *const i16).read_unaligned();
														v284 = v281.wrapping_add(((v282 as u32)));
														v287 = v11.wrapping_add((((v284 as u64)).wrapping_mul(40u64)));
														v288 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v287 as u64) as *const u8, (v288 as u64) as *mut u8, 40);
														v290 = (fp as u64).wrapping_add(18464);
														v291 = (((v290 as u64)) as *const u32).read_unaligned();
														if ((v291 == 0u32)) {
															(v278, v279) = (false, v284);
															break 'b72;
														} else {
															v296 = (fp as u64).wrapping_add(18436);
															v297 = (((v296 as u64)) as *const i16).read_unaligned();
															if ((((v297 as i32)) < (0i64 as i32))) {
																(v278, v279) = (false, v284);
																break 'b72;
															} else {
																v302 = (fp as u64).wrapping_add(18438);
																v303 = (((v302 as u64)) as *const i16).read_unaligned();
																if ((((v303 as i32)) < (0i64 as i32))) {
																	(v278, v279) = (false, v284);
																	break 'b72;
																} else {
																	v308 = (fp as u64).wrapping_add(18448);
																	v309 = (((v308 as u64)) as *const i32).read_unaligned();
																	v310 = (fp as u64).wrapping_add(18460);
																	v311 = (((v310 as u64)) as *const i32).read_unaligned();
																	if ((v309.wrapping_add(v311) == (0i64 as i32))) {
																		(v278, v279) = (false, v284);
																		break 'b72;
																	} else {
																		v316 = (fp as u64).wrapping_add(18440);
																		v317 = (((v316 as u64)) as *const i32).read_unaligned();
																		v318 = (fp as u64).wrapping_add(18452);
																		v319 = (((v318 as u64)) as *const i32).read_unaligned();
																		if ((v317.wrapping_add(v319) == (0i64 as i32))) {
																			(v278, v279) = (false, v284);
																			break 'b72;
																		} else {
																			v324 = (fp as u64).wrapping_add(18444);
																			v325 = (((v324 as u64)) as *const i32).read_unaligned();
																			v326 = (fp as u64).wrapping_add(18456);
																			v327 = (((v326 as u64)) as *const i32).read_unaligned();
																			if ((v325.wrapping_add(v327) == (0i64 as i32))) {
																				(v278, v279) = (false, v284);
																				break 'b72;
																			} else {
																				(v278, v279) = (true, v284);
																				break 'b72;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v278, v279) = (false, 0u32);
														break 'b72;
													}
												} else {
													(v278, v279) = (false, 0u32);
													break 'b72;
												}
											} else {
												(v278, v279) = (false, 0u32);
												break 'b72;
											}
										}
										if v278 {
											v333 = (v202 as u64);
											(((v20.wrapping_add(v333.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v279);
											v337 = v21.wrapping_add(v333);
											(((v337 as u64)) as *mut u8).write_unaligned(((v260 as u8)));
											(((v22.wrapping_add(v333) as u64)) as *mut u8).write_unaligned(0u8);
											v342 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v342, v248, v256, v205, v206);
											break 'b55;
										} else {
											v344 = v205.wrapping_add(1u32);
											if ((v260 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v260);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v206);
												break 'b55;
											}
										}
									}
								} else {
									if ((v217 == 1u32)) {
										'b61: {
											(((v215 as u64)) as *mut u8).write_unaligned(2u8);
											v352 = v12.wrapping_add((((v211 as u64)).wrapping_mul(4u64)));
											v353 = v214.wrapping_add(1u32);
											if ((v353 < v121)) {
												v357 = v352.wrapping_add(2u64);
												v358 = (((v357 as u64)) as *const i16).read_unaligned();
												if ((((v358 as i32)) >= (0i64 as i32))) {
													v365 = v120.wrapping_add((((v353 as u64)).wrapping_mul(8u64)));
													v366 = (((v357 as u64)) as *const i16).read_unaligned();
													v367 = (v366 as u32);
													v369 = (((v365.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v367 < v369)) {
														v376 = (((v365 as u64)) as *const u32).read_unaligned();
														v377 = (((v357 as u64)) as *const i16).read_unaligned();
														v379 = v376.wrapping_add(((v377 as u32)));
														v382 = v11.wrapping_add((((v379 as u64)).wrapping_mul(40u64)));
														v383 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v382 as u64) as *const u8, (v383 as u64) as *mut u8, 40);
														v385 = (fp as u64).wrapping_add(18464);
														v386 = (((v385 as u64)) as *const u32).read_unaligned();
														if ((v386 == 0u32)) {
															(v373, v374) = (false, v379);
															break 'b61;
														} else {
															v391 = (fp as u64).wrapping_add(18436);
															v392 = (((v391 as u64)) as *const i16).read_unaligned();
															if ((((v392 as i32)) < (0i64 as i32))) {
																(v373, v374) = (false, v379);
																break 'b61;
															} else {
																v397 = (fp as u64).wrapping_add(18438);
																v398 = (((v397 as u64)) as *const i16).read_unaligned();
																if ((((v398 as i32)) < (0i64 as i32))) {
																	(v373, v374) = (false, v379);
																	break 'b61;
																} else {
																	v403 = (fp as u64).wrapping_add(18448);
																	v404 = (((v403 as u64)) as *const i32).read_unaligned();
																	v405 = (fp as u64).wrapping_add(18460);
																	v406 = (((v405 as u64)) as *const i32).read_unaligned();
																	if ((v404.wrapping_add(v406) == (0i64 as i32))) {
																		(v373, v374) = (false, v379);
																		break 'b61;
																	} else {
																		v411 = (fp as u64).wrapping_add(18440);
																		v412 = (((v411 as u64)) as *const i32).read_unaligned();
																		v413 = (fp as u64).wrapping_add(18452);
																		v414 = (((v413 as u64)) as *const i32).read_unaligned();
																		if ((v412.wrapping_add(v414) == (0i64 as i32))) {
																			(v373, v374) = (false, v379);
																			break 'b61;
																		} else {
																			v419 = (fp as u64).wrapping_add(18444);
																			v420 = (((v419 as u64)) as *const i32).read_unaligned();
																			v421 = (fp as u64).wrapping_add(18456);
																			v422 = (((v421 as u64)) as *const i32).read_unaligned();
																			if ((v420.wrapping_add(v422) == (0i64 as i32))) {
																				(v373, v374) = (false, v379);
																				break 'b61;
																			} else {
																				(v373, v374) = (true, v379);
																				break 'b61;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v373, v374) = (false, 0u32);
														break 'b61;
													}
												} else {
													(v373, v374) = (false, 0u32);
													break 'b61;
												}
											} else {
												(v373, v374) = (false, 0u32);
												break 'b61;
											}
										}
										if v373 {
											v428 = (v202 as u64);
											(((v20.wrapping_add(v428.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v374);
											v432 = v21.wrapping_add(v428);
											(((v432 as u64)) as *mut u8).write_unaligned(((v353 as u8)));
											(((v22.wrapping_add(v428) as u64)) as *mut u8).write_unaligned(0u8);
											v437 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v437, v203, v204, v205, v206);
											break 'b55;
										} else {
											v439 = v205.wrapping_add(1u32);
											if ((v353 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v353);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v206);
												break 'b55;
											}
										}
									} else {
										(v240, v241, v242, v243, v244) = (v207, v203, v204, v205, v206);
										break 'b55;
									}
								}
							}
							if ((v240 > 0u32)) {
								(v202, v203, v204, v205, v206) = (v240, v241, v242, v243, v244);
								continue 'l37;
							} else {
								(v220, v221, v222, v223, v224) = (true, v241, v243, v242, v244);
								break 'b50;
							}
						}
						if v220 {
							(((v81 as u64)) as *mut u32).write_unaligned(v221);
							(((v85 as u64)) as *mut u32).write_unaligned(v222);
							(((v89 as u64)) as *mut u32).write_unaligned(v223);
							(((v93 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v224)));
							break 'b24;
						} else {
							break 'b24;
						}
					}
				}
			} else {
				break 'b24;
			}
		}
		v126 = v13.wrapping_add(v75.wrapping_mul(32u64));
		core::ptr::copy((v78 as u64) as *const u8, (v126 as u64) as *mut u8, 32);
		return;
	}
}

/// `scanFlatTreesKernel`'s chunk of every lane.
pub(super) unsafe fn ided249145db94b22(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<2>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v35: u32;
	let mut v40: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v80: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 2]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u32).read_unaligned();
		v14 = (((v1 as u64)) as *const u32).read_unaligned();
		if ((v3 != 0)) {
			v17 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v21 = (((v3.wrapping_add((((v4 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v17 >= v21)) {
				return;
			} else {
				v26 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v31 = (((v3.wrapping_add((((v4.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v26 >= v31)) {
					return;
				} else {
					v35 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v40 = (((v3.wrapping_add((((v4.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 >= v40)) {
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
	v45 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v0, v47);
	v49 = any(&v48);
	if v49 {
		if v49 {
			if ((0u32 < v14)) {
				(v53, v54, v55, v56) = (0u32, 0u32, 0u32, 0u32);
				'l16: loop {
					v59 = v2.wrapping_add((((v53 as u64)).wrapping_mul(32u64)));
					(((v59 as u64)) as *mut u32).write_unaligned(v54);
					(((v59.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v55);
					(((v59.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v56);
					v66 = (((v59.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v67 = v54.wrapping_add(v66);
					v69 = (((v59.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v70 = v55.wrapping_add(v69);
					v72 = (((v59.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v73 = v56.wrapping_add(v72);
					if v49 {
						v80 = v53.wrapping_add(1u32);
						if v49 {
							if ((v80 < v14)) {
								(v53, v54, v55, v56) = (v80, v67, v70, v73);
								continue 'l16;
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				}
			} else {
				return;
			}
		} else {
			return;
		}
	} else {
		return;
	}
}

