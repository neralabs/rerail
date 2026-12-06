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
pub(super) unsafe fn i2bc613b520d86082(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
					v208 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v179, 8);
					{ let i = words1(iota(0)); stj_u32(v179, v205, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v211 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v179, splat(v147 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v218 = v21.wrapping_add((((v63.wrapping_add(v106).wrapping_mul(v65).wrapping_add(v118) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v179) & 7] as *const u8, (v218 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v191 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v192 = fla((fp as u64).wrapping_add(27648), 8);
				st64n((fp as u64).wrapping_add(27648) as u64, splat64(v18.wrapping_add((((v191 as u64)).wrapping_mul(40u64))) as u64));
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
									v261 = fla((fp as u64).wrapping_add(30208), 4);
									v262 = f32::from_bits(2139095040u32 as u32);
									{ let v = splat(v262.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v233, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v264 = ((-1i64 as i32) as i16);
									v265 = fla((fp as u64).wrapping_add(30976), 12);
									zrob((fp as u64).wrapping_add(30976), &v233, 12);
									zro(at((fp as u64).wrapping_add(30976), iota(0), 12), &v233, 8);
									{ let i = words1(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30976)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v269 = fla((fp as u64).wrapping_add(30980), 12);
									{ let i = words1(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30980)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v271 = fla((fp as u64).wrapping_add(30984), 12);
									{ let i = words1(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30984)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v273 = fla((fp as u64).wrapping_add(31488), 12);
									zrob((fp as u64).wrapping_add(31488), &v233, 12);
									zro(at((fp as u64).wrapping_add(31488), iota(0), 12), &v233, 8);
									{ let i = words1(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31488)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v277 = fla((fp as u64).wrapping_add(31492), 12);
									{ let i = words1(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31492)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v279 = fla((fp as u64).wrapping_add(31496), 12);
									{ let i = words1(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31496)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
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
														v309 = fla((fp as u64).wrapping_add(32768), 4);
														v310 = lda_u32(v301, v308);
														{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = v310; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v308.0[r], v.0[r], o)); } }
														v312 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
														v313 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
														v315 = ({ let w0 = words1(v312); let w1 = words1(v313); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v316 = and_r(v308, v315);
														v317 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
														{ let v = v317; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v316, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
												cpy(at((fp as u64).wrapping_add(30976), iota(0), 12), l64(add64(v352, splat64(8u64 as u64))), &v340, 12);
												cpy(at((fp as u64).wrapping_add(31488), iota(0), 12), l64(add64(v352, splat64(20u64 as u64))), &v340, 12);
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
												v385 = fla((fp as u64).wrapping_add(32768), 4);
												{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v382.0[r], v.0[r], o)); } }
												if v383 {
													v415 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
													v416 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v382) as u64 * 4)) as *const u32).read_unaligned();
													if ((v416 < v69)) {
														(v391, v392, v393) = (v382, splat(0u32 as u32), v39);
														'l112: loop {
															v394 = v106.wrapping_mul(v69);
															v395 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
															v396 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v391) as u64 * 4)) as *const u32).read_unaligned();
															v401 = (((base_on(&v391, (v12.wrapping_add((((v394.wrapping_add(v396) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v404 = ceq_r(splat(v401 as u32), v288);
															v405 = and_r(v391, v404);
															v406 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
															v407 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v405) as u64 * 4)) as *const u32).read_unaligned();
															v408 = bsl_r(v405, splat(v407 as u32), v392);
															v409 = orr_r(v393, v405);
															v410 = bic_r(v391, v409);
															v411 = any(&v410);
															if v411 {
																v422 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
																{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = add_r(v422, splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v410.0[r], v.0[r], o)); } }
																if v411 {
																	v427 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
																	v428 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v410) as u64 * 4)) as *const u32).read_unaligned();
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
										v469 = ld64n((fp as u64).wrapping_add(27648) as u64);
										v472 = add64(v469, mul64(cat_w(v230, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										v473 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
										sta_u32(v472, v233, v473);
										sta_u16(add64(v472, splat64(4u64 as u64)), v233, v289);
										sta_u16(add64(v472, splat64(6u64 as u64)), v233, v290);
										cpy(l64(add64(v472, splat64(8u64 as u64))), at((fp as u64).wrapping_add(30976), iota(0), 12), &v233, 12);
										cpy(l64(add64(v472, splat64(20u64 as u64))), at((fp as u64).wrapping_add(31488), iota(0), 12), &v233, 12);
										sta_u32(add64(v472, splat64(32u64 as u64)), v233, v260);
										sta_u32(add64(v472, splat64(36u64 as u64)), v233, v389);
										v487 = fla((fp as u64).wrapping_add(32768), 4);
										zrob((fp as u64).wrapping_add(32768), &v233, 4);
										{ let i = words1(iota(0)); stj_u16(v233, splat(v264 as i32 as u32), |j| (((fp as u64).wrapping_add(32768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v490 = fla((fp as u64).wrapping_add(32770), 4);
										{ let i = words1(iota(0)); stj_u16(v233, splat(v264 as i32 as u32), |j| (((fp as u64).wrapping_add(32770)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v493 = add_r(splat(v191 as u32), v230);
										cpy(at(0u64.wrapping_add((v20 as u64)), v493, 4), at((fp as u64).wrapping_add(32768), iota(0), 4), &v233, 4);
										v499 = ceq_r(v289, splat((-1i64 as i32) as u32));
										v500 = v499;
										v501 = bic_r(v233, v500);
										v502 = ld_u32(((fp as u64).wrapping_add(30976)) as *const u8, iota(0), 12);
										v503 = ceq_r(v502, splat((0i64 as i32) as u32));
										v504 = v503;
										v505 = bic_r(v501, v504);
										v506 = ld_u32(((fp as u64).wrapping_add(30980)) as *const u8, iota(0), 12);
										v508 = orr_r(v503, ceq_r(v506, splat((0i64 as i32) as u32)));
										v509 = v508;
										v510 = and_r(v501, v509);
										v511 = ld_u32(((fp as u64).wrapping_add(31488)) as *const u8, iota(0), 12);
										v512 = ceq_r(v511, splat((0i64 as i32) as u32));
										v513 = v512;
										v514 = bic_r(v510, v513);
										v515 = ld_u32(((fp as u64).wrapping_add(31492)) as *const u8, iota(0), 12);
										v519 = orr_r(v499, and_r(v508, orr_r(v512, ceq_r(v515, splat((0i64 as i32) as u32)))));
										v520 = bsl_r(v233, v519, splat(if false { u32::MAX } else { 0 }));
										if ((v227 == (0i64 as i32))) {
											v524 = bsl_r(v233, v260, v222);
											v525 = bsl_r(v233, v519, v223);
											v527 = ceq_r(v520, R([vdupq_n_u32(0); 1]));
											v528 = and_r(v233, v527);
											v529 = any(&v528);
											if v529 {
												v532 = ld_u32(((fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v533 = ld_u32(((fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v534 = { let w0 = words1(v532); let w1 = words1(v533); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v536 = bsl_r(v528, v534, v224);
												v537 = ld_u32(((fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v538 = ld_u32(((fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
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
									v551 = fla((fp as u64).wrapping_add(30208), 4);
									v552 = (v550.count_ones() as u32);
									{ let v = splat(v552 as u32); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(8 * r), v.0[r]); } }
									v554 = bits(&v549) as u32;
									v558 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v554 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
									v559 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
									v560 = (((fp as u64).wrapping_add(30208).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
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
														v703 = ld64n((fp as u64).wrapping_add(27648) as u64);
														v705 = add64(v703, mul64(v657, splat64(40u64 as u64)));
														v707 = lda_i16(add64(v705, splat64(4u64 as u64)), v662);
														v708 = fla((fp as u64).wrapping_add(32512), 12);
														cpy(at((fp as u64).wrapping_add(32512), iota(0), 12), l64(add64(v705, splat64(8u64 as u64))), &v662, 12);
														v711 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), l64(add64(v705, splat64(20u64 as u64))), &v662, 12);
														v715 = ceq_r(v707, splat((-1i64 as i32) as u32));
														v716 = v715;
														v717 = bic_r(v662, v716);
														v718 = ld_u32(((fp as u64).wrapping_add(32512)) as *const u8, iota(0), 12);
														v719 = ceq_r(v718, splat((0i64 as i32) as u32));
														v720 = v719;
														v721 = bic_r(v717, v720);
														v722 = fla((fp as u64).wrapping_add(32516), 12);
														v723 = ld_u32(((fp as u64).wrapping_add(32516)) as *const u8, iota(0), 12);
														v725 = orr_r(v719, ceq_r(v723, splat((0i64 as i32) as u32)));
														v726 = v725;
														v727 = and_r(v717, v726);
														v728 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v729 = ceq_r(v728, splat((0i64 as i32) as u32));
														v730 = v729;
														v731 = bic_r(v727, v730);
														v732 = fla((fp as u64).wrapping_add(33028), 12);
														v733 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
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
														v763 = fla((fp as u64).wrapping_add(32520), 12);
														v764 = ld_u32(((fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v765 = fla((fp as u64).wrapping_add(33032), 12);
														v766 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v767 = { let w0 = words1(v764); let w1 = words1(v766); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v769 = bsl_r(v741, v767, splat(0u32 as u32));
														v770 = ld_u32(((fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v771 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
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
											v680 = { let mut _a = v676.0[0]; for _r in 1..1 { _a = vaddq_u32(_a, v676.0[_r]); } vaddvq_u32(_a) };
											v681 = (v680 as i32);
											v683 = ceq_r(v677, R([vdupq_n_u32(0); 1]));
											v684 = bits(&v683) as u32;
											v685 = fla((fp as u64).wrapping_add(32768), 4);
											v686 = (v684.count_ones() as u32);
											{ let v: R<1> = splat(v686 as u32); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(32768)) as *mut u32).add(8 * r), v.0[r]); } }
											v688 = bits(&v683) as u32;
											v692 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v688 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v693 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
											v694 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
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
												v874 = fla((fp as u64).wrapping_add(34560), 4);
												zrob((fp as u64).wrapping_add(34560), &v683, 4);
												v876 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v683, v656), 8);
												{ let i = words1(iota(0)); stj_u16(v683, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v876.0[r])))))), |j| (((fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v879 = fla((fp as u64).wrapping_add(34562), 4);
												v880 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v683, v656), 8);
												{ let i = words1(iota(0)); stj_u16(v683, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v880.0[r])))))), |j| (((fp as u64).wrapping_add(34562)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v884 = add_r(splat(v191 as u32), v656);
												cpy(at(0u64.wrapping_add((v20 as u64)), v884, 4), at((fp as u64).wrapping_add(34560), iota(0), 4), &v683, 4);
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
							v667 = fla((fp as u64).wrapping_add(30208), 4);
							v668 = add_r(splat(v665 as u32), v177);
							{ let v = v668; for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(8 * r), v.0[r]); } }
							v892 = v9;
							'l135: loop {
								'b158: {
									v893 = any(&v892);
									if v893 {
										v899 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
										v901 = clt_r(v899, splat(v236 as u32));
										v902 = and_r(v892, v901);
										v903 = any(&v902);
										if v903 {
											v906 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
											v910 = ld_u16((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v902, v906), 2);
											v911 = cat_w(v910, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v910); stj_u8(v902, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words1(v910); stj_u32(v902, splat(0u32 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v903 {
												v919 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
												{ let v = add_r(v919, splat(8u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v902, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
								{ let v = splat(v896 as u32); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(8 * r), v.0[r]); } }
								(v924, v925) = (v9, v668);
								'l170: loop {
									v926 = any(&v924);
									if v926 {
										v928 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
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

/// `clearBucketsBatchKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fd3d6ad3619e2a7(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => if4f351f509355bfc(cx, k, st),
		1 => i949a123fb79d8a1b(cx, k, st),
		2 => i45e02baea50132eb(cx, k, st),
		3 => i4b87a5da4ec78fd7(cx, k, st),
		_ => 4294967295,
	}
}

/// `predictValuesForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32163395aaddb70c(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i77c05bd8e7920706(cx, k, st),
		1 => iac01281c05b81bcc(cx, k, st),
		_ => 4294967295,
	}
}

/// `predictForestKernel`'s region 1 (Split(647, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3322ea8c62ea805b(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v13: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v656: R<1>;
	let mut v661: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v670: u32;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v690: R<1>;
	let mut v695: R<1>;
	let mut v675: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v706: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v66 = (st.add(320) as *const u32).read_unaligned();
	v105 = (st.add(336) as *const u32).read_unaligned();
	v107 = (st.add(352) as *const R<1>).read_unaligned();
	v108 = (st.add(384) as *const R<1>).read_unaligned();
	v116 = (st.add(416) as *const R<1>).read_unaligned();
	v117 = (st.add(448) as *const R<1>).read_unaligned();
	v118 = (st.add(480) as *const R<1>).read_unaligned();
	v119 = (st.add(512) as *const bool).read_unaligned();
	v125 = (st.add(528) as *const R<1>).read_unaligned();
	v126 = (st.add(560) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v119 {
			v656 = mul_r(splat(2u32 as u32), v116);
			{ let i = words1(v656); stj_u32(v118, v125, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v661 = add_r(v656, splat(1u32 as u32));
			{ let i = words1(v661); stj_u32(v118, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v653 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v654 = any(&v653);
		if v654 {
			'b11: {
				if v654 {
					if ((0u32 < v66)) {
						(v670, v671, v672) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v675 = mul_r(splat(2u32 as u32), add_r(splat(v670.wrapping_mul(v105) as u32), v107));
							v679 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v675.0[r], v653.0[r])));
							v680 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v671.0[r], v679.0[r])));
							v681 = add_r(v675, splat(1u32 as u32));
							v685 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v681.0[r], v653.0[r])));
							v686 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v672.0[r], v685.0[r])));
							if v654 {
								v706 = v670.wrapping_add(1u32);
								if v654 {
									if ((v706 < v66)) {
										(v670, v671, v672) = (v706, v680, v686);
										continue 'l12;
									} else {
										(v688, v689) = (v680, v686);
										break 'b11;
									}
								} else {
									(v688, v689) = (v680, v686);
									break 'b11;
								}
							} else {
								(v688, v689) = (v680, v686);
								break 'b11;
							}
						}
					} else {
						(v688, v689) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v688, v689) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v690 = mul_r(splat(2u32 as u32), v116);
			{ let i = words1(v690); stj_u32(v653, v688, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v695 = add_r(v690, splat(1u32 as u32));
			{ let i = words1(v695); stj_u32(v653, v689, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e2b4ef2bee374bb(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v18 = (((v2 as u64)) as *const u32).read_unaligned();
		v20 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v22 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v24 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0)) {
			v29 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v33 = (((v8.wrapping_add((((v9 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v29 >= v33)) {
				return 4294967295;
			} else {
				v38 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v43 = (((v8.wrapping_add((((v9.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v38 >= v43)) {
					return 4294967295;
				} else {
					v47 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v52 = (((v8.wrapping_add((((v9.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 >= v52)) {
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
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v58 = iota(cx.lid0);
	v59 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	if ((v57 >= v18)) {
		return 4294967295;
	} else {
		v67 = v3.wrapping_add((((v57.wrapping_mul(v20.wrapping_add(1u32)) as u64)).wrapping_mul(4u64)));
		v71 = v4.wrapping_add((((v57.wrapping_mul(v22) as u64)).wrapping_mul(4u64)));
		v72 = v57.wrapping_mul(v26);
		v76 = v5.wrapping_add((((v72.wrapping_mul(v24) as u64)).wrapping_mul(12u64)));
		v79 = v6.wrapping_add((((v72 as u64)).wrapping_mul(12u64)));
		v81 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v85 = (((v67.wrapping_add((((v81 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v86 = add_r(splat(v85 as u32), v58);
		(v88, v89, v90, v91, v92) = (v1, v86, splat((0i64 as i32) as u32), splat((0i64 as i32) as u32), splat((0i64 as i32) as u32));
		'l12: loop {
			'b17: {
				v93 = any(&v88);
				if v93 {
					v106 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v108 = clt_r(v89, splat(v106 as u32));
					v109 = and_r(v88, v108);
					v110 = any(&v109);
					if v110 {
						v115 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
						v117 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v109, v89), 12);
						v119 = bsl_r(v109, add_r(v90, v117), v90);
						v121 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v109, v89), 12);
						v123 = bsl_r(v109, add_r(v91, v121), v91);
						v125 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v109, v89), 12);
						v127 = bsl_r(v109, add_r(v92, v125), v92);
						if v110 {
							v130 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v109, v130, v119, v123, v127);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v119, v123, v127);
							break 'b17;
						}
					} else {
						(v95, v96, v97) = (v90, v91, v92);
						break 'b17;
					}
				} else {
					(v95, v96, v97) = (v90, v91, v92);
					break 'b17;
				}
			}
			'b22: {
				v99 = cne_r(v95, splat((0i64 as i32) as u32));
				v100 = any(&v99);
				if v100 {
					{ let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words1(v95); let ys = [0; 8]; let b = bits(&v99); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v138 = cne_r(v96, splat((0i64 as i32) as u32));
				v139 = any(&v138);
				if v139 {
					{ let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words1(v96); let ys = [0; 8]; let b = bits(&v138); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v146 = cne_r(v97, splat((0i64 as i32) as u32));
				v147 = any(&v146);
				if v147 {
					{ let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words1(v97); let ys = [0; 8]; let b = bits(&v146); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(64) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `copyContinuationBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3efda532faed8a9f(cx: Cx, k: R<1>) {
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
	let mut v10: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	'b5: {
		v0 = k;
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u32).read_unaligned();
		v21 = (((v1 as u64)) as *const u32).read_unaligned();
		v23 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v30 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v34 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v30 >= v34)) {
				return;
			} else {
				v39 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v44 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 >= v44)) {
					return;
				} else {
					v48 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v53 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 >= v53)) {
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
	v58 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v59 >= v21)) {
		return;
	} else {
		v65 = v2.wrapping_add((((v59 as u64)).wrapping_mul(28u64)));
		v67 = (((v65.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v67 == 0u32)) {
			return;
		} else {
			'b18: {
				v72 = (((v65.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v72 != 1u32)) {
					v75 = (((v65 as u64)) as *const u32).read_unaligned();
					if ((v75 >= v27)) {
						return;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			'b21: {
				v82 = clt_r(v58, splat(v23 as u32));
				v83 = and_r(v0, v82);
				v84 = any(&v83);
				if v84 {
					v87 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
					v89 = mul64(cat_w(v87, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
					v90 = add64(splat64(v6 as u64), v89);
					cpy(at(0u64.wrapping_add((v6 as u64)), v87, 2), at(0u64.wrapping_add((v3 as u64)), v87, 2), &v83, 2);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			v96 = clt_r(v58, splat(v67 as u32));
			v97 = and_r(v0, v96);
			v98 = any(&v97);
			if v98 {
				v101 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 1]));
				v103 = mul64(v102, splat64(12u64 as u64));
				v104 = add64(splat64(v7 as u64), v103);
				cpy(at(0u64.wrapping_add((v7 as u64)), v101, 12), at(0u64.wrapping_add((v4 as u64)), v101, 12), &v97, 12);
				v107 = mul64(v102, splat64(4u64 as u64));
				v108 = add64(splat64(v8 as u64), v107);
				cpy(at(0u64.wrapping_add((v8 as u64)), v101, 4), at(0u64.wrapping_add((v5 as u64)), v101, 4), &v97, 4);
				return;
			} else {
				return;
			}
		}
	}
}

/// `clearBucketsBatchKernel`'s region 2 (Split(190, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45e02baea50132eb(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v31: u32;
	let mut v75: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: u32;
	let mut v173: R<2>;
	let mut v177: R<1>;
	let mut v62: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v199: R<1>;
	let mut v203: bool;
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v0 = (st.add(16) as *const R<1>).read_unaligned();
	v31 = (st.add(48) as *const u32).read_unaligned();
	v75 = (st.add(64) as *const u32).read_unaligned();
	v110 = (st.add(80) as *const u32).read_unaligned();
	v116 = (st.add(96) as *const u32).read_unaligned();
	v117 = (st.add(112) as *const u64).read_unaligned();
	v129 = (st.add(128) as *const u64).read_unaligned();
	v132 = (st.add(144) as *const u64).read_unaligned();
	v136 = (st.add(160) as *const u64).read_unaligned();
	v138 = (st.add(176) as *const u64).read_unaligned();
	v140 = (st.add(192) as *const R<1>).read_unaligned();
	v142 = (st.add(224) as *const R<1>).read_unaligned();
	v145 = (st.add(256) as *const u32).read_unaligned();
	v173 = (st.add(272) as *const R<2>).read_unaligned();
	v177 = (st.add(336) as *const R<1>).read_unaligned();
	'b3: {
		v194 = and_r(v177, ceq_r(and_r(v62, splat(31u32 as u32)), splat(0u32 as u32)));
		v195 = and_r(v0, v194);
		v196 = any(&v195);
		if v196 {
			{ let a = l64(v173); let xs = words1(mvn_r(v142)); let ys = [0; 8]; let b = bits(&v195); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_and((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	(st.add(16) as *mut R<1>).write_unaligned(v0);
	(st.add(48) as *mut u32).write_unaligned(v31);
	(st.add(64) as *mut u32).write_unaligned(v75);
	(st.add(80) as *mut u32).write_unaligned(v110);
	(st.add(96) as *mut u32).write_unaligned(v116);
	(st.add(112) as *mut u64).write_unaligned(v117);
	(st.add(128) as *mut u64).write_unaligned(v129);
	(st.add(144) as *mut u64).write_unaligned(v132);
	(st.add(160) as *mut u64).write_unaligned(v136);
	(st.add(176) as *mut u64).write_unaligned(v138);
	(st.add(192) as *mut R<1>).write_unaligned(v140);
	(st.add(224) as *mut R<1>).write_unaligned(v142);
	(st.add(256) as *mut u32).write_unaligned(v145);
	return 3;
}

/// `clearBucketsBatchKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46f7d9ba1693f644(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i54446350ae3143e3(cx, st),
		1 => i697235787eb4bddd(cx, st),
		2 => if6af572ab30a0b25(cx, st),
		3 => i8878552ee4a9d6f1(cx, st),
		_ => 4294967295,
	}
}

/// `decompressRowsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i479e8fadb0465802(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v7: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v27: f32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v34: u32;
	let mut v36: u16;
	let mut v38: u16;
	let mut v40: u32;
	let mut v42: i32;
	let mut v44: f32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v49: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v63: u32;
	let mut v77: R<1>;
	let mut v67: u32;
	let mut v72: u32;
	let mut v82: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v86: u32;
	let mut v89: i32;
	let mut v91: i32;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v97: u32;
	let mut v100: u64;
	let mut v108: u64;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v106: u64;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v115: u32;
	let mut v122: u32;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v126: u32;
	let mut v129: u32;
	let mut v136: u32;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v164: i64;
	let mut v165: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v197: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v215: R<2>;
	let mut v213: R<2>;
	let mut v217: R<1>;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v225: u64;
	let mut v226: i32;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v247: R<2>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v263: R<1>;
	let mut v278: R<1>;
	let mut v284: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v267: u64;
	let mut v271: R<1>;
	let mut v273: f32;
	let mut v285: R<1>;
	let mut v288: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v299: R<2>;
	let mut v303: R<1>;
	'b5: {
		v7 = k;
		v8 = (*cx.argv.add(0) as u64);
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u32).read_unaligned();
		v27 = 0.0f32;
		v32 = 0u32;
		v33 = false;
		v34 = (((v8 as u64)) as *const u32).read_unaligned();
		v36 = (((v8.wrapping_add(4u64) as u64)) as *const u16).read_unaligned();
		v38 = (((v8.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
		v40 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v8.wrapping_add(12u64) as u64)) as *const i32).read_unaligned();
		v44 = (((v8.wrapping_add(16u64) as u64)) as *const f32).read_unaligned();
		v46 = (((v8.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v47 = (v13 != 0);
		if v47 {
			v49 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v53 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v49 >= v53)) {
				return;
			} else {
				v58 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v63 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v58 >= v63)) {
					return;
				} else {
					v67 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v72 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v67 >= v72)) {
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
		v77 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v47 {
			v82 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v84 = v82.wrapping_mul(v83);
			v88 = v84;
			break 'b12;
		} else {
			v86 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v88 = v86;
			break 'b12;
		}
	}
	'b15: {
		v89 = (v36 as i32);
		v91 = v89.wrapping_add(((v38 as i32)));
		v93 = (v91.wrapping_add((1i64 as i32)) as u32);
		v94 = fla((fp as u64).wrapping_add(12288), 4);
		{ let v = splat(v93 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v7, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v96 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
		v97 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v97 >= 64u32)) {
			v100 = ((-1i64 as i32) as u64);
			v108 = v100;
			break 'b15;
		} else {
			v102 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
			v103 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v106 = 1u64.wrapping_shl(((v103 as u64)) as u32).wrapping_sub(1u64);
			v108 = v106;
			break 'b15;
		}
	}
	'b18: {
		v109 = (v38 as u32);
		{ let v = splat(v109 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v7, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v111 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
		v112 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v122 = v115;
			break 'b18;
		} else {
			v117 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
			v118 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v120 = 1u32.wrapping_shl(v118 as u32).wrapping_sub(1u32);
			v122 = v120;
			break 'b18;
		}
	}
	'b21: {
		{ let v = splat(((v36 as u32)) as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v7, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v125 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
		v126 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v126 >= 32u32)) {
			v129 = ((-1i64 as i32) as u32);
			v136 = v129;
			break 'b21;
		} else {
			v131 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
			v132 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v134 = 1u32.wrapping_shl(v132 as u32).wrapping_sub(1u32);
			v136 = v134;
			break 'b21;
		}
	}
	v138 = 1u64.wrapping_shl(((v91 as u64)) as u32);
	(v140, v141, v142, v143, v144, v145, v146, v147) = (v7, v77, splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }), splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }));
	'l22: loop {
		v148 = any(&v140);
		if v148 {
			v151 = clt_r(v141, splat(v40 as u32));
			v152 = and_r(v140, v151);
			v153 = any(&v152);
			if v153 {
				'b29: {
					{ let v = v141; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v157 = fla((fp as u64).wrapping_add(12800), 4);
					{ let v = splat(v34 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v159 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
					v160 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r))));
					v161 = (((fp as u64).wrapping_add(12800).wrapping_add(first(&v152) as u64 * 4)) as *const u32).read_unaligned();
					v162 = fla((fp as u64).wrapping_add(17920), 4);
					{ let v = v159; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v164 = (v93 as i64);
					v165 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(8 * r))));
					v167 = mul64(splat64(v164 as u64), cat_w(v165, R([vdupq_n_u32(0); 1])));
					v169 = lo::<1, 2>(sar64(v167, ((6i64 as i64) as u32) % 64));
					v173 = lo::<1, 2>(sub64(v167, cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1]))));
					v175 = cge_r(v169, splat(v161 as u32));
					v176 = and_r(v152, v175);
					v177 = bic_r(v152, v176);
					v178 = any(&v177);
					if v178 {
						v182 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v173));
						v183 = sub_r(splat(v93 as u32), v182);
						v187 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v177, v169), 8);
						v189 = shrv64(v187, and_r(lo::<1, 2>(cat_w(v173, R([vdupq_n_u32(0); 1]))), splat(63)));
						v191 = cgt_r(v183, splat(0u32 as u32));
						v192 = and_r(v177, v191);
						v193 = add_r(v169, splat(1u32 as u32));
						v197 = ld_u64(base_on(&v192, 0u64.wrapping_add((v9 as u64))), ix_on(v192, v193), 8);
						v203 = bsl_w(v177, and_r(bsl_w(v192, orr_r(v189, shlv64(v197, and_r(lo::<1, 2>(cat_w(v182, R([vdupq_n_u32(0); 1]))), splat(63)))), v189), splat64(v108 as u64)), splat64(0u64 as u64));
						v206 = v203;
						break 'b29;
					} else {
						v206 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v109 == 0u32)) {
						v209 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
						v210 = cat_w(v209, R([vdupq_n_u32(0); 1]));
						v215 = v210;
						break 'b32;
					} else {
						v213 = and_r(v206, splat64(((v122 as u64)) as u64));
						v215 = v213;
						break 'b32;
					}
				}
				'b35: {
					v217 = bsl_r(v152, (lo::<1, 2>(v215)), v142);
					v218 = (v38 as u64);
					v219 = shr64(v206, (v218 as u32) % 64);
					v222 = lo::<1, 2>(and_r(v219, splat64(((v136 as u64)) as u64)));
					v223 = (v42 as u32);
					{ let v = splat(v44.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v225 = (v10 as u64);
					v226 = (v223 as i32);
					if ((v226 == (0i64 as i32))) {
						v229 = { let w0 = words1(v222); regs1(core::array::from_fn(|j| (((w0[j] as u32)) as f32).to_bits())) };
						v230 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(8 * r))));
						v231 = R(core::array::from_fn::<_, 1, _>(|r| vfmulq_f32_bits(v229.0[r], v230.0[r])));
						v235 = v231;
						break 'b35;
					} else {
						if ((v226 == (2i64 as i32))) {
							v263 = v222;
							v235 = v263;
							break 'b35;
						} else {
							if ((v226 == (1i64 as i32))) {
								v267 = (v225 as u64);
								v271 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v267 as u64))) as *const u32, v222.0[r], v152.0[r])));
								v235 = v271;
								break 'b35;
							} else {
								v273 = f32::from_bits(2139095040u32 as u32);
								v235 = splat(v273.to_bits());
								break 'b35;
							}
						}
					}
				}
				'b42: {
					v236 = bsl_r(v152, v235, v143);
					v239 = bsl_r(v152, ne64(and_r(v206, splat64(v138 as u64)), splat64(0u64 as u64)), v144);
					v240 = fla((fp as u64).wrapping_add(16896), 4);
					{ let v = v217; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					{ let v = v236; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					{ let v = and_r(v239, splat(1)); stj_u8(v152, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v247 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v152, 12);
					v250 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r))));
					v252 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r))));
					v254 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
					v255 = bsl_r(v152, v250, v145);
					v256 = bsl_r(v152, v252, v146);
					v257 = bsl_r(v152, v254, v147);
					if ((v46 != 0u32)) {
						v278 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v11 as u64))) as *const u32, v255.0[r], v152.0[r])));
						v284 = v278;
						break 'b42;
					} else {
						v280 = v257;
						v281 = bic_r(v152, v280);
						v282 = bsl_r(v281, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(1065353216u32).to_bits()));
						v284 = v282;
						break 'b42;
					}
				}
				v285 = mul_r(splat(2u32 as u32), v141);
				v288 = add64(splat64(v12 as u64), mul64(cat_w(v285, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let v = ({ let w0 = words1(v256); regs1(core::array::from_fn(|j| (-(f32::from_bits(w0[j] as u32))).to_bits())) }); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				{ let v = v256; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v292 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
				v293 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r))));
				v294 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v292.0[r], v284.0[r], v293.0[r])));
				{ let i = words1(v285); stj_u32(v152, v294, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v296 = add_r(v285, splat(1u32 as u32));
				v299 = add64(splat64(v12 as u64), mul64(cat_w(v296, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v296); stj_u32(v152, R(core::array::from_fn::<_, 1, _>(|r| vfmulq_f32_bits(v256.0[r], v284.0[r]))), |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if v153 {
					v303 = add_r(v141, splat(v88 as u32));
					(v140, v141, v142, v143, v144, v145, v146, v147) = (v152, v303, v217, v236, v239, v255, v256, v257);
					continue 'l22;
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
}

