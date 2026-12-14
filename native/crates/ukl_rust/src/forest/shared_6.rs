//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `bestSplitAndAssignBatchKernel`'s chunk of every lane.
pub(super) unsafe fn ib5df8c0a0835f059(cx: Cx) {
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
					v204 = { let b = bits(&v180); let x = (v148 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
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
							v232 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v230.0[r]), vreinterpretq_s32_u32(splat(v196 as u32).0[r])); r += 1; } R(_o) });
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
														v305 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v302.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
														v306 = and_r(v280, v305);
														v307 = bic_r(v280, v306);
														v308 = lda_u32(v300, v307);
														v310 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfcmpltq_f32_bits(v308.0[r], v291.0[r]); r += 1; } R(_o) });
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
											v334 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v316.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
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
											v364 = bsl_r(v232, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v285.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v360 { u32::MAX } else { 0 }));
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
												v419 = { let b = bits(&v377); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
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
												v516 = { let (_a, _b) = (v514, v515); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
												v518 = bsl_r(v510, v516, v223);
												v519 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v520 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v522 = bsl_r(v510, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v519.0[r]), vreinterpretq_s32_u32(v520.0[r])); r += 1; } R(_o) }), v224);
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
									v538 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(and_r(splat(v534 as u32), sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v178.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))).0[r]); r += 1; } R(_o) };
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
											v635 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v630 as u32), v109), splat(0xffff)).0[r])))); r += 1; } R(_o) }), splat(0xffff));
											v636 = cat_w(v635, R([vdupq_n_u32(0); 2]));
											v638 = add64(splat64(v169 as u64), mul64(v636, splat64(8u64 as u64)));
											v639 = v635;
											v641 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v639.0[r]), vreinterpretq_s32_u32(splat(v196 as u32).0[r])); r += 1; } R(_o) });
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
														v740 = { let (_a, _b) = (v737, v739); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
														v742 = bsl_r(v712, v740, splat(0u32 as u32));
														v743 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v744 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v746 = bsl_r(v712, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v743.0[r]), vreinterpretq_s32_u32(v744.0[r])); r += 1; } R(_o) }), splat(if false { u32::MAX } else { 0 }));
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
											v666 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(and_r(splat(v662 as u32), sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v178.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))).0[r]); r += 1; } R(_o) };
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
												v832 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vclzq_u32(v827.0[r]); r += 1; } R(_o) };
												v835 = bsl_r(v830, sub_r(splat(31u32 as u32), v832), splat(v831 as u32));
												sta_u32(v826, v659, add_r(v827, (({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v835.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }))));
												v840 = add64(v638, splat64(4u64 as u64));
												v841 = ld_u32((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v659, v635), 8);
												v844 = add64(splat64(v167 as u64), mul64(sx64(v841), splat64(4u64 as u64)));
												sta_u32(v844, v659, add_r(v827, (({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v835.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }))));
												v849 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v659, 4);
												v851 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v659, v635), 8);
												{ let i = words2(iota(0)); stj_u16(v659, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v851.0[r])))); r += 1; } R(_o) }), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v854 = fla((fp as u64).wrapping_add(35586), 4);
												v855 = ld_u32((0u64.wrapping_add((v169 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v659, v635), 8);
												{ let i = words2(iota(0)); stj_u16(v659, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v855.0[r])))); r += 1; } R(_o) }), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
							{ let b = bits(&v180); let xs = words2(splat(1u32 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r | x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v180); let xs = words2(splat(v576 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v180); let xs = words2(splat(v148 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v180); let xs = words2(splat(v570 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

