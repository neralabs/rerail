//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `bestSplitAndAssignBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1056e1b27b4d9d83(cx: Cx) {
	let mut v9: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v106: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v96: u32;
	let mut v101: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v122: u32;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: bool;
	let mut v145: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v146: u16;
	let mut v147: u32;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: u16;
	let mut v158: u16;
	let mut v159: u32;
	let mut v163: u64;
	let mut v164: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v169: u64;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v197: i32;
	let mut v198: bool;
	let mut v205: R<1>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v218: u64;
	let mut v221: u16;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: u32;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v227: i32;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v592: u32;
	let mut v260: R<1>;
	let mut v258: R<1>;
	let mut v598: u32;
	let mut v261: R<2>;
	let mut v262: f32;
	let mut v264: i16;
	let mut v265: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v549: R<1>;
	let mut v550: u32;
	let mut v551: R<2>;
	let mut v552: u32;
	let mut v554: u32;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: u32;
	let mut v543: u32;
	let mut v600: u32;
	let mut v603: u32;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v545: u16;
	let mut v610: u32;
	let mut v608: u32;
	let mut v604: u32;
	let mut v324: u32;
	let mut v322: R<1>;
	let mut v571: R<2>;
	let mut v574: u32;
	let mut v575: R<1>;
	let mut v568: u32;
	let mut v611: u32;
	let mut v613: bool;
	let mut v292: u32;
	let mut v293: R<1>;
	let mut v365: bool;
	let mut v582: bool;
	let mut v621: bool;
	let mut v616: u32;
	let mut v618: u32;
	let mut v619: bool;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v622: bool;
	let mut v330: u32;
	let mut v348: R<2>;
	let mut v352: R<2>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v385: R<2>;
	let mut v389: R<1>;
	let mut v634: u64;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v413: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v473: R<1>;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v493: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v645: u32;
	let mut v394: u32;
	let mut v395: R<1>;
	let mut v396: u32;
	let mut v401: u32;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: u32;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v441: R<1>;
	let mut v444: R<2>;
	let mut v445: R<1>;
	let mut v448: R<2>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v648: u16;
	let mut v649: u32;
	let mut v650: u32;
	let mut v665: u32;
	let mut v666: u32;
	let mut v422: R<1>;
	let mut v451: u32;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v651: i32;
	let mut v656: R<1>;
	let mut v657: R<2>;
	let mut v659: R<2>;
	let mut v660: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v667: R<2>;
	let mut v668: R<1>;
	let mut v892: R<1>;
	let mut v953: u64;
	let mut v427: R<1>;
	let mut v428: u32;
	let mut v453: u64;
	let mut v454: R<2>;
	let mut v456: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v893: bool;
	let mut v959: u32;
	let mut v957: u32;
	let mut v461: u32;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v703: R<2>;
	let mut v705: R<2>;
	let mut v707: R<1>;
	let mut v708: R<2>;
	let mut v711: R<2>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<2>;
	let mut v723: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<2>;
	let mut v733: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: bool;
	let mut v680: u32;
	let mut v681: i32;
	let mut v683: R<1>;
	let mut v684: u32;
	let mut v685: R<2>;
	let mut v686: u32;
	let mut v688: u32;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: u32;
	let mut v695: bool;
	let mut v899: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: bool;
	let mut v776: u32;
	let mut v777: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v783: R<2>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v789: R<1>;
	let mut v790: R<2>;
	let mut v791: R<1>;
	let mut v795: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v906: R<1>;
	let mut v910: R<1>;
	let mut v911: R<2>;
	let mut v896: u32;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v970: R<1>;
	let mut v972: R<1>;
	let mut v974: R<1>;
	let mut v976: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v758: bool;
	let mut v812: R<2>;
	let mut v804: u32;
	let mut v805: u32;
	let mut v807: u16;
	let mut v919: R<1>;
	let mut v926: bool;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<2>;
	let mut v764: R<1>;
	let mut v765: R<2>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v773: R<1>;
	let mut v821: bool;
	let mut v928: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: bool;
	let mut v824: R<2>;
	let mut v935: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: bool;
	let mut v942: R<1>;
	let mut v836: R<2>;
	let mut v841: bool;
	let mut v849: R<1>;
	let mut v852: R<2>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: u32;
	let mut v857: R<1>;
	let mut v860: R<1>;
	let mut v865: R<2>;
	let mut v866: R<1>;
	let mut v869: R<2>;
	let mut v874: R<2>;
	let mut v876: R<1>;
	let mut v879: R<2>;
	let mut v880: R<1>;
	let mut v884: R<1>;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 1]);
		v10 = (*cx.argv.add(0) as u64);
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u32).read_unaligned();
		v39 = R([vdupq_n_u32(0); 1]);
		v40 = (cx.tg as u64).wrapping_add(32);
		v61 = (((v10 as u64)) as *const u32).read_unaligned();
		v63 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v10.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v10.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v10.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v10.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v10.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v75 = (((v10.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0)) {
			v78 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v82 = (((v31.wrapping_add((((v32 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v78 >= v82)) {
				return;
			} else {
				v87 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v92 = (((v31.wrapping_add((((v32.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v87 >= v92)) {
					return;
				} else {
					v96 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v101 = (((v31.wrapping_add((((v32.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v96 >= v101)) {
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
	v106 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v107 = iota(cx.lid0);
	v108 = and_r(v107, splat(0xffff));
	if ((v106 >= v61)) {
		return;
	} else {
		'b16: {
			v112 = (v106 as u64);
			v113 = v112.wrapping_mul(28u64);
			v114 = v11.wrapping_add(v113);
			v115 = v14.wrapping_add(v113);
			v116 = (((v115 as u64)) as *const u32).read_unaligned();
			v118 = (((v116 as u16)) as u32);
			if ((v118 != 0u32)) {
				v122 = (((v115.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v122 != 0u32)) {
					v128 = ceq_r(v108, splat(0u32 as u32));
					v129 = any(&v128);
					if v129 {
						(((v27.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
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
			v132 = (v118 == 0u32);
			if v132 {
				v145 = 1u32;
				break 'b21;
			} else {
				v141 = (((v115.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v143 = (((v141 as u16)) as u32);
				v145 = v143;
				break 'b21;
			}
		}
		v146 = (v145 as u16);
		v147 = (v146 as u32);
		if ((v147 == 0u32)) {
			v152 = ceq_r(v108, splat(0u32 as u32));
			v153 = any(&v152);
			if v153 {
				(((v27.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v156 = (((v114.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v158 = (((v114.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v159 = v106.wrapping_mul(v71);
				v163 = v15.wrapping_add((((v159.wrapping_mul(v67) as u64)).wrapping_mul(32u64)));
				v164 = (v159 as u64);
				v166 = v17.wrapping_add(v164.wrapping_mul(4u64));
				v168 = v22.wrapping_add(v164.wrapping_mul(8u64));
				v169 = v23.wrapping_add(v164);
				v173 = v24.wrapping_add((((v106.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v174 = v164.wrapping_mul(2u64);
				v175 = v25.wrapping_add(v174);
				v176 = v26.wrapping_add(v174);
				v177 = v108;
				v179 = ceq_r(v177, splat(0u32 as u32));
				v180 = any(&v179);
				if v180 {
					'b31: {
						if v132 {
							(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v205 = { let b = bits(&v179); let x = (v147 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					(((v40.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words1(v205)[last(&v179)] as u32));
					v208 = fla((cx.fp as u64).wrapping_add(27648), 8);
					zrob((cx.fp as u64).wrapping_add(27648), &v179, 8);
					{ let i = words1(iota(0)); stj_u32(v179, v205, |j| (((cx.fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v211 = fla((cx.fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v179, splat(v147 as u32), |j| (((cx.fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v218 = v21.wrapping_add((((v63.wrapping_add(v106).wrapping_mul(v65).wrapping_add(v118) as u64)).wrapping_mul(8u64)));
					{ let f = at((cx.fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v179) & 7] as *const u8, (v218 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v191 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v192 = fla((cx.fp as u64).wrapping_add(27648), 8);
				st64n((cx.fp as u64).wrapping_add(27648) as u64, splat64(v18.wrapping_add((((v191 as u64)).wrapping_mul(40u64))) as u64));
				v197 = (v146 as i32);
				v198 = ((0i64 as i32) < v197);
				if v198 {
					(v221, v222, v223, v224, v225, v226) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v227 = (v221 as i32);
							v230 = and_r(add_r(splat(v227 as u32), v108), splat(0xffff));
							v231 = v230;
							v233 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v231.0[r]), vreinterpretq_s32_u32(splat(v197 as u32).0[r]))));
							v234 = any(&v233);
							if v234 {
								'b45: {
									if v132 {
										v260 = splat(1u32 as u32);
										break 'b45;
									} else {
										v258 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v166 as u64))) as *const u32, v230.0[r], v233.0[r])));
										v260 = v258;
										break 'b45;
									}
								}
								'b61: {
									v261 = fla((cx.fp as u64).wrapping_add(30208), 4);
									v262 = f32::from_bits(2139095040u32 as u32);
									{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<1> = splat(v262.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v233.0[r], v.0[r], o)); } }
									v264 = ((-1i64 as i32) as i16);
									v265 = fla((cx.fp as u64).wrapping_add(30976), 12);
									zrob((cx.fp as u64).wrapping_add(30976), &v233, 12);
									zro(at((cx.fp as u64).wrapping_add(30976), iota(0), 12), &v233, 8);
									{ let i = words1(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30976)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v269 = fla((cx.fp as u64).wrapping_add(30980), 12);
									{ let i = words1(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30980)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v271 = fla((cx.fp as u64).wrapping_add(30984), 12);
									{ let i = words1(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30984)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v273 = fla((cx.fp as u64).wrapping_add(31488), 12);
									zrob((cx.fp as u64).wrapping_add(31488), &v233, 12);
									zro(at((cx.fp as u64).wrapping_add(31488), iota(0), 12), &v233, 8);
									{ let i = words1(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(31488)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v277 = fla((cx.fp as u64).wrapping_add(31492), 12);
									{ let i = words1(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(31492)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v279 = fla((cx.fp as u64).wrapping_add(31496), 12);
									{ let i = words1(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(31496)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v282 = cne_r(v260, splat(0u32 as u32));
									v283 = and_r(v233, v282);
									v284 = any(&v283);
									if v284 {
										'b70: {
											if v284 {
												v324 = (v156 as u32);
												if ((0u32 < v324)) {
													(v292, v293) = (0u32, splat((-1i64 as i32) as u32));
													'l76: loop {
														v298 = add64(splat64(v163 as u64), mul64(sx64(mul_r(v231, splat(((v156 as i32)) as u32))), splat64(32u64 as u64)));
														v301 = add64(v298, splat64((((v292 as u64)).wrapping_mul(32u64)) as u64));
														v303 = lda_i16(add64(v301, splat64(6u64 as u64)), v283);
														v306 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v303.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v307 = and_r(v283, v306);
														v308 = bic_r(v283, v307);
														v309 = fla((cx.fp as u64).wrapping_add(32768), 4);
														v310 = lda_u32(v301, v308);
														{ let p = ((cx.fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = v310; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v308.0[r], v.0[r], o)); } }
														v312 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
														v313 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(8 * r))));
														v315 = ({ let w0 = words1(v312); let w1 = words1(v313); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v316 = and_r(v308, v315);
														v317 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
														{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<1> = v317; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v316.0[r], v.0[r], o)); } }
														v320 = bsl_r(v316, splat(((v292 as i32)) as u32), v293);
														if v284 {
															v330 = v292.wrapping_add(1u32);
															if v284 {
																if ((v330 < v324)) {
																	(v292, v293) = (v330, v320);
																	continue 'l76;
																} else {
																	v322 = v320;
																	break 'b70;
																}
															} else {
																v322 = v320;
																break 'b70;
															}
														} else {
															v322 = v320;
															break 'b70;
														}
													}
												} else {
													v322 = splat((-1i64 as i32) as u32);
													break 'b70;
												}
											} else {
												v322 = splat((-1i64 as i32) as u32);
												break 'b70;
											}
										}
										if v284 {
											v339 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v322.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v340 = and_r(v283, v339);
											v341 = any(&v340);
											if v341 {
												v348 = add64(splat64(v163 as u64), mul64(sx64(mul_r(v231, splat(((v156 as i32)) as u32))), splat64(32u64 as u64)));
												v352 = add64(v348, mul64(cat_w(v322, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
												v354 = lda_i16(add64(v352, splat64(4u64 as u64)), v340);
												v355 = bsl_r(v340, v354, splat(v264 as i32 as u32));
												v357 = lda_i16(add64(v352, splat64(6u64 as u64)), v340);
												v358 = bsl_r(v340, v357, splat(v264 as i32 as u32));
												cpy(at((cx.fp as u64).wrapping_add(30976), iota(0), 12), l64(add64(v352, splat64(8u64 as u64))), &v340, 12);
												cpy(at((cx.fp as u64).wrapping_add(31488), iota(0), 12), l64(add64(v352, splat64(20u64 as u64))), &v340, 12);
												(v288, v289, v290) = (v322, v355, v358);
												break 'b61;
											} else {
												(v288, v289, v290) = (v322, splat(v264 as i32 as u32), splat(v264 as i32 as u32));
												break 'b61;
											}
										} else {
											(v288, v289, v290) = (v322, splat(v264 as i32 as u32), splat(v264 as i32 as u32));
											break 'b61;
										}
									} else {
										(v288, v289, v290) = (splat((-1i64 as i32) as u32), splat(v264 as i32 as u32), splat(v264 as i32 as u32));
										break 'b61;
									}
								}
								if v234 {
									'b88: {
										v365 = (v75 != 0u32);
										if v365 {
											v369 = bsl_r(v233, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v288.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v365 { u32::MAX } else { 0 }));
											v372 = v369;
											break 'b88;
										} else {
											v372 = splat(if v365 { u32::MAX } else { 0 });
											break 'b88;
										}
									}
									'b103: {
										v373 = v372;
										v374 = and_r(v233, v373);
										v378 = lda_u32(add64(splat64(v13 as u64), mul64(sx64(v289), splat64(4u64 as u64))), v374);
										v381 = and_r(v372, ceq_r(v378, splat(2u32 as u32)));
										v382 = and_r(v233, v381);
										v383 = any(&v382);
										if v383 {
											'b107: {
												v385 = fla((cx.fp as u64).wrapping_add(32768), 4);
												{ let p = ((cx.fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v382.0[r], v.0[r], o)); } }
												if v383 {
													v415 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
													v416 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v382) as u64 * 4)) as *const u32).read_unaligned();
													if ((v416 < v69)) {
														(v391, v392, v393) = (v382, splat(0u32 as u32), v39);
														'l112: loop {
															v394 = v106.wrapping_mul(v69);
															v395 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
															v396 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v391) as u64 * 4)) as *const u32).read_unaligned();
															v401 = (((base_on(&v391, (v12.wrapping_add((((v394.wrapping_add(v396) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v404 = ceq_r(splat(v401 as u32), v288);
															v405 = and_r(v391, v404);
															v406 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
															v407 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v405) as u64 * 4)) as *const u32).read_unaligned();
															v408 = bsl_r(v405, splat(v407 as u32), v392);
															v409 = orr_r(v393, v405);
															v410 = bic_r(v391, v409);
															v411 = any(&v410);
															if v411 {
																v422 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
																{ let p = ((cx.fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = add_r(v422, splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v410.0[r], v.0[r], o)); } }
																if v411 {
																	v427 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
																	v428 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v410) as u64 * 4)) as *const u32).read_unaligned();
																	if ((v428 < v69)) {
																		(v391, v392, v393) = (v410, v408, v409);
																		continue 'l112;
																	} else {
																		v413 = v408;
																		break 'b107;
																	}
																} else {
																	v413 = v408;
																	break 'b107;
																}
															} else {
																v413 = v408;
																break 'b107;
															}
														}
													} else {
														v413 = splat(0u32 as u32);
														break 'b107;
													}
												} else {
													v413 = splat(0u32 as u32);
													break 'b107;
												}
											}
											if v383 {
												v435 = { let b = bits(&v382); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v436 = bsl_r(v382, v435, splat(4294967295u32 as u32));
												v441 = mul_r(add_r(mul_r(add_r(splat(v159 as u32), v230), splat(v69 as u32)), v413), splat(16u32 as u32));
												v444 = add64(splat64(v16 as u64), mul64(cat_w(v441, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v445 = mul_r(v436, splat(16u32 as u32));
												v448 = add64(splat64(v19 as u64), mul64(cat_w(v445, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												if v383 {
													v451 = 0u32;
													'l132: loop {
														v453 = ((v451 as u64)).wrapping_mul(4u64);
														v454 = add64(v448, splat64(v453 as u64));
														v456 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v16 as u64)).wrapping_add((v453 as u64))) as *const u32, v441.0[r], v382.0[r])));
														{ let i = words1(v445); stj_u32(v382, v456, |j| ((0u64.wrapping_add((v19 as u64)).wrapping_add((v453 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v383 {
															v461 = v451.wrapping_add(1u32);
															if v383 {
																if ((v461 < 16u32)) {
																	v451 = v461;
																	continue 'l132;
																} else {
																	v389 = v436;
																	break 'b103;
																}
															} else {
																v389 = v436;
																break 'b103;
															}
														} else {
															v389 = v436;
															break 'b103;
														}
													}
												} else {
													v389 = v436;
													break 'b103;
												}
											} else {
												v389 = splat(4294967295u32 as u32);
												break 'b103;
											}
										} else {
											v389 = splat(4294967295u32 as u32);
											break 'b103;
										}
									}
									if v234 {
										v469 = ld64n((cx.fp as u64).wrapping_add(27648) as u64);
										v472 = add64(v469, mul64(cat_w(v230, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										v473 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(8 * r))));
										sta_u32(v472, v233, v473);
										sta_u16(add64(v472, splat64(4u64 as u64)), v233, v289);
										sta_u16(add64(v472, splat64(6u64 as u64)), v233, v290);
										cpy(l64(add64(v472, splat64(8u64 as u64))), at((cx.fp as u64).wrapping_add(30976), iota(0), 12), &v233, 12);
										cpy(l64(add64(v472, splat64(20u64 as u64))), at((cx.fp as u64).wrapping_add(31488), iota(0), 12), &v233, 12);
										sta_u32(add64(v472, splat64(32u64 as u64)), v233, v260);
										sta_u32(add64(v472, splat64(36u64 as u64)), v233, v389);
										v487 = fla((cx.fp as u64).wrapping_add(32768), 4);
										zrob((cx.fp as u64).wrapping_add(32768), &v233, 4);
										{ let i = words1(iota(0)); stj_u16(v233, splat(v264 as i32 as u32), |j| (((cx.fp as u64).wrapping_add(32768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v490 = fla((cx.fp as u64).wrapping_add(32770), 4);
										{ let i = words1(iota(0)); stj_u16(v233, splat(v264 as i32 as u32), |j| (((cx.fp as u64).wrapping_add(32770)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v493 = add_r(splat(v191 as u32), v230);
										cpy(at(0u64.wrapping_add((v20 as u64)), v493, 4), at((cx.fp as u64).wrapping_add(32768), iota(0), 4), &v233, 4);
										v499 = ceq_r(v289, splat((-1i64 as i32) as u32));
										v500 = v499;
										v501 = bic_r(v233, v500);
										v502 = ld_u32(((cx.fp as u64).wrapping_add(30976)) as *const u8, iota(0), 12);
										v503 = ceq_r(v502, splat((0i64 as i32) as u32));
										v504 = v503;
										v505 = bic_r(v501, v504);
										v506 = ld_u32(((cx.fp as u64).wrapping_add(30980)) as *const u8, iota(0), 12);
										v508 = orr_r(v503, ceq_r(v506, splat((0i64 as i32) as u32)));
										v509 = v508;
										v510 = and_r(v501, v509);
										v511 = ld_u32(((cx.fp as u64).wrapping_add(31488)) as *const u8, iota(0), 12);
										v512 = ceq_r(v511, splat((0i64 as i32) as u32));
										v513 = v512;
										v514 = bic_r(v510, v513);
										v515 = ld_u32(((cx.fp as u64).wrapping_add(31492)) as *const u8, iota(0), 12);
										v519 = orr_r(v499, and_r(v508, orr_r(v512, ceq_r(v515, splat((0i64 as i32) as u32)))));
										v520 = bsl_r(v233, v519, splat(if false { u32::MAX } else { 0 }));
										if ((v227 == (0i64 as i32))) {
											v524 = bsl_r(v233, v260, v222);
											v525 = bsl_r(v233, v519, v223);
											v527 = ceq_r(v520, R([vdupq_n_u32(0); 1]));
											v528 = and_r(v233, v527);
											v529 = any(&v528);
											if v529 {
												v532 = ld_u32(((cx.fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v533 = ld_u32(((cx.fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v534 = { let w0 = words1(v532); let w1 = words1(v533); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v536 = bsl_r(v528, v534, v224);
												v537 = ld_u32(((cx.fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v538 = ld_u32(((cx.fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v540 = bsl_r(v528, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v537.0[r]), vreinterpretq_s32_u32(v538.0[r])))), v225);
												(v247, v248, v249, v250, v251) = (v520, v524, v525, v536, v540);
												break 'b42;
											} else {
												(v247, v248, v249, v250, v251) = (v520, v524, v525, v224, v225);
												break 'b42;
											}
										} else {
											(v247, v248, v249, v250, v251) = (v520, v222, v223, v224, v225);
											break 'b42;
										}
									} else {
										(v247, v248, v249, v250, v251) = (splat(if false { u32::MAX } else { 0 }), v222, v223, v224, v225);
										break 'b42;
									}
								} else {
									(v247, v248, v249, v250, v251) = (splat(if false { u32::MAX } else { 0 }), v222, v223, v224, v225);
									break 'b42;
								}
							} else {
								(v247, v248, v249, v250, v251) = (splat(if false { u32::MAX } else { 0 }), v222, v223, v224, v225);
								break 'b42;
							}
						}
						'b55: {
							if ((v73 != 0u32)) {
								'b64: {
									v549 = v247;
									v550 = bits(&v549) as u32;
									v551 = fla((cx.fp as u64).wrapping_add(30208), 4);
									v552 = (v550.count_ones() as u32);
									{ let v: R<1> = splat(v552 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(30208)) as *mut u32).add(8 * r), v.0[r]); } }
									v554 = bits(&v549) as u32;
									v558 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v554 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
									v559 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(8 * r))));
									v560 = (((cx.fp as u64).wrapping_add(30208).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
									if v234 {
										'b73: {
											v563 = and_r(v233, v549);
											v564 = bic_r(v233, v549);
											v565 = any(&v563);
											if v565 {
												v571 = add64(splat64(v169 as u64), cat_w(v230, R([vdupq_n_u32(0); 1])));
												{ let i = words1(v230); stj_u8(v563, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v574 = v226.wrapping_add(0u32);
												v575 = add_r(splat(v574 as u32), v558);
												{ let i = words1(v575); stj_u16(v563, v230, |j| ((0u64.wrapping_add((v30 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v582 = any(&v564);
										if v582 {
											{ let i = words1(v230); stj_u8(v564, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b64;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								}
								v568 = v226.wrapping_add(v560);
								v543 = v568;
								break 'b55;
							} else {
								v543 = v226;
								break 'b55;
							}
						}
						v545 = (v227.wrapping_add((8i64 as i32)) as u16);
						if ((((v545 as i32)) < v197)) {
							(v221, v222, v223, v224, v225, v226) = (v545, v248, v249, v250, v251, v543);
							continue 'l34;
						} else {
							(v236, v237, v238, v239, v240) = (v543, v249, v248, v250, v251);
							break 'b35;
						}
					}
				} else {
					(v236, v237, v238, v239, v240) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v73 == 0u32)) {
				return;
			} else {
				'b48: {
					v592 = v147.wrapping_sub(v236);
					if ((v592 == 0u32)) {
						v598 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v592 > v236)) {
								v600 = v592.wrapping_sub(v236);
								v603 = v600;
								break 'b58;
							} else {
								v603 = 0u32;
								break 'b58;
							}
						}
						v604 = v147.wrapping_add(v603);
						v598 = v604;
						break 'b48;
					}
				}
				'b67: {
					if v132 {
						v610 = 0u32;
						break 'b67;
					} else {
						v608 = (((v115.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v610 = v608;
						break 'b67;
					}
				}
				'b83: {
					v611 = v610.wrapping_add(v147);
					v613 = (v598 > ((v158 as u32)));
					if v613 {
						v621 = v613;
						break 'b83;
					} else {
						v616 = v611.wrapping_add(v598);
						v618 = (((v114.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v619 = (v616 > v618);
						v621 = v619;
						break 'b83;
					}
				}
				v622 = v621;
				if v622 {
					if v180 {
						(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v27.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b104: {
						if v180 {
							v634 = v173.wrapping_add(0u64);
							(((v173.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v634 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b119: {
						if ((v592 > 0u32)) {
							'b127: {
								if v198 {
									(v648, v649, v650) = (0u16, 0u32, 0u32);
									'l126: loop {
										'b144: {
											v651 = (v648 as i32);
											v656 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v651 as u32), v108), splat(0xffff)).0[r])))))), splat(0xffff));
											v657 = cat_w(v656, R([vdupq_n_u32(0); 1]));
											v659 = add64(splat64(v168 as u64), mul64(v657, splat64(8u64 as u64)));
											v660 = v656;
											v662 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v660.0[r]), vreinterpretq_s32_u32(splat(v197 as u32).0[r]))));
											v663 = any(&v662);
											if v663 {
												if ((v651 == (0i64 as i32))) {
													'b163: {
														v697 = bsl_r(v662, v237, splat(if true { u32::MAX } else { 0 }));
														v698 = v697;
														v699 = and_r(v662, v698);
														v700 = bic_r(v662, v698);
														v701 = any(&v699);
														if v701 {
															{ let i = words1(v656); stj_u32(v699, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v656); stj_u32(v699, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b163;
														} else {
															break 'b163;
														}
													}
													v749 = bsl_r(v700, v238, splat(0u32 as u32));
													v750 = bsl_r(v700, v239, splat(0u32 as u32));
													v751 = bsl_r(v700, v240, splat(if false { u32::MAX } else { 0 }));
													(v676, v677, v678, v679) = (v750, v697, v751, v749);
													break 'b144;
												} else {
													'b164: {
														v703 = ld64n((cx.fp as u64).wrapping_add(27648) as u64);
														v705 = add64(v703, mul64(v657, splat64(40u64 as u64)));
														v707 = lda_i16(add64(v705, splat64(4u64 as u64)), v662);
														v708 = fla((cx.fp as u64).wrapping_add(32512), 12);
														cpy(at((cx.fp as u64).wrapping_add(32512), iota(0), 12), l64(add64(v705, splat64(8u64 as u64))), &v662, 12);
														v711 = fla((cx.fp as u64).wrapping_add(33024), 12);
														cpy(at((cx.fp as u64).wrapping_add(33024), iota(0), 12), l64(add64(v705, splat64(20u64 as u64))), &v662, 12);
														v715 = ceq_r(v707, splat((-1i64 as i32) as u32));
														v716 = v715;
														v717 = bic_r(v662, v716);
														v718 = ld_u32(((cx.fp as u64).wrapping_add(32512)) as *const u8, iota(0), 12);
														v719 = ceq_r(v718, splat((0i64 as i32) as u32));
														v720 = v719;
														v721 = bic_r(v717, v720);
														v722 = fla((cx.fp as u64).wrapping_add(32516), 12);
														v723 = ld_u32(((cx.fp as u64).wrapping_add(32516)) as *const u8, iota(0), 12);
														v725 = orr_r(v719, ceq_r(v723, splat((0i64 as i32) as u32)));
														v726 = v725;
														v727 = and_r(v717, v726);
														v728 = ld_u32(((cx.fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v729 = ceq_r(v728, splat((0i64 as i32) as u32));
														v730 = v729;
														v731 = bic_r(v727, v730);
														v732 = fla((cx.fp as u64).wrapping_add(33028), 12);
														v733 = ld_u32(((cx.fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v738 = bsl_r(v662, orr_r(v715, and_r(v725, orr_r(v729, ceq_r(v733, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v739 = v738;
														v740 = and_r(v662, v739);
														v741 = bic_r(v662, v739);
														v742 = any(&v740);
														if v742 {
															{ let i = words1(v656); stj_u32(v740, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v656); stj_u32(v740, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b164;
														} else {
															break 'b164;
														}
													}
													v758 = any(&v741);
													if v758 {
														v761 = lda_u32(add64(v705, splat64(32u64 as u64)), v741);
														v762 = bsl_r(v741, v761, splat(0u32 as u32));
														v763 = fla((cx.fp as u64).wrapping_add(32520), 12);
														v764 = ld_u32(((cx.fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v765 = fla((cx.fp as u64).wrapping_add(33032), 12);
														v766 = ld_u32(((cx.fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v767 = { let w0 = words1(v764); let w1 = words1(v766); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v769 = bsl_r(v741, v767, splat(0u32 as u32));
														v770 = ld_u32(((cx.fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v771 = ld_u32(((cx.fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v773 = bsl_r(v741, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v770.0[r]), vreinterpretq_s32_u32(v771.0[r])))), splat(if false { u32::MAX } else { 0 }));
														(v676, v677, v678, v679) = (v769, v738, v773, v762);
														break 'b144;
													} else {
														(v676, v677, v678, v679) = (splat(0u32 as u32), v738, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
														break 'b144;
													}
												}
											} else {
												(v676, v677, v678, v679) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
												break 'b144;
											}
										}
										'b167: {
											v680 = { let v = words1(v676); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v681 = (v680 as i32);
											v683 = ceq_r(v677, R([vdupq_n_u32(0); 1]));
											v684 = bits(&v683) as u32;
											v685 = fla((cx.fp as u64).wrapping_add(32768), 4);
											v686 = (v684.count_ones() as u32);
											{ let v: R<1> = splat(v686 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(32768)) as *mut u32).add(8 * r), v.0[r]); } }
											v688 = bits(&v683) as u32;
											v692 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v688 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v693 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
											v694 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											v695 = any(&v683);
											if v695 {
												'b173: {
													v776 = v649.wrapping_add(0u32);
													v777 = add_r(splat(v776 as u32), v692);
													v779 = clt_r(v777, splat(v236 as u32));
													v780 = and_r(v683, v779);
													v781 = bic_r(v683, v779);
													v783 = mul64(cat_w(v777, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
													v785 = ld_u16(base_on(&v780, 0u64.wrapping_add((v30 as u64))), ix_on(v780, v777), 2);
													v786 = v785;
													v789 = bsl_r(v781, add_r(splat(v147 as u32), sub_r(v777, splat(v236 as u32))), v786);
													v790 = add64(splat64(v175 as u64), v783);
													v791 = and_r(v789, splat(0xffff));
													{ let i = words1(v777); stj_u16(v683, v791, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words1(v777); stj_u16(v683, v656, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v795 = add_r(splat(1u32 as u32), v777);
													v797 = clt_r(v795, splat(255u32 as u32));
													v798 = and_r(v683, v797);
													v799 = bic_r(v683, v797);
													v800 = any(&v798);
													if v800 {
														v812 = add64(splat64(v169 as u64), cat_w(v789, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v789); stj_u8(v798, and_r(v795, splat(0xff)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words1(v795); stj_u16(v798, v791, |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b173;
													} else {
														break 'b173;
													}
												}
												'b182: {
													v821 = any(&v799);
													if v821 {
														v824 = add64(splat64(v169 as u64), cat_w(v789, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v789); stj_u8(v799, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b182;
													} else {
														break 'b182;
													}
												}
												'b187: {
													v830 = ceq_r(v678, R([vdupq_n_u32(0); 1]));
													v831 = and_r(v683, v830);
													v832 = bic_r(v683, v830);
													v833 = any(&v831);
													if v833 {
														{ let i = words1(v656); stj_u32(v831, v660, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v836 = add64(v659, splat64(4u64 as u64));
														{ let i = words1(v656); stj_u32(v831, v789, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b187;
													} else {
														break 'b187;
													}
												}
												'b190: {
													v841 = any(&v832);
													if v841 {
														{ let i = words1(v656); stj_u32(v832, v789, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words1(v656); stj_u32(v832, v660, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												v849 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v683, v656), 8);
												v852 = add64(splat64(v166 as u64), mul64(sx64(v849), splat64(4u64 as u64)));
												v854 = ceq_r(v679, splat(0u32 as u32));
												v855 = bic_r(v683, v854);
												v856 = ((-1i64 as i32) as u32);
												v857 = R(core::array::from_fn::<_, 1, _>(|r| vclzq_u32(v679.0[r])));
												v860 = bsl_r(v855, sub_r(splat(31u32 as u32), v857), splat(v856 as u32));
												sta_u32(v852, v683, add_r(v679, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v860.0[r], vdupq_n_u32(31))))))));
												v865 = add64(v659, splat64(4u64 as u64));
												v866 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v683, v656), 8);
												v869 = add64(splat64(v166 as u64), mul64(sx64(v866), splat64(4u64 as u64)));
												sta_u32(v869, v683, add_r(v679, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v860.0[r], vdupq_n_u32(31))))))));
												v874 = fla((cx.fp as u64).wrapping_add(34560), 4);
												zrob((cx.fp as u64).wrapping_add(34560), &v683, 4);
												v876 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v683, v656), 8);
												{ let i = words1(iota(0)); stj_u16(v683, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v876.0[r])))))), |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v879 = fla((cx.fp as u64).wrapping_add(34562), 4);
												v880 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v683, v656), 8);
												{ let i = words1(iota(0)); stj_u16(v683, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v880.0[r])))))), |j| (((cx.fp as u64).wrapping_add(34562)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v884 = add_r(splat(v191 as u32), v656);
												cpy(at(0u64.wrapping_add((v20 as u64)), v884, 4), at((cx.fp as u64).wrapping_add(34560), iota(0), 4), &v683, 4);
												break 'b167;
											} else {
												break 'b167;
											}
										}
										v804 = v650.wrapping_add(((v681 as u32)));
										v805 = v649.wrapping_add(v694);
										v807 = (v651.wrapping_add((8i64 as i32)) as u16);
										if ((((v807 as i32)) < v197)) {
											(v648, v649, v650) = (v807, v805, v804);
											continue 'l126;
										} else {
											(v665, v666) = (v805, v804);
											break 'b127;
										}
									}
								} else {
									(v665, v666) = (0u32, 0u32);
									break 'b127;
								}
							}
							v667 = fla((cx.fp as u64).wrapping_add(30208), 4);
							v668 = add_r(splat(v665 as u32), v177);
							{ let v: R<1> = v668; for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(30208)) as *mut u32).add(8 * r), v.0[r]); } }
							v892 = v9;
							'l135: loop {
								'b158: {
									v893 = any(&v892);
									if v893 {
										v899 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(8 * r))));
										v901 = clt_r(v899, splat(v236 as u32));
										v902 = and_r(v892, v901);
										v903 = any(&v902);
										if v903 {
											v906 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(8 * r))));
											v910 = ld_u16((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v902, v906), 2);
											v911 = cat_w(v910, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v910); stj_u8(v902, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words1(v910); stj_u32(v902, splat(0u32 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v903 {
												v919 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(8 * r))));
												{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<1> = add_r(v919, splat(8u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v902.0[r], v.0[r], o)); } }
												v892 = v902;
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
								v896 = 255u32.min(v598.checked_div(2u32).unwrap_or(0));
								{ let v: R<1> = splat(v896 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(30208)) as *mut u32).add(8 * r), v.0[r]); } }
								(v924, v925) = (v9, v668);
								'l170: loop {
									v926 = any(&v924);
									if v926 {
										v928 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(8 * r))));
										v930 = clt_r(v925, v928);
										v931 = and_r(v924, v930);
										v932 = any(&v931);
										if v932 {
											v935 = add_r(v925, splat(1u32 as u32));
											{ let i = words1(v935); stj_u16(v931, splat(0u16 as u32), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v932 {
												v942 = add_r(v925, splat(8u32 as u32));
												(v924, v925) = (v931, v942);
												continue 'l170;
											} else {
												v645 = v666;
												break 'b119;
											}
										} else {
											v645 = v666;
											break 'b119;
										}
									} else {
										v645 = v666;
										break 'b119;
									}
								}
							}
						} else {
							v645 = 0u32;
							break 'b119;
						}
					}
					if v180 {
						'b147: {
							(((v115.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v147);
							(((v115.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v598);
							(((v115.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v645);
							(((v115.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v191);
							v953 = v115.wrapping_add(12u64);
							if v132 {
								v959 = 0u32;
								break 'b147;
							} else {
								v957 = (((v953 as u64)) as *const u32).read_unaligned();
								v959 = v957;
								break 'b147;
							}
						}
						(((v953 as u64)) as *mut u32).write_unaligned(v959.wrapping_add(v147));
						(((v115 as u64)) as *mut u32).write_unaligned(v118.wrapping_add(1u32));
						(((v27.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v592);
						if ((v598 > 0u32)) {
							{ let b = bits(&v179); let xs = words1(splat(1u32 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r | x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words1(splat(v598 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words1(splat(v147 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words1(splat(v592 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `clearBucketsBatchKernel`'s region 2 (Split(186, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13e47275000d0e5c(cx: Cx, st: *mut u8) -> u32 {
	let mut v31: u32;
	let mut v75: u32;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v128: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: u32;
	let mut v170: R<2>;
	let mut v174: R<1>;
	let mut v62: R<1>;
	let mut v0: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v198: u32;
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v0 = R([vdupq_n_u32(u32::MAX); 1]);
	v31 = (st.add(368) as *const u32).read_unaligned();
	v75 = (st.add(384) as *const u32).read_unaligned();
	v109 = (st.add(400) as *const u32).read_unaligned();
	v115 = (st.add(416) as *const u32).read_unaligned();
	v116 = (st.add(432) as *const u64).read_unaligned();
	v128 = (st.add(448) as *const u64).read_unaligned();
	v131 = (st.add(464) as *const u64).read_unaligned();
	v135 = (st.add(480) as *const u64).read_unaligned();
	v137 = (st.add(496) as *const u64).read_unaligned();
	v139 = (st.add(512) as *const R<1>).read_unaligned();
	v141 = (st.add(544) as *const R<1>).read_unaligned();
	v144 = (st.add(576) as *const u32).read_unaligned();
	v170 = (st.add(592) as *const R<2>).read_unaligned();
	v174 = (st.add(656) as *const R<1>).read_unaligned();
	'b3: {
		v190 = and_r(v174, ceq_r(and_r(v62, splat(31u32 as u32)), splat(0u32 as u32)));
		v191 = any(&v190);
		if v191 {
			{ let a = l64(v170); let xs = words1(mvn_r(v141)); let ys = [0; 8]; let b = bits(&v190); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_and((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	(st.add(368) as *mut u32).write_unaligned(v31);
	(st.add(384) as *mut u32).write_unaligned(v75);
	(st.add(400) as *mut u32).write_unaligned(v109);
	(st.add(416) as *mut u32).write_unaligned(v115);
	(st.add(432) as *mut u64).write_unaligned(v116);
	(st.add(448) as *mut u64).write_unaligned(v128);
	(st.add(464) as *mut u64).write_unaligned(v131);
	(st.add(480) as *mut u64).write_unaligned(v135);
	(st.add(496) as *mut u64).write_unaligned(v137);
	(st.add(512) as *mut R<1>).write_unaligned(v139);
	(st.add(544) as *mut R<1>).write_unaligned(v141);
	(st.add(576) as *mut u32).write_unaligned(v144);
	return 3;
}

/// `emitFlatTreesBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13e78639f1cea5f1(cx: Cx, k: R<1>) {
	let mut v6: R<1>;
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
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v80: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u32;
	let mut v107: u64;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: i32;
	let mut v123: f32;
	let mut v124: u64;
	let mut v125: i32;
	let mut v127: f32;
	let mut v128: f32;
	let mut v129: u32;
	let mut v133: u64;
	let mut v136: u32;
	let mut v141: u64;
	let mut v144: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: u32;
	let mut v173: i32;
	let mut v174: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v179: u32;
	let mut v181: u8;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u8;
	let mut v185: u32;
	let mut v191: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v197: i16;
	let mut v201: u32;
	let mut v203: u16;
	let mut v206: u8;
	let mut v209: u8;
	let mut v210: u64;
	let mut v211: i16;
	let mut v212: u32;
	let mut v225: u32;
	let mut v226: u32;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u64;
	let mut v231: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v468: u64;
	let mut v469: u64;
	let mut v471: u64;
	let mut v474: u32;
	let mut v476: u64;
	let mut v478: u64;
	let mut v480: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: i32;
	let mut v222: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v247: u64;
	let mut v251: u64;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v260: u64;
	let mut v262: u64;
	let mut v264: u32;
	let mut v267: u64;
	let mut v269: u64;
	let mut v270: u32;
	let mut v484: u64;
	let mut v485: i16;
	let mut v502: u8;
	let mut v503: u32;
	let mut v223: bool;
	let mut v274: u32;
	let mut v278: u64;
	let mut v279: u32;
	let mut v280: u32;
	let mut v285: u32;
	let mut v287: bool;
	let mut v289: u32;
	let mut v304: i32;
	let mut v318: i32;
	let mut v306: u64;
	let mut v308: u64;
	let mut v311: u32;
	let mut v314: u8;
	let mut v490: u64;
	let mut v493: u64;
	let mut v495: i16;
	let mut v496: u32;
	let mut v497: u64;
	let mut v498: u32;
	let mut v293: u32;
	let mut v320: u64;
	let mut v322: u64;
	let mut v324: u32;
	let mut v327: u32;
	let mut v331: u64;
	let mut v332: i32;
	let mut v335: u32;
	let mut v339: u64;
	let mut v340: i32;
	let mut v506: u32;
	let mut v507: i16;
	let mut v509: u32;
	let mut v512: u64;
	let mut v513: u64;
	let mut v515: u64;
	let mut v516: u32;
	let mut v561: u64;
	let mut v562: u64;
	let mut v567: u64;
	let mut v572: u32;
	let mut v574: u32;
	let mut v575: u32;
	let mut v576: u32;
	let mut v577: u64;
	let mut v578: u64;
	let mut v579: i32;
	let mut v583: u64;
	let mut v584: u64;
	let mut v585: i32;
	let mut v589: f32;
	let mut v590: f32;
	let mut v591: f32;
	let mut v592: u32;
	let mut v595: u64;
	let mut v596: f32;
	let mut v602: u64;
	let mut v603: f32;
	let mut v609: u64;
	let mut v298: u32;
	let mut v343: i16;
	let mut v360: bool;
	let mut v361: u32;
	let mut v540: bool;
	let mut v521: u64;
	let mut v522: i16;
	let mut v348: u64;
	let mut v351: u64;
	let mut v353: i16;
	let mut v354: u32;
	let mut v355: u64;
	let mut v356: u32;
	let mut v541: u8;
	let mut v527: u64;
	let mut v528: i16;
	let mut v363: u32;
	let mut v364: i16;
	let mut v366: u32;
	let mut v369: u64;
	let mut v370: u64;
	let mut v372: u64;
	let mut v373: u32;
	let mut v420: u64;
	let mut v421: u64;
	let mut v426: u64;
	let mut v431: u32;
	let mut v433: u32;
	let mut v434: u32;
	let mut v435: u32;
	let mut v436: u64;
	let mut v437: i32;
	let mut v439: f32;
	let mut v440: u64;
	let mut v441: i32;
	let mut v443: f32;
	let mut v444: f32;
	let mut v445: u32;
	let mut v448: u64;
	let mut v454: u64;
	let mut v457: u32;
	let mut v461: u64;
	let mut v533: u64;
	let mut v534: i32;
	let mut v535: u64;
	let mut v536: i32;
	let mut v378: u64;
	let mut v379: i16;
	let mut v544: u64;
	let mut v545: i32;
	let mut v546: u64;
	let mut v547: i32;
	let mut v384: u64;
	let mut v385: i16;
	let mut v552: u64;
	let mut v553: i32;
	let mut v554: u64;
	let mut v555: i32;
	let mut v390: bool;
	let mut v392: u64;
	let mut v393: i32;
	let mut v394: u64;
	let mut v395: i32;
	let mut v402: u64;
	let mut v403: i32;
	let mut v404: u64;
	let mut v405: i32;
	let mut v411: u64;
	let mut v412: i32;
	let mut v413: u64;
	let mut v414: i32;
	'b5: {
		v6 = k;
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
		v44 = false;
		v45 = (((v7 as u64)) as *const u32).read_unaligned();
		v47 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
			v52 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v56 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v52 >= v56)) {
				return;
			} else {
				v61 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v66 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v61 >= v66)) {
					return;
				} else {
					v70 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v75 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v70 >= v75)) {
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
	v80 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v80 >= v45)) {
		return;
	} else {
		v84 = (cx.fp as u64).wrapping_add(14080);
		v85 = (v80 as u64);
		v87 = v15.wrapping_add(v85.wrapping_mul(32u64));
		core::ptr::copy((v87 as u64) as *const u8, (v84 as u64) as *mut u8, 32);
		v89 = (cx.fp as u64).wrapping_add(14108);
		v90 = (((v89 as u64)) as *const u32).read_unaligned();
		if ((((v90 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v99 = v15.wrapping_add((((v80.checked_div(v47).unwrap_or(0).wrapping_mul(v47) as u64)).wrapping_mul(32u64)));
			v100 = (((v99 as u64)) as *const u32).read_unaligned();
			v102 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v84 as u64)) as *const u32).read_unaligned();
			v106 = v105.wrapping_sub(v100);
			v107 = (cx.fp as u64).wrapping_add(14088);
			v108 = (((v107 as u64)) as *const u32).read_unaligned();
			v109 = v108.wrapping_sub(v102);
			v110 = (cx.fp as u64).wrapping_add(14096);
			v111 = (((v110 as u64)) as *const u32).read_unaligned();
			v112 = v111.wrapping_sub(v104);
			v113 = (cx.fp as u64).wrapping_add(14084);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			if ((v114 == 0u32)) {
				v117 = (cx.fp as u64).wrapping_add(17152);
				v119 = v10.wrapping_add(v85.wrapping_mul(12u64));
				core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 12);
				v121 = (((v117 as u64)) as *const i32).read_unaligned();
				v123 = (((v121 as f32)) * f32::from_bits(813694976u32));
				v124 = (cx.fp as u64).wrapping_add(17156);
				v125 = (((v124 as u64)) as *const i32).read_unaligned();
				v127 = (((v125 as f32)) * f32::from_bits(813694976u32));
				v128 = (v123 + v127);
				v129 = (((v107 as u64)) as *const u32).read_unaligned();
				v133 = v17.wrapping_add((((v129.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v133 as u64)) as *mut f32).write_unaligned(((v123 / v128)));
				v136 = (((v107 as u64)) as *const u32).read_unaligned();
				v141 = v17.wrapping_add((((v136.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v141 as u64)) as *mut f32).write_unaligned(((v127 / v128)));
				v144 = v87.wrapping_add(24u64);
				(((v144 as u64)) as *mut i32).write_unaligned(((((v109 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v150 = (cx.fp as u64).wrapping_add(17152);
				v152 = v9.wrapping_add(v85.wrapping_mul(28u64));
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 28);
				v157 = v11.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(8u64)));
				v158 = (((v150 as u64)) as *const u32).read_unaligned();
				v159 = v26.wrapping_add(0u64);
				v161 = (((v157.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v159 as u64)) as *mut u32).write_unaligned(v161);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v170, v171, v172, v173, v174) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b28: {
						v175 = v170.wrapping_sub(1u32);
						v176 = (v175 as u64);
						v177 = v176.wrapping_mul(4u64);
						v179 = (((v26.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
						v181 = (((v28.wrapping_add(v176) as u64)) as *const u8).read_unaligned();
						v182 = (v181 as u32);
						v183 = v29.wrapping_add(v176);
						v184 = (((v183 as u64)) as *const u8).read_unaligned();
						v185 = (v184 as u32);
						if ((v185 == 0u32)) {
							'b25: {
								v191 = (cx.fp as u64).wrapping_add(20992);
								v192 = (v179 as u64);
								v194 = v12.wrapping_add(v192.wrapping_mul(40u64));
								core::ptr::copy((v194 as u64) as *const u8, (v191 as u64) as *mut u8, 40);
								v196 = (cx.fp as u64).wrapping_add(20996);
								v197 = (((v196 as u64)) as *const i16).read_unaligned();
								v201 = (((v8.wrapping_add((((v197 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v203 = (((v201 & 65535u32)) as u16);
								v206 = (((v201.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v209 = (((v201.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v210 = (cx.fp as u64).wrapping_add(20998);
								v211 = (((v210 as u64)) as *const i16).read_unaligned();
								v212 = (v211 as u32);
								if ((((v209 as u32)) == 2u32)) {
									'b30: {
										v225 = v112.wrapping_add(v171);
										v226 = (((v110 as u64)) as *const u32).read_unaligned();
										v228 = v226.wrapping_add(v171).wrapping_mul(16u32);
										v229 = (cx.fp as u64).wrapping_add(23808);
										v230 = (cx.fp as u64).wrapping_add(21028);
										v231 = (((v230 as u64)) as *const u32).read_unaligned();
										(((v229 as u64)) as *mut u32).write_unaligned(v231.wrapping_mul(16u32));
										v234 = (cx.fp as u64).wrapping_add(24064);
										(((v234 as u64)) as *mut u32).write_unaligned(0u32);
										v236 = (((v234 as u64)) as *const u32).read_unaligned();
										if ((v236 < 16u32)) {
											'l29: loop {
												v274 = (((v234 as u64)) as *const u32).read_unaligned();
												v278 = v18.wrapping_add((((v228.wrapping_add(v274) as u64)).wrapping_mul(4u64)));
												v279 = (((v229 as u64)) as *const u32).read_unaligned();
												v280 = (((v234 as u64)) as *const u32).read_unaligned();
												v285 = (((v13.wrapping_add((((v279.wrapping_add(v280) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												(((v278 as u64)) as *mut u32).write_unaligned(v285);
												v287 = any(&v6);
												if v287 {
													v293 = (((v234 as u64)) as *const u32).read_unaligned();
													(((v234 as u64)) as *mut u32).write_unaligned(v293.wrapping_add(1u32));
													if v287 {
														v298 = (((v234 as u64)) as *const u32).read_unaligned();
														if ((v298 < 16u32)) {
															continue 'l29;
														} else {
															break 'b30;
														}
													} else {
														break 'b30;
													}
												} else {
													break 'b30;
												}
											}
										} else {
											break 'b30;
										}
									}
									v289 = v171.wrapping_add(1u32);
									(v240, v241) = (v225, v289);
									break 'b25;
								} else {
									(v240, v241) = (v212, v171);
									break 'b25;
								}
							}
							'b40: {
								v242 = v172.wrapping_add(1u32);
								v243 = (cx.fp as u64).wrapping_add(23808);
								v244 = (((v84 as u64)) as *const u32).read_unaligned();
								(((v243 as u64)) as *mut u32).write_unaligned(v244.wrapping_add(v172));
								v247 = (cx.fp as u64).wrapping_add(24064);
								(((v247 as u64)) as *mut i32).write_unaligned(((v106.wrapping_add(v172) as i32)));
								v251 = (cx.fp as u64).wrapping_add(24320);
								core::ptr::write_bytes((v251 as u64) as *mut u8, 0, 16);
								(((v251 as u64)) as *mut u16).write_unaligned(v203);
								v254 = (cx.fp as u64).wrapping_add(24322);
								(((v254 as u64)) as *mut u8).write_unaligned(v206);
								v256 = (cx.fp as u64).wrapping_add(24323);
								(((v256 as u64)) as *mut u8).write_unaligned(v209);
								v258 = (cx.fp as u64).wrapping_add(24324);
								(((v258 as u64)) as *mut u32).write_unaligned(v240);
								v260 = (cx.fp as u64).wrapping_add(24328);
								(((v260 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v262 = (cx.fp as u64).wrapping_add(24332);
								(((v262 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v264 = (((v243 as u64)) as *const u32).read_unaligned();
								v267 = v16.wrapping_add((((v264 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v251 as u64) as *const u8, (v267 as u64) as *mut u8, 16);
								v269 = v27.wrapping_add(v177);
								v270 = (((v243 as u64)) as *const u32).read_unaligned();
								(((v269 as u64)) as *mut u32).write_unaligned(v270);
								if ((v170 == 1u32)) {
									v304 = (((v247 as u64)) as *const i32).read_unaligned();
									v318 = v304;
									break 'b40;
								} else {
									v306 = (cx.fp as u64).wrapping_add(24832);
									v308 = (v175.wrapping_sub(1u32) as u64);
									v311 = (((v27.wrapping_add(v308.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									(((v306 as u64)) as *mut u32).write_unaligned(v311);
									v314 = (((v29.wrapping_add(v308) as u64)) as *const u8).read_unaligned();
									if ((((v314 as u32)) == 1u32)) {
										v327 = (((v306 as u64)) as *const u32).read_unaligned();
										v331 = v16.wrapping_add((((v327 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										v332 = (((v247 as u64)) as *const i32).read_unaligned();
										(((v331 as u64)) as *mut i32).write_unaligned(v332);
										v318 = v173;
										break 'b40;
									} else {
										v335 = (((v306 as u64)) as *const u32).read_unaligned();
										v339 = v16.wrapping_add((((v335 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										v340 = (((v247 as u64)) as *const i32).read_unaligned();
										(((v339 as u64)) as *mut i32).write_unaligned(v340);
										v318 = v173;
										break 'b40;
									}
								}
							}
							'b60: {
								(((v183 as u64)) as *mut u8).write_unaligned(1u8);
								v320 = (cx.fp as u64).wrapping_add(24832);
								v322 = v14.wrapping_add(v192.wrapping_mul(4u64));
								core::ptr::copy((v322 as u64) as *const u8, (v320 as u64) as *mut u8, 4);
								v324 = v182.wrapping_add(1u32);
								if ((v324 < v158)) {
									v343 = (((v320 as u64)) as *const i16).read_unaligned();
									if ((((v343 as i32)) >= (0i64 as i32))) {
										v348 = (cx.fp as u64).wrapping_add(25600);
										v351 = v157.wrapping_add((((v324 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v351 as u64) as *const u8, (v348 as u64) as *mut u8, 8);
										v353 = (((v320 as u64)) as *const i16).read_unaligned();
										v354 = (v353 as u32);
										v355 = (cx.fp as u64).wrapping_add(25604);
										v356 = (((v355 as u64)) as *const u32).read_unaligned();
										if ((v354 < v356)) {
											v363 = (((v348 as u64)) as *const u32).read_unaligned();
											v364 = (((v320 as u64)) as *const i16).read_unaligned();
											v366 = v363.wrapping_add(((v364 as u32)));
											v369 = v12.wrapping_add((((v366 as u64)).wrapping_mul(40u64)));
											v370 = (cx.fp as u64).wrapping_add(27648);
											core::ptr::copy((v369 as u64) as *const u8, (v370 as u64) as *mut u8, 40);
											v372 = (cx.fp as u64).wrapping_add(27680);
											v373 = (((v372 as u64)) as *const u32).read_unaligned();
											if ((v373 == 0u32)) {
												(v360, v361) = (false, v366);
												break 'b60;
											} else {
												v378 = (cx.fp as u64).wrapping_add(27652);
												v379 = (((v378 as u64)) as *const i16).read_unaligned();
												if ((((v379 as i32)) < (0i64 as i32))) {
													(v360, v361) = (false, v366);
													break 'b60;
												} else {
													v384 = (cx.fp as u64).wrapping_add(27654);
													v385 = (((v384 as u64)) as *const i16).read_unaligned();
													if ((((v385 as i32)) < (0i64 as i32))) {
														(v360, v361) = (false, v366);
														break 'b60;
													} else {
														v390 = any(&v6);
														if v390 {
															v392 = (cx.fp as u64).wrapping_add(27664);
															v393 = (((v392 as u64)) as *const i32).read_unaligned();
															v394 = (cx.fp as u64).wrapping_add(27676);
															v395 = (((v394 as u64)) as *const i32).read_unaligned();
															if ((v393.wrapping_add(v395) == (0i64 as i32))) {
																(v360, v361) = (false, v366);
																break 'b60;
															} else {
																if v390 {
																	v402 = (cx.fp as u64).wrapping_add(27656);
																	v403 = (((v402 as u64)) as *const i32).read_unaligned();
																	v404 = (cx.fp as u64).wrapping_add(27668);
																	v405 = (((v404 as u64)) as *const i32).read_unaligned();
																	if ((v403.wrapping_add(v405) == (0i64 as i32))) {
																		(v360, v361) = (false, v366);
																		break 'b60;
																	} else {
																		v411 = (cx.fp as u64).wrapping_add(27660);
																		v412 = (((v411 as u64)) as *const i32).read_unaligned();
																		v413 = (cx.fp as u64).wrapping_add(27672);
																		v414 = (((v413 as u64)) as *const i32).read_unaligned();
																		if ((v412.wrapping_add(v414) == (0i64 as i32))) {
																			(v360, v361) = (false, v366);
																			break 'b60;
																		} else {
																			(v360, v361) = (true, v366);
																			break 'b60;
																		}
																	}
																} else {
																	(v360, v361) = (v44, v366);
																	break 'b60;
																}
															}
														} else {
															(v360, v361) = (v44, v366);
															break 'b60;
														}
													}
												}
											}
										} else {
											(v360, v361) = (false, 0u32);
											break 'b60;
										}
									} else {
										(v360, v361) = (false, 0u32);
										break 'b60;
									}
								} else {
									(v360, v361) = (false, 0u32);
									break 'b60;
								}
							}
							if v360 {
								v420 = (v170 as u64);
								v421 = v420.wrapping_mul(4u64);
								(((v26.wrapping_add(v421) as u64)) as *mut u32).write_unaligned(v361);
								(((v27.wrapping_add(v421) as u64)) as *mut u32).write_unaligned(0u32);
								v426 = v28.wrapping_add(v420);
								(((v426 as u64)) as *mut u8).write_unaligned(((v324 as u8)));
								(((v29.wrapping_add(v420) as u64)) as *mut u8).write_unaligned(0u8);
								v431 = v170.wrapping_add(1u32);
								(v218, v219, v220, v221, v222) = (v431, v241, v242, v318, v174);
								break 'b28;
							} else {
								v433 = v174.wrapping_add(1u32);
								v434 = (((v107 as u64)) as *const u32).read_unaligned();
								v435 = v434.wrapping_add(v174);
								v436 = (cx.fp as u64).wrapping_add(21000);
								v437 = (((v436 as u64)) as *const i32).read_unaligned();
								v439 = (((v437 as f32)) * f32::from_bits(813694976u32));
								v440 = (cx.fp as u64).wrapping_add(21004);
								v441 = (((v440 as u64)) as *const i32).read_unaligned();
								v443 = (((v441 as f32)) * f32::from_bits(813694976u32));
								v444 = (v439 + v443);
								v445 = v435.wrapping_mul(2u32);
								v448 = v17.wrapping_add((((v445 as u64)).wrapping_mul(4u64)));
								(((v448 as u64)) as *mut f32).write_unaligned(((v439 / v444)));
								v454 = v17.wrapping_add((((v445.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v454 as u64)) as *mut f32).write_unaligned(((v443 / v444)));
								v457 = (((v243 as u64)) as *const u32).read_unaligned();
								v461 = v16.wrapping_add((((v457 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
								(((v461 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v218, v219, v220, v221, v222) = (v170, v241, v242, v318, v433);
								break 'b28;
							}
						} else {
							if ((v185 == 1u32)) {
								'b35: {
									v468 = (cx.fp as u64).wrapping_add(20992);
									v469 = (v179 as u64);
									v471 = v12.wrapping_add(v469.wrapping_mul(40u64));
									core::ptr::copy((v471 as u64) as *const u8, (v468 as u64) as *mut u8, 40);
									v474 = (((v27.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
									(((v183 as u64)) as *mut u8).write_unaligned(2u8);
									v476 = (cx.fp as u64).wrapping_add(22528);
									v478 = v14.wrapping_add(v469.wrapping_mul(4u64));
									core::ptr::copy((v478 as u64) as *const u8, (v476 as u64) as *mut u8, 4);
									v480 = v182.wrapping_add(1u32);
									if ((v480 < v158)) {
										v484 = (cx.fp as u64).wrapping_add(22530);
										v485 = (((v484 as u64)) as *const i16).read_unaligned();
										if ((((v485 as i32)) >= (0i64 as i32))) {
											v490 = (cx.fp as u64).wrapping_add(23296);
											v493 = v157.wrapping_add((((v480 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v493 as u64) as *const u8, (v490 as u64) as *mut u8, 8);
											v495 = (((v484 as u64)) as *const i16).read_unaligned();
											v496 = (v495 as u32);
											v497 = (cx.fp as u64).wrapping_add(23300);
											v498 = (((v497 as u64)) as *const u32).read_unaligned();
											if ((v496 < v498)) {
												'b61: {
													v506 = (((v490 as u64)) as *const u32).read_unaligned();
													v507 = (((v484 as u64)) as *const i16).read_unaligned();
													v509 = v506.wrapping_add(((v507 as u32)));
													v512 = v12.wrapping_add((((v509 as u64)).wrapping_mul(40u64)));
													v513 = (cx.fp as u64).wrapping_add(27648);
													core::ptr::copy((v512 as u64) as *const u8, (v513 as u64) as *mut u8, 40);
													v515 = (cx.fp as u64).wrapping_add(27680);
													v516 = (((v515 as u64)) as *const u32).read_unaligned();
													if ((v516 == 0u32)) {
														v540 = false;
														break 'b61;
													} else {
														v521 = (cx.fp as u64).wrapping_add(27652);
														v522 = (((v521 as u64)) as *const i16).read_unaligned();
														if ((((v522 as i32)) < (0i64 as i32))) {
															v540 = false;
															break 'b61;
														} else {
															v527 = (cx.fp as u64).wrapping_add(27654);
															v528 = (((v527 as u64)) as *const i16).read_unaligned();
															if ((((v528 as i32)) < (0i64 as i32))) {
																v540 = false;
																break 'b61;
															} else {
																v533 = (cx.fp as u64).wrapping_add(27664);
																v534 = (((v533 as u64)) as *const i32).read_unaligned();
																v535 = (cx.fp as u64).wrapping_add(27676);
																v536 = (((v535 as u64)) as *const i32).read_unaligned();
																if ((v534.wrapping_add(v536) == (0i64 as i32))) {
																	v540 = false;
																	break 'b61;
																} else {
																	v544 = (cx.fp as u64).wrapping_add(27656);
																	v545 = (((v544 as u64)) as *const i32).read_unaligned();
																	v546 = (cx.fp as u64).wrapping_add(27668);
																	v547 = (((v546 as u64)) as *const i32).read_unaligned();
																	if ((v545.wrapping_add(v547) == (0i64 as i32))) {
																		v540 = false;
																		break 'b61;
																	} else {
																		v552 = (cx.fp as u64).wrapping_add(27660);
																		v553 = (((v552 as u64)) as *const i32).read_unaligned();
																		v554 = (cx.fp as u64).wrapping_add(27672);
																		v555 = (((v554 as u64)) as *const i32).read_unaligned();
																		if ((v553.wrapping_add(v555) == (0i64 as i32))) {
																			v540 = false;
																			break 'b61;
																		} else {
																			v540 = true;
																			break 'b61;
																		}
																	}
																}
															}
														}
													}
												}
												v541 = (v540 as u8);
												(v502, v503) = (v541, v509);
												break 'b35;
											} else {
												(v502, v503) = (0u8, 0u32);
												break 'b35;
											}
										} else {
											(v502, v503) = (0u8, 0u32);
											break 'b35;
										}
									} else {
										(v502, v503) = (0u8, 0u32);
										break 'b35;
									}
								}
								if ((v502 != 0)) {
									v561 = (v170 as u64);
									v562 = v561.wrapping_mul(4u64);
									(((v26.wrapping_add(v562) as u64)) as *mut u32).write_unaligned(v503);
									(((v27.wrapping_add(v562) as u64)) as *mut u32).write_unaligned(0u32);
									v567 = v28.wrapping_add(v561);
									(((v567 as u64)) as *mut u8).write_unaligned(((v480 as u8)));
									(((v29.wrapping_add(v561) as u64)) as *mut u8).write_unaligned(0u8);
									v572 = v170.wrapping_add(1u32);
									(v218, v219, v220, v221, v222) = (v572, v171, v172, v173, v174);
									break 'b28;
								} else {
									v574 = v174.wrapping_add(1u32);
									v575 = (((v107 as u64)) as *const u32).read_unaligned();
									v576 = v575.wrapping_add(v174);
									v577 = (cx.fp as u64).wrapping_add(23808);
									v578 = (cx.fp as u64).wrapping_add(21012);
									v579 = (((v578 as u64)) as *const i32).read_unaligned();
									(((v577 as u64)) as *mut f32).write_unaligned(((((v579 as f32)) * f32::from_bits(813694976u32))));
									v583 = (cx.fp as u64).wrapping_add(24064);
									v584 = (cx.fp as u64).wrapping_add(21016);
									v585 = (((v584 as u64)) as *const i32).read_unaligned();
									(((v583 as u64)) as *mut f32).write_unaligned(((((v585 as f32)) * f32::from_bits(813694976u32))));
									v589 = (((v577 as u64)) as *const f32).read_unaligned();
									v590 = (((v583 as u64)) as *const f32).read_unaligned();
									v591 = (v589 + v590);
									v592 = v576.wrapping_mul(2u32);
									v595 = v17.wrapping_add((((v592 as u64)).wrapping_mul(4u64)));
									v596 = (((v577 as u64)) as *const f32).read_unaligned();
									(((v595 as u64)) as *mut f32).write_unaligned(((v596 / v591)));
									v602 = v17.wrapping_add((((v592.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									v603 = (((v583 as u64)) as *const f32).read_unaligned();
									(((v602 as u64)) as *mut f32).write_unaligned(((v603 / v591)));
									v609 = v16.wrapping_add((((v474 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v609 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v218, v219, v220, v221, v222) = (v170, v171, v172, v173, v574);
									break 'b28;
								}
							} else {
								(v218, v219, v220, v221, v222) = (v175, v171, v172, v173, v174);
								break 'b28;
							}
						}
					}
					'b49: {
						v223 = any(&v6);
						if v223 {
							if ((v218 > 0u32)) {
								(v170, v171, v172, v173, v174) = (v218, v219, v220, v221, v222);
								continue 'l16;
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					(((v87.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v221);
					return;
				}
			}
		}
	}
}

/// `rootWeightsBatchKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14239a2aa41a0b4f(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i552636ae99be5e75(cx, k, st),
		1 => i86f800a600c23d86(cx, k, st),
		_ => 4294967295,
	}
}

/// `predictValuesForestKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i178ff2313f9421c7(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => if730fceaa96b20ba(cx, st),
		1 => i7d1422d4169b9b1f(cx, st),
		_ => 4294967295,
	}
}

/// `clearBucketsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19430c3e2a8bb75f(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v62: R<1>;
	let mut v63: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v89: u32;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: u32;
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
		v25 = (((v1 as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v29 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = (v10 != 0);
		if v32 {
			v34 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v38 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v34 >= v38)) {
				return 4294967295;
			} else {
				v43 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v48 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v43 >= v48)) {
					return 4294967295;
				} else {
					v52 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v57 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v52 >= v57)) {
						return 4294967295;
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
		v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v63 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v32 {
			v69 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v70 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v71 = v69.wrapping_mul(v70);
			v75 = v71;
			break 'b12;
		} else {
			v73 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v75 = v73;
			break 'b12;
		}
	}
	v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v76 >= v25)) {
		return 4294967295;
	} else {
		v80 = (v76 as u64);
		v81 = v80.wrapping_mul(28u64);
		v82 = v3.wrapping_add(v81);
		v84 = (((v82.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v84 != 0u32)) {
			return 4294967295;
		} else {
			v89 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v89 == 0u32)) {
				return 4294967295;
			} else {
				'b21: {
					v93 = (v63 == 0u32);
					if v93 {
						v95 = ceq_r(v62, splat(0u32 as u32));
						v98 = v95;
						break 'b21;
					} else {
						v98 = splat(if v93 { u32::MAX } else { 0 });
						break 'b21;
					}
				}
				'b24: {
					v99 = v98;
					v100 = any(&v99);
					if v100 {
						(((v9.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v109 = (((v5.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v109 == 0u32)) {
					return 4294967295;
				} else {
					v115 = (((v2.wrapping_add(v81).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v116 = (cx.fp as u64).wrapping_add(12032);
					core::ptr::write_bytes((v116 as u64) as *mut u8, 0, 12);
					core::ptr::write_bytes((v116 as u64) as *mut u8, 0, 8);
					(((v116 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v120 = (cx.fp as u64).wrapping_add(12036);
					(((v120 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v122 = (cx.fp as u64).wrapping_add(12040);
					(((v122 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v124 = v76.wrapping_mul(v29);
					v128 = v6.wrapping_add((((v124.wrapping_mul(v27) as u64)).wrapping_mul(12u64)));
					v129 = (v124 as u64);
					v131 = v7.wrapping_add(v129.wrapping_mul(12u64));
					v135 = v8.wrapping_add((((v124.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
					v137 = v4.wrapping_add(v129.wrapping_mul(2u64));
					v138 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v139 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v138.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v141 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v138, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
					if ((v63 < v109)) {
						v144 = v63;
						(st.add(368) as *mut u32).write_unaligned(v31);
						(st.add(384) as *mut u32).write_unaligned(v75);
						(st.add(400) as *mut u32).write_unaligned(v109);
						(st.add(416) as *mut u32).write_unaligned(v115);
						(st.add(432) as *mut u64).write_unaligned(v116);
						(st.add(448) as *mut u64).write_unaligned(v128);
						(st.add(464) as *mut u64).write_unaligned(v131);
						(st.add(480) as *mut u64).write_unaligned(v135);
						(st.add(496) as *mut u64).write_unaligned(v137);
						(st.add(512) as *mut R<1>).write_unaligned(v139);
						(st.add(544) as *mut R<1>).write_unaligned(v141);
						(st.add(576) as *mut u32).write_unaligned(v144);
						return 1;
					} else {
						return 4294967295;
					}
				}
			}
		}
	}
}

