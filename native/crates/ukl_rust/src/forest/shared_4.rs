//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `bestSplitAndAssignBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i5856ce4b56c635e7(cx: Cx, k: R<2>) {
	let mut v9: R<2>;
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
	let mut v39: R<2>;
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
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v96: u32;
	let mut v101: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v122: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: bool;
	let mut v146: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v147: u16;
	let mut v148: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: u16;
	let mut v160: u16;
	let mut v161: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v194: u32;
	let mut v195: R<4>;
	let mut v200: i32;
	let mut v201: bool;
	let mut v208: R<2>;
	let mut v211: R<4>;
	let mut v214: R<4>;
	let mut v221: u64;
	let mut v224: u16;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: u32;
	let mut v240: u32;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v230: i32;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v604: u32;
	let mut v264: R<2>;
	let mut v262: R<2>;
	let mut v256: bool;
	let mut v610: u32;
	let mut v265: R<4>;
	let mut v266: f32;
	let mut v268: i16;
	let mut v269: R<4>;
	let mut v273: R<4>;
	let mut v275: R<4>;
	let mut v277: R<4>;
	let mut v281: R<4>;
	let mut v283: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v550: u32;
	let mut v612: u32;
	let mut v615: u32;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: u32;
	let mut v555: R<4>;
	let mut v556: u32;
	let mut v558: u32;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: u32;
	let mut v622: u32;
	let mut v620: u32;
	let mut v616: u32;
	let mut v328: u32;
	let mut v326: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v594: u16;
	let mut v623: u32;
	let mut v625: bool;
	let mut v296: u32;
	let mut v297: R<2>;
	let mut v369: bool;
	let mut v575: R<4>;
	let mut v578: u32;
	let mut v579: R<2>;
	let mut v572: u32;
	let mut v633: bool;
	let mut v628: u32;
	let mut v630: u32;
	let mut v631: bool;
	let mut v302: R<4>;
	let mut v305: R<4>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v586: bool;
	let mut v634: bool;
	let mut v334: u32;
	let mut v352: R<4>;
	let mut v356: R<4>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v382: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v389: R<4>;
	let mut v393: R<2>;
	let mut v646: u64;
	let mut v419: R<2>;
	let mut v420: u32;
	let mut v417: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v473: R<4>;
	let mut v476: R<4>;
	let mut v477: R<2>;
	let mut v491: R<4>;
	let mut v494: R<4>;
	let mut v497: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v657: u32;
	let mut v398: u32;
	let mut v399: R<2>;
	let mut v400: u32;
	let mut v405: u32;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: u32;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v445: R<2>;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v452: R<4>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: bool;
	let mut v660: u16;
	let mut v661: u32;
	let mut v662: u32;
	let mut v678: u32;
	let mut v679: u32;
	let mut v426: R<2>;
	let mut v455: u32;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v544: R<2>;
	let mut v663: i32;
	let mut v668: R<2>;
	let mut v669: R<4>;
	let mut v671: R<4>;
	let mut v672: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: bool;
	let mut v680: R<4>;
	let mut v681: R<2>;
	let mut v911: R<2>;
	let mut v972: u64;
	let mut v431: R<2>;
	let mut v432: u32;
	let mut v457: u64;
	let mut v458: R<4>;
	let mut v460: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v912: bool;
	let mut v978: u32;
	let mut v976: u32;
	let mut v465: u32;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: bool;
	let mut v717: R<4>;
	let mut v719: R<4>;
	let mut v721: R<2>;
	let mut v722: R<4>;
	let mut v725: R<4>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<4>;
	let mut v737: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<4>;
	let mut v747: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: bool;
	let mut v693: u32;
	let mut v694: i32;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: u32;
	let mut v699: R<4>;
	let mut v700: u32;
	let mut v702: u32;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: u32;
	let mut v709: bool;
	let mut v918: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v790: u32;
	let mut v791: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v797: R<4>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v803: R<2>;
	let mut v804: R<4>;
	let mut v805: R<2>;
	let mut v809: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: bool;
	let mut v925: R<2>;
	let mut v929: R<2>;
	let mut v930: R<4>;
	let mut v915: u32;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v989: R<2>;
	let mut v991: R<2>;
	let mut v993: R<2>;
	let mut v995: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v772: bool;
	let mut v823: R<4>;
	let mut v818: u32;
	let mut v819: u32;
	let mut v820: bool;
	let mut v938: R<2>;
	let mut v945: bool;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<4>;
	let mut v778: R<2>;
	let mut v779: R<4>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v787: R<2>;
	let mut v832: bool;
	let mut v902: u16;
	let mut v947: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: bool;
	let mut v835: R<4>;
	let mut v954: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: bool;
	let mut v961: R<2>;
	let mut v847: R<4>;
	let mut v852: bool;
	let mut v860: R<2>;
	let mut v863: R<4>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: u32;
	let mut v868: R<2>;
	let mut v871: R<2>;
	let mut v876: R<4>;
	let mut v877: R<2>;
	let mut v880: R<4>;
	let mut v885: R<4>;
	let mut v887: R<2>;
	let mut v890: R<4>;
	let mut v891: R<2>;
	let mut v895: R<2>;
	'b5: {
		v9 = k;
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
		v39 = R([vdupq_n_u32(0); 2]);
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
					v129 = and_r(v9, v128);
					v130 = any(&v129);
					if v130 {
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
			v133 = (v118 == 0u32);
			if v133 {
				v146 = 1u32;
				break 'b21;
			} else {
				v142 = (((v115.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v144 = (((v142 as u16)) as u32);
				v146 = v144;
				break 'b21;
			}
		}
		v147 = (v146 as u16);
		v148 = (v147 as u32);
		if ((v148 == 0u32)) {
			v153 = ceq_r(v108, splat(0u32 as u32));
			v154 = and_r(v9, v153);
			v155 = any(&v154);
			if v155 {
				(((v27.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v158 = (((v114.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v160 = (((v114.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v161 = v106.wrapping_mul(v71);
				v165 = v15.wrapping_add((((v161.wrapping_mul(v67) as u64)).wrapping_mul(32u64)));
				v166 = (v161 as u64);
				v168 = v17.wrapping_add(v166.wrapping_mul(4u64));
				v170 = v22.wrapping_add(v166.wrapping_mul(8u64));
				v171 = v23.wrapping_add(v166);
				v175 = v24.wrapping_add((((v106.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v176 = v166.wrapping_mul(2u64);
				v177 = v25.wrapping_add(v176);
				v178 = v26.wrapping_add(v176);
				v179 = v108;
				v181 = ceq_r(v179, splat(0u32 as u32));
				v182 = and_r(v9, v181);
				v183 = any(&v182);
				if v183 {
					'b31: {
						if v133 {
							(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v208 = { let b = bits(&v182); let x = (v148 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					(((v40.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words2(v208)[last(&v182)] as u32));
					v211 = fla((cx.fp as u64).wrapping_add(27648), 8);
					zrob((cx.fp as u64).wrapping_add(27648), &v182, 8);
					{ let i = words2(iota(0)); stj_u32(v182, v208, |j| (((cx.fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v214 = fla((cx.fp as u64).wrapping_add(27652), 8);
					{ let i = words2(iota(0)); stj_u32(v182, splat(v148 as u32), |j| (((cx.fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v221 = v21.wrapping_add((((v63.wrapping_add(v106).wrapping_mul(v65).wrapping_add(v118) as u64)).wrapping_mul(8u64)));
					{ let f = at((cx.fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v182) & 7] as *const u8, (v221 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v194 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v195 = fla((cx.fp as u64).wrapping_add(27648), 8);
				{ let o = ld64n((cx.fp as u64).wrapping_add(27648) as u64); st64n((cx.fp as u64).wrapping_add(27648) as u64, bsl_w(v9, splat64(v18.wrapping_add((((v194 as u64)).wrapping_mul(40u64))) as u64), o)); }
				v200 = (v147 as i32);
				v201 = ((0i64 as i32) < v200);
				if v201 {
					(v224, v225, v226, v227, v228, v229) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v230 = (v224 as i32);
							v233 = and_r(add_r(splat(v230 as u32), v108), splat(0xffff));
							v234 = v233;
							v236 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v234.0[r]), vreinterpretq_s32_u32(splat(v200 as u32).0[r]))));
							v237 = and_r(v9, v236);
							v238 = any(&v237);
							if v238 {
								'b45: {
									if v133 {
										v264 = splat(1u32 as u32);
										break 'b45;
									} else {
										v262 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v237, v233), 4);
										v264 = v262;
										break 'b45;
									}
								}
								'b61: {
									v265 = fla((cx.fp as u64).wrapping_add(30208), 4);
									v266 = f32::from_bits(2139095040u32 as u32);
									{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<2> = splat(v266.to_bits()); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v237.0[r], v.0[r], o)); } }
									v268 = ((-1i64 as i32) as i16);
									v269 = fla((cx.fp as u64).wrapping_add(30976), 12);
									zrob((cx.fp as u64).wrapping_add(30976), &v237, 12);
									zro(at((cx.fp as u64).wrapping_add(30976), iota(0), 12), &v237, 8);
									{ let i = words2(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30976)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v273 = fla((cx.fp as u64).wrapping_add(30980), 12);
									{ let i = words2(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30980)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v275 = fla((cx.fp as u64).wrapping_add(30984), 12);
									{ let i = words2(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30984)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v277 = fla((cx.fp as u64).wrapping_add(31488), 12);
									zrob((cx.fp as u64).wrapping_add(31488), &v237, 12);
									zro(at((cx.fp as u64).wrapping_add(31488), iota(0), 12), &v237, 8);
									{ let i = words2(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(31488)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v281 = fla((cx.fp as u64).wrapping_add(31492), 12);
									{ let i = words2(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(31492)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v283 = fla((cx.fp as u64).wrapping_add(31496), 12);
									{ let i = words2(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(31496)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v286 = cne_r(v264, splat(0u32 as u32));
									v287 = and_r(v237, v286);
									v288 = any(&v287);
									if v288 {
										'b69: {
											if v288 {
												v328 = (v158 as u32);
												if ((0u32 < v328)) {
													(v296, v297) = (0u32, splat((-1i64 as i32) as u32));
													'l79: loop {
														v302 = add64(splat64(v165 as u64), mul64(sx64(mul_r(v234, splat(((v158 as i32)) as u32))), splat64(32u64 as u64)));
														v305 = add64(v302, splat64((((v296 as u64)).wrapping_mul(32u64)) as u64));
														v307 = lda_i16(add64(v305, splat64(6u64 as u64)), v287);
														v310 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v307.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v311 = and_r(v287, v310);
														v312 = bic_r(v287, v311);
														v313 = fla((cx.fp as u64).wrapping_add(32768), 4);
														v314 = lda_u32(v305, v312);
														{ let p = ((cx.fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = v314; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v312.0[r], v.0[r], o)); } }
														v316 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
														v317 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
														v319 = ({ let w0 = words2(v316); let w1 = words2(v317); regs2(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v320 = and_r(v312, v319);
														v321 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
														{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<2> = v321; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v320.0[r], v.0[r], o)); } }
														v324 = bsl_r(v320, splat(((v296 as i32)) as u32), v297);
														if v288 {
															v334 = v296.wrapping_add(1u32);
															if v288 {
																if ((v334 < v328)) {
																	(v296, v297) = (v334, v324);
																	continue 'l79;
																} else {
																	v326 = v324;
																	break 'b69;
																}
															} else {
																v326 = v324;
																break 'b69;
															}
														} else {
															v326 = v324;
															break 'b69;
														}
													}
												} else {
													v326 = splat((-1i64 as i32) as u32);
													break 'b69;
												}
											} else {
												v326 = splat((-1i64 as i32) as u32);
												break 'b69;
											}
										}
										if v288 {
											v343 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v326.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v344 = and_r(v287, v343);
											v345 = any(&v344);
											if v345 {
												v352 = add64(splat64(v165 as u64), mul64(sx64(mul_r(v234, splat(((v158 as i32)) as u32))), splat64(32u64 as u64)));
												v356 = add64(v352, mul64(cat_w(v326, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
												v358 = lda_i16(add64(v356, splat64(4u64 as u64)), v344);
												v359 = bsl_r(v344, v358, splat(v268 as i32 as u32));
												v361 = lda_i16(add64(v356, splat64(6u64 as u64)), v344);
												v362 = bsl_r(v344, v361, splat(v268 as i32 as u32));
												cpy(at((cx.fp as u64).wrapping_add(30976), iota(0), 12), l64(add64(v356, splat64(8u64 as u64))), &v344, 12);
												cpy(at((cx.fp as u64).wrapping_add(31488), iota(0), 12), l64(add64(v356, splat64(20u64 as u64))), &v344, 12);
												(v292, v293, v294) = (v326, v359, v362);
												break 'b61;
											} else {
												(v292, v293, v294) = (v326, splat(v268 as i32 as u32), splat(v268 as i32 as u32));
												break 'b61;
											}
										} else {
											(v292, v293, v294) = (v326, splat(v268 as i32 as u32), splat(v268 as i32 as u32));
											break 'b61;
										}
									} else {
										(v292, v293, v294) = (splat((-1i64 as i32) as u32), splat(v268 as i32 as u32), splat(v268 as i32 as u32));
										break 'b61;
									}
								}
								if v238 {
									'b92: {
										v369 = (v75 != 0u32);
										if v369 {
											v373 = bsl_r(v237, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v292.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v369 { u32::MAX } else { 0 }));
											v376 = v373;
											break 'b92;
										} else {
											v376 = splat(if v369 { u32::MAX } else { 0 });
											break 'b92;
										}
									}
									'b109: {
										v377 = v376;
										v378 = and_r(v237, v377);
										v382 = lda_u32(add64(splat64(v13 as u64), mul64(sx64(v293), splat64(4u64 as u64))), v378);
										v385 = and_r(v376, ceq_r(v382, splat(2u32 as u32)));
										v386 = and_r(v237, v385);
										v387 = any(&v386);
										if v387 {
											'b113: {
												v389 = fla((cx.fp as u64).wrapping_add(32768), 4);
												{ let p = ((cx.fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v386.0[r], v.0[r], o)); } }
												if v387 {
													v419 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
													v420 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v386) as u64 * 4)) as *const u32).read_unaligned();
													if ((v420 < v69)) {
														(v395, v396, v397) = (v386, splat(0u32 as u32), v39);
														'l118: loop {
															v398 = v106.wrapping_mul(v69);
															v399 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
															v400 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v395) as u64 * 4)) as *const u32).read_unaligned();
															v405 = (((base_on(&v395, (v12.wrapping_add((((v398.wrapping_add(v400) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v408 = ceq_r(splat(v405 as u32), v292);
															v409 = and_r(v395, v408);
															v410 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
															v411 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v409) as u64 * 4)) as *const u32).read_unaligned();
															v412 = bsl_r(v409, splat(v411 as u32), v396);
															v413 = orr_r(v397, v409);
															v414 = bic_r(v395, v413);
															v415 = any(&v414);
															if v415 {
																v426 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
																{ let p = ((cx.fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = add_r(v426, splat(1u32 as u32)); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v414.0[r], v.0[r], o)); } }
																if v415 {
																	v431 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
																	v432 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v414) as u64 * 4)) as *const u32).read_unaligned();
																	if ((v432 < v69)) {
																		(v395, v396, v397) = (v414, v412, v413);
																		continue 'l118;
																	} else {
																		v417 = v412;
																		break 'b113;
																	}
																} else {
																	v417 = v412;
																	break 'b113;
																}
															} else {
																v417 = v412;
																break 'b113;
															}
														}
													} else {
														v417 = splat(0u32 as u32);
														break 'b113;
													}
												} else {
													v417 = splat(0u32 as u32);
													break 'b113;
												}
											}
											if v387 {
												v439 = { let b = bits(&v386); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v440 = bsl_r(v386, v439, splat(4294967295u32 as u32));
												v445 = mul_r(add_r(mul_r(add_r(splat(v161 as u32), v233), splat(v69 as u32)), v417), splat(16u32 as u32));
												v448 = add64(splat64(v16 as u64), mul64(cat_w(v445, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v449 = mul_r(v440, splat(16u32 as u32));
												v452 = add64(splat64(v19 as u64), mul64(cat_w(v449, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												if v387 {
													v455 = 0u32;
													'l138: loop {
														v457 = ((v455 as u64)).wrapping_mul(4u64);
														v458 = add64(v452, splat64(v457 as u64));
														v460 = ld_u32((0u64.wrapping_add((v16 as u64)).wrapping_add((v457 as u64))) as *const u8, ix_on(v386, v445), 4);
														{ let i = words2(v449); stj_u32(v386, v460, |j| ((0u64.wrapping_add((v19 as u64)).wrapping_add((v457 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v387 {
															v465 = v455.wrapping_add(1u32);
															if v387 {
																if ((v465 < 16u32)) {
																	v455 = v465;
																	continue 'l138;
																} else {
																	v393 = v440;
																	break 'b109;
																}
															} else {
																v393 = v440;
																break 'b109;
															}
														} else {
															v393 = v440;
															break 'b109;
														}
													}
												} else {
													v393 = v440;
													break 'b109;
												}
											} else {
												v393 = splat(4294967295u32 as u32);
												break 'b109;
											}
										} else {
											v393 = splat(4294967295u32 as u32);
											break 'b109;
										}
									}
									if v238 {
										v473 = ld64n((cx.fp as u64).wrapping_add(27648) as u64);
										v476 = add64(v473, mul64(cat_w(v233, R([vdupq_n_u32(0); 2])), splat64(40u64 as u64)));
										v477 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
										sta_u32(v476, v237, v477);
										sta_u16(add64(v476, splat64(4u64 as u64)), v237, v293);
										sta_u16(add64(v476, splat64(6u64 as u64)), v237, v294);
										cpy(l64(add64(v476, splat64(8u64 as u64))), at((cx.fp as u64).wrapping_add(30976), iota(0), 12), &v237, 12);
										cpy(l64(add64(v476, splat64(20u64 as u64))), at((cx.fp as u64).wrapping_add(31488), iota(0), 12), &v237, 12);
										sta_u32(add64(v476, splat64(32u64 as u64)), v237, v264);
										sta_u32(add64(v476, splat64(36u64 as u64)), v237, v393);
										v491 = fla((cx.fp as u64).wrapping_add(32768), 4);
										zrob((cx.fp as u64).wrapping_add(32768), &v237, 4);
										{ let i = words2(iota(0)); stj_u16(v237, splat(v268 as i32 as u32), |j| (((cx.fp as u64).wrapping_add(32768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v494 = fla((cx.fp as u64).wrapping_add(32770), 4);
										{ let i = words2(iota(0)); stj_u16(v237, splat(v268 as i32 as u32), |j| (((cx.fp as u64).wrapping_add(32770)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v497 = add_r(splat(v194 as u32), v233);
										cpy(at(0u64.wrapping_add((v20 as u64)), v497, 4), at((cx.fp as u64).wrapping_add(32768), iota(0), 4), &v237, 4);
										v503 = ceq_r(v293, splat((-1i64 as i32) as u32));
										v504 = v503;
										v505 = bic_r(v237, v504);
										v506 = ld_u32(((cx.fp as u64).wrapping_add(30976)) as *const u8, iota(0), 12);
										v507 = ceq_r(v506, splat((0i64 as i32) as u32));
										v508 = v507;
										v509 = bic_r(v505, v508);
										v510 = ld_u32(((cx.fp as u64).wrapping_add(30980)) as *const u8, iota(0), 12);
										v512 = orr_r(v507, ceq_r(v510, splat((0i64 as i32) as u32)));
										v513 = v512;
										v514 = and_r(v505, v513);
										v515 = ld_u32(((cx.fp as u64).wrapping_add(31488)) as *const u8, iota(0), 12);
										v516 = ceq_r(v515, splat((0i64 as i32) as u32));
										v517 = v516;
										v518 = bic_r(v514, v517);
										v519 = ld_u32(((cx.fp as u64).wrapping_add(31492)) as *const u8, iota(0), 12);
										v523 = orr_r(v503, and_r(v512, orr_r(v516, ceq_r(v519, splat((0i64 as i32) as u32)))));
										v524 = bsl_r(v237, v523, splat(if false { u32::MAX } else { 0 }));
										if ((v230 == (0i64 as i32))) {
											v528 = bsl_r(v237, v264, v225);
											v529 = bsl_r(v237, v523, v226);
											v531 = ceq_r(v524, R([vdupq_n_u32(0); 2]));
											v532 = and_r(v237, v531);
											v533 = any(&v532);
											if v533 {
												v536 = ld_u32(((cx.fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v537 = ld_u32(((cx.fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v538 = { let w0 = words2(v536); let w1 = words2(v537); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v540 = bsl_r(v532, v538, v227);
												v541 = ld_u32(((cx.fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v542 = ld_u32(((cx.fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v544 = bsl_r(v532, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v541.0[r]), vreinterpretq_s32_u32(v542.0[r])))), v228);
												(v251, v252, v253, v254, v255) = (v524, v528, v529, v540, v544);
												break 'b42;
											} else {
												(v251, v252, v253, v254, v255) = (v524, v528, v529, v227, v228);
												break 'b42;
											}
										} else {
											(v251, v252, v253, v254, v255) = (v524, v225, v226, v227, v228);
											break 'b42;
										}
									} else {
										(v251, v252, v253, v254, v255) = (splat(if false { u32::MAX } else { 0 }), v225, v226, v227, v228);
										break 'b42;
									}
								} else {
									(v251, v252, v253, v254, v255) = (splat(if false { u32::MAX } else { 0 }), v225, v226, v227, v228);
									break 'b42;
								}
							} else {
								(v251, v252, v253, v254, v255) = (splat(if false { u32::MAX } else { 0 }), v225, v226, v227, v228);
								break 'b42;
							}
						}
						'b55: {
							v256 = any(&v9);
							if v256 {
								if ((v73 != 0u32)) {
									'b74: {
										v552 = v251;
										v553 = and_r(v9, v552);
										v554 = bits(&v553) as u32;
										v555 = fla((cx.fp as u64).wrapping_add(30208), 4);
										v556 = (v554.count_ones() as u32);
										{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<2> = splat(v556 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v9.0[r], v.0[r], o)); } }
										v558 = bits(&v553) as u32;
										v562 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v558 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v179.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										v563 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
										v564 = (((cx.fp as u64).wrapping_add(30208).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
										if v238 {
											'b84: {
												v567 = and_r(v237, v552);
												v568 = bic_r(v237, v552);
												v569 = any(&v567);
												if v569 {
													v575 = add64(splat64(v171 as u64), cat_w(v233, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v233); stj_u8(v567, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v578 = v229.wrapping_add(0u32);
													v579 = add_r(splat(v578 as u32), v562);
													{ let i = words2(v579); stj_u16(v567, v233, |j| ((0u64.wrapping_add((v30 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													break 'b84;
												} else {
													break 'b84;
												}
											}
											v586 = any(&v568);
											if v586 {
												{ let i = words2(v233); stj_u8(v568, splat(0u8 as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b74;
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									}
									v572 = v229.wrapping_add(v564);
									v550 = v572;
									break 'b55;
								} else {
									v550 = v229;
									break 'b55;
								}
							} else {
								v550 = v229;
								break 'b55;
							}
						}
						if v256 {
							v594 = (v230.wrapping_add((8i64 as i32)) as u16);
							if v256 {
								if ((((v594 as i32)) < v200)) {
									(v224, v225, v226, v227, v228, v229) = (v594, v252, v253, v254, v255, v550);
									continue 'l34;
								} else {
									(v240, v241, v242, v243, v244) = (v550, v253, v252, v254, v255);
									break 'b35;
								}
							} else {
								(v240, v241, v242, v243, v244) = (v550, v253, v252, v254, v255);
								break 'b35;
							}
						} else {
							(v240, v241, v242, v243, v244) = (v550, v253, v252, v254, v255);
							break 'b35;
						}
					}
				} else {
					(v240, v241, v242, v243, v244) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v73 == 0u32)) {
				return;
			} else {
				'b48: {
					v604 = v148.wrapping_sub(v240);
					if ((v604 == 0u32)) {
						v610 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v604 > v240)) {
								v612 = v604.wrapping_sub(v240);
								v615 = v612;
								break 'b58;
							} else {
								v615 = 0u32;
								break 'b58;
							}
						}
						v616 = v148.wrapping_add(v615);
						v610 = v616;
						break 'b48;
					}
				}
				'b66: {
					if v133 {
						v622 = 0u32;
						break 'b66;
					} else {
						v620 = (((v115.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v622 = v620;
						break 'b66;
					}
				}
				'b87: {
					v623 = v622.wrapping_add(v148);
					v625 = (v610 > ((v160 as u32)));
					if v625 {
						v633 = v625;
						break 'b87;
					} else {
						v628 = v623.wrapping_add(v610);
						v630 = (((v114.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v631 = (v628 > v630);
						v633 = v631;
						break 'b87;
					}
				}
				v634 = v633;
				if v634 {
					if v183 {
						(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v27.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b110: {
						if v183 {
							v646 = v175.wrapping_add(0u64);
							(((v175.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v646 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b110;
						} else {
							break 'b110;
						}
					}
					'b125: {
						if ((v604 > 0u32)) {
							'b133: {
								if v201 {
									(v660, v661, v662) = (0u16, 0u32, 0u32);
									'l132: loop {
										'b150: {
											v663 = (v660 as i32);
											v668 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v663 as u32), v108), splat(0xffff)).0[r])))))), splat(0xffff));
											v669 = cat_w(v668, R([vdupq_n_u32(0); 2]));
											v671 = add64(splat64(v170 as u64), mul64(v669, splat64(8u64 as u64)));
											v672 = v668;
											v674 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v672.0[r]), vreinterpretq_s32_u32(splat(v200 as u32).0[r]))));
											v675 = and_r(v9, v674);
											v676 = any(&v675);
											if v676 {
												if ((v663 == (0i64 as i32))) {
													'b169: {
														v711 = bsl_r(v675, v241, splat(if true { u32::MAX } else { 0 }));
														v712 = v711;
														v713 = and_r(v675, v712);
														v714 = bic_r(v675, v712);
														v715 = any(&v713);
														if v715 {
															{ let i = words2(v668); stj_u32(v713, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words2(v668); stj_u32(v713, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b169;
														} else {
															break 'b169;
														}
													}
													v763 = bsl_r(v714, v242, splat(0u32 as u32));
													v764 = bsl_r(v714, v243, splat(0u32 as u32));
													v765 = bsl_r(v714, v244, splat(if false { u32::MAX } else { 0 }));
													(v689, v690, v691, v692) = (v764, v711, v765, v763);
													break 'b150;
												} else {
													'b170: {
														v717 = ld64n((cx.fp as u64).wrapping_add(27648) as u64);
														v719 = add64(v717, mul64(v669, splat64(40u64 as u64)));
														v721 = lda_i16(add64(v719, splat64(4u64 as u64)), v675);
														v722 = fla((cx.fp as u64).wrapping_add(32512), 12);
														cpy(at((cx.fp as u64).wrapping_add(32512), iota(0), 12), l64(add64(v719, splat64(8u64 as u64))), &v675, 12);
														v725 = fla((cx.fp as u64).wrapping_add(33024), 12);
														cpy(at((cx.fp as u64).wrapping_add(33024), iota(0), 12), l64(add64(v719, splat64(20u64 as u64))), &v675, 12);
														v729 = ceq_r(v721, splat((-1i64 as i32) as u32));
														v730 = v729;
														v731 = bic_r(v675, v730);
														v732 = ld_u32(((cx.fp as u64).wrapping_add(32512)) as *const u8, iota(0), 12);
														v733 = ceq_r(v732, splat((0i64 as i32) as u32));
														v734 = v733;
														v735 = bic_r(v731, v734);
														v736 = fla((cx.fp as u64).wrapping_add(32516), 12);
														v737 = ld_u32(((cx.fp as u64).wrapping_add(32516)) as *const u8, iota(0), 12);
														v739 = orr_r(v733, ceq_r(v737, splat((0i64 as i32) as u32)));
														v740 = v739;
														v741 = and_r(v731, v740);
														v742 = ld_u32(((cx.fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v743 = ceq_r(v742, splat((0i64 as i32) as u32));
														v744 = v743;
														v745 = bic_r(v741, v744);
														v746 = fla((cx.fp as u64).wrapping_add(33028), 12);
														v747 = ld_u32(((cx.fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v752 = bsl_r(v675, orr_r(v729, and_r(v739, orr_r(v743, ceq_r(v747, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v753 = v752;
														v754 = and_r(v675, v753);
														v755 = bic_r(v675, v753);
														v756 = any(&v754);
														if v756 {
															{ let i = words2(v668); stj_u32(v754, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words2(v668); stj_u32(v754, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b170;
														} else {
															break 'b170;
														}
													}
													v772 = any(&v755);
													if v772 {
														v775 = lda_u32(add64(v719, splat64(32u64 as u64)), v755);
														v776 = bsl_r(v755, v775, splat(0u32 as u32));
														v777 = fla((cx.fp as u64).wrapping_add(32520), 12);
														v778 = ld_u32(((cx.fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v779 = fla((cx.fp as u64).wrapping_add(33032), 12);
														v780 = ld_u32(((cx.fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v781 = { let w0 = words2(v778); let w1 = words2(v780); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v783 = bsl_r(v755, v781, splat(0u32 as u32));
														v784 = ld_u32(((cx.fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v785 = ld_u32(((cx.fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v787 = bsl_r(v755, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v784.0[r]), vreinterpretq_s32_u32(v785.0[r])))), splat(if false { u32::MAX } else { 0 }));
														(v689, v690, v691, v692) = (v783, v752, v787, v776);
														break 'b150;
													} else {
														(v689, v690, v691, v692) = (splat(0u32 as u32), v752, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
														break 'b150;
													}
												}
											} else {
												(v689, v690, v691, v692) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
												break 'b150;
											}
										}
										'b173: {
											v693 = { let v = words2(v689); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v694 = (v693 as i32);
											v696 = ceq_r(v690, R([vdupq_n_u32(0); 2]));
											v697 = and_r(v9, v696);
											v698 = bits(&v697) as u32;
											v699 = fla((cx.fp as u64).wrapping_add(32768), 4);
											v700 = (v698.count_ones() as u32);
											{ let p = ((cx.fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = splat(v700 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v9.0[r], v.0[r], o)); } }
											v702 = bits(&v697) as u32;
											v706 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v702 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v179.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v707 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
											v708 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											v709 = any(&v697);
											if v709 {
												'b179: {
													v790 = v661.wrapping_add(0u32);
													v791 = add_r(splat(v790 as u32), v706);
													v793 = clt_r(v791, splat(v240 as u32));
													v794 = and_r(v697, v793);
													v795 = bic_r(v697, v793);
													v797 = mul64(cat_w(v791, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64));
													v799 = ld_u16(base_on(&v794, 0u64.wrapping_add((v30 as u64))), ix_on(v794, v791), 2);
													v800 = v799;
													v803 = bsl_r(v795, add_r(splat(v148 as u32), sub_r(v791, splat(v240 as u32))), v800);
													v804 = add64(splat64(v177 as u64), v797);
													v805 = and_r(v803, splat(0xffff));
													{ let i = words2(v791); stj_u16(v697, v805, |j| ((0u64.wrapping_add((v177 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words2(v791); stj_u16(v697, v668, |j| ((0u64.wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v809 = add_r(splat(1u32 as u32), v791);
													v811 = clt_r(v809, splat(255u32 as u32));
													v812 = and_r(v697, v811);
													v813 = bic_r(v697, v811);
													v814 = any(&v812);
													if v814 {
														v823 = add64(splat64(v171 as u64), cat_w(v803, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v803); stj_u8(v812, and_r(v809, splat(0xff)), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words2(v809); stj_u16(v812, v805, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b179;
													} else {
														break 'b179;
													}
												}
												'b190: {
													v832 = any(&v813);
													if v832 {
														v835 = add64(splat64(v171 as u64), cat_w(v803, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v803); stj_u8(v813, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												'b197: {
													v841 = ceq_r(v691, R([vdupq_n_u32(0); 2]));
													v842 = and_r(v697, v841);
													v843 = bic_r(v697, v841);
													v844 = any(&v842);
													if v844 {
														{ let i = words2(v668); stj_u32(v842, v672, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v847 = add64(v671, splat64(4u64 as u64));
														{ let i = words2(v668); stj_u32(v842, v803, |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b197;
													} else {
														break 'b197;
													}
												}
												'b200: {
													v852 = any(&v843);
													if v852 {
														{ let i = words2(v668); stj_u32(v843, v803, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words2(v668); stj_u32(v843, v672, |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b200;
													} else {
														break 'b200;
													}
												}
												v860 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v697, v668), 8);
												v863 = add64(splat64(v168 as u64), mul64(sx64(v860), splat64(4u64 as u64)));
												v865 = ceq_r(v692, splat(0u32 as u32));
												v866 = bic_r(v697, v865);
												v867 = ((-1i64 as i32) as u32);
												v868 = R(core::array::from_fn::<_, 2, _>(|r| vclzq_u32(v692.0[r])));
												v871 = bsl_r(v866, sub_r(splat(31u32 as u32), v868), splat(v867 as u32));
												sta_u32(v863, v697, add_r(v692, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v871.0[r], vdupq_n_u32(31))))))));
												v876 = add64(v671, splat64(4u64 as u64));
												v877 = ld_u32((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v697, v668), 8);
												v880 = add64(splat64(v168 as u64), mul64(sx64(v877), splat64(4u64 as u64)));
												sta_u32(v880, v697, add_r(v692, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v871.0[r], vdupq_n_u32(31))))))));
												v885 = fla((cx.fp as u64).wrapping_add(34560), 4);
												zrob((cx.fp as u64).wrapping_add(34560), &v697, 4);
												v887 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v697, v668), 8);
												{ let i = words2(iota(0)); stj_u16(v697, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v887.0[r])))))), |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v890 = fla((cx.fp as u64).wrapping_add(34562), 4);
												v891 = ld_u32((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v697, v668), 8);
												{ let i = words2(iota(0)); stj_u16(v697, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v891.0[r])))))), |j| (((cx.fp as u64).wrapping_add(34562)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v895 = add_r(splat(v194 as u32), v668);
												cpy(at(0u64.wrapping_add((v20 as u64)), v895, 4), at((cx.fp as u64).wrapping_add(34560), iota(0), 4), &v697, 4);
												break 'b173;
											} else {
												break 'b173;
											}
										}
										v818 = v662.wrapping_add(((v694 as u32)));
										v819 = v661.wrapping_add(v708);
										v820 = any(&v9);
										if v820 {
											v902 = (v663.wrapping_add((8i64 as i32)) as u16);
											if v820 {
												if ((((v902 as i32)) < v200)) {
													(v660, v661, v662) = (v902, v819, v818);
													continue 'l132;
												} else {
													(v678, v679) = (v819, v818);
													break 'b133;
												}
											} else {
												(v678, v679) = (v819, v818);
												break 'b133;
											}
										} else {
											(v678, v679) = (v819, v818);
											break 'b133;
										}
									}
								} else {
									(v678, v679) = (0u32, 0u32);
									break 'b133;
								}
							}
							v680 = fla((cx.fp as u64).wrapping_add(30208), 4);
							v681 = add_r(splat(v678 as u32), v179);
							{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<2> = v681; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v9.0[r], v.0[r], o)); } }
							v911 = v9;
							'l141: loop {
								'b164: {
									v912 = any(&v911);
									if v912 {
										v918 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
										v920 = clt_r(v918, splat(v240 as u32));
										v921 = and_r(v911, v920);
										v922 = any(&v921);
										if v922 {
											v925 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
											v929 = ld_u16((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v921, v925), 2);
											v930 = cat_w(v929, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v929); stj_u8(v921, splat(0u8 as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words2(v929); stj_u32(v921, splat(0u32 as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v922 {
												v938 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
												{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<2> = add_r(v938, splat(8u32 as u32)); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v921.0[r], v.0[r], o)); } }
												v911 = v921;
												continue 'l141;
											} else {
												break 'b164;
											}
										} else {
											break 'b164;
										}
									} else {
										break 'b164;
									}
								}
								v915 = 255u32.min(v610.checked_div(2u32).unwrap_or(0));
								{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<2> = splat(v915 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v9.0[r], v.0[r], o)); } }
								(v943, v944) = (v9, v681);
								'l176: loop {
									v945 = any(&v943);
									if v945 {
										v947 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
										v949 = clt_r(v944, v947);
										v950 = and_r(v943, v949);
										v951 = any(&v950);
										if v951 {
											v954 = add_r(v944, splat(1u32 as u32));
											{ let i = words2(v954); stj_u16(v950, splat(0u16 as u32), |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v951 {
												v961 = add_r(v944, splat(8u32 as u32));
												(v943, v944) = (v950, v961);
												continue 'l176;
											} else {
												v657 = v679;
												break 'b125;
											}
										} else {
											v657 = v679;
											break 'b125;
										}
									} else {
										v657 = v679;
										break 'b125;
									}
								}
							}
						} else {
							v657 = 0u32;
							break 'b125;
						}
					}
					if v183 {
						'b153: {
							(((v115.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v148);
							(((v115.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v610);
							(((v115.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v657);
							(((v115.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v194);
							v972 = v115.wrapping_add(12u64);
							if v133 {
								v978 = 0u32;
								break 'b153;
							} else {
								v976 = (((v972 as u64)) as *const u32).read_unaligned();
								v978 = v976;
								break 'b153;
							}
						}
						(((v972 as u64)) as *mut u32).write_unaligned(v978.wrapping_add(v148));
						(((v115 as u64)) as *mut u32).write_unaligned(v118.wrapping_add(1u32));
						(((v27.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v604);
						if ((v610 > 0u32)) {
							{ let b = bits(&v182); let xs = words2(splat(1u32 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r | x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v182); let xs = words2(splat(v610 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v182); let xs = words2(splat(v148 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v182); let xs = words2(splat(v604 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `rootWeightsBatchKernel`'s region 1 (Split(156, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i5b64d11016973c19(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let mut v1: R<2>;
	let mut v79: u64;
	let mut v58: R<2>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v164: u64;
	let mut v165: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v1 = (st.add(16) as *const R<2>).read_unaligned();
	v79 = (st.add(48) as *const u64).read_unaligned();
	v158 = ceq_r(v58, splat(0u32 as u32));
	v159 = and_r(v1, v158);
	v160 = any(&v159);
	if v160 {
		v164 = v7.wrapping_add((((v57 as u64)).wrapping_mul(12u64)));
		v165 = v79.wrapping_add(0u64);
		core::ptr::copy((v165 as u64) as *const u8, (v164 as u64) as *mut u8, 12);
		return 4294967295;
	} else {
		return 4294967295;
	}
}

/// `bestSplitAndAssignBatchKernel`'s chunk of every lane.
pub(super) unsafe fn i5c2be6c31b5a9da1(cx: Cx) {
	let mut v9: R<2>;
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
	let mut v39: R<2>;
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
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v96: u32;
	let mut v101: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v122: u32;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: bool;
	let mut v145: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v146: u16;
	let mut v147: u32;
	let mut v152: R<2>;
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
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v191: u32;
	let mut v192: R<4>;
	let mut v197: i32;
	let mut v198: bool;
	let mut v205: R<2>;
	let mut v208: R<4>;
	let mut v211: R<4>;
	let mut v218: u64;
	let mut v221: u16;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: u32;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v227: i32;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v592: u32;
	let mut v260: R<2>;
	let mut v258: R<2>;
	let mut v598: u32;
	let mut v261: R<4>;
	let mut v262: f32;
	let mut v264: i16;
	let mut v265: R<4>;
	let mut v269: R<4>;
	let mut v271: R<4>;
	let mut v273: R<4>;
	let mut v277: R<4>;
	let mut v279: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v549: R<2>;
	let mut v550: u32;
	let mut v551: R<4>;
	let mut v552: u32;
	let mut v554: u32;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: u32;
	let mut v543: u32;
	let mut v600: u32;
	let mut v603: u32;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v545: u16;
	let mut v610: u32;
	let mut v608: u32;
	let mut v604: u32;
	let mut v324: u32;
	let mut v322: R<2>;
	let mut v571: R<4>;
	let mut v574: u32;
	let mut v575: R<2>;
	let mut v568: u32;
	let mut v611: u32;
	let mut v613: bool;
	let mut v292: u32;
	let mut v293: R<2>;
	let mut v365: bool;
	let mut v582: bool;
	let mut v621: bool;
	let mut v616: u32;
	let mut v618: u32;
	let mut v619: bool;
	let mut v298: R<4>;
	let mut v301: R<4>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<4>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v622: bool;
	let mut v330: u32;
	let mut v348: R<4>;
	let mut v352: R<4>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v385: R<4>;
	let mut v389: R<2>;
	let mut v634: u64;
	let mut v415: R<2>;
	let mut v416: u32;
	let mut v413: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v469: R<4>;
	let mut v472: R<4>;
	let mut v473: R<2>;
	let mut v487: R<4>;
	let mut v490: R<4>;
	let mut v493: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v645: u32;
	let mut v394: u32;
	let mut v395: R<2>;
	let mut v396: u32;
	let mut v401: u32;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: u32;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v441: R<2>;
	let mut v444: R<4>;
	let mut v445: R<2>;
	let mut v448: R<4>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v648: u16;
	let mut v649: u32;
	let mut v650: u32;
	let mut v665: u32;
	let mut v666: u32;
	let mut v422: R<2>;
	let mut v451: u32;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v651: i32;
	let mut v656: R<2>;
	let mut v657: R<4>;
	let mut v659: R<4>;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v667: R<4>;
	let mut v668: R<2>;
	let mut v892: R<2>;
	let mut v953: u64;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v453: u64;
	let mut v454: R<4>;
	let mut v456: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v893: bool;
	let mut v959: u32;
	let mut v957: u32;
	let mut v461: u32;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v703: R<4>;
	let mut v705: R<4>;
	let mut v707: R<2>;
	let mut v708: R<4>;
	let mut v711: R<4>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<4>;
	let mut v723: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<4>;
	let mut v733: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: bool;
	let mut v680: u32;
	let mut v681: i32;
	let mut v683: R<2>;
	let mut v684: u32;
	let mut v685: R<4>;
	let mut v686: u32;
	let mut v688: u32;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: u32;
	let mut v695: bool;
	let mut v899: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v776: u32;
	let mut v777: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v783: R<4>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v789: R<2>;
	let mut v790: R<4>;
	let mut v791: R<2>;
	let mut v795: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: bool;
	let mut v906: R<2>;
	let mut v910: R<2>;
	let mut v911: R<4>;
	let mut v896: u32;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v970: R<2>;
	let mut v972: R<2>;
	let mut v974: R<2>;
	let mut v976: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v758: bool;
	let mut v812: R<4>;
	let mut v804: u32;
	let mut v805: u32;
	let mut v807: u16;
	let mut v919: R<2>;
	let mut v926: bool;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<4>;
	let mut v764: R<2>;
	let mut v765: R<4>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v773: R<2>;
	let mut v821: bool;
	let mut v928: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: bool;
	let mut v824: R<4>;
	let mut v935: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: bool;
	let mut v942: R<2>;
	let mut v836: R<4>;
	let mut v841: bool;
	let mut v849: R<2>;
	let mut v852: R<4>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: u32;
	let mut v857: R<2>;
	let mut v860: R<2>;
	let mut v865: R<4>;
	let mut v866: R<2>;
	let mut v869: R<4>;
	let mut v874: R<4>;
	let mut v876: R<2>;
	let mut v879: R<4>;
	let mut v880: R<2>;
	let mut v884: R<2>;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v39 = R([vdupq_n_u32(0); 2]);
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
					v205 = { let b = bits(&v179); let x = (v147 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					(((v40.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words2(v205)[last(&v179)] as u32));
					v208 = fla((cx.fp as u64).wrapping_add(27648), 8);
					zrob((cx.fp as u64).wrapping_add(27648), &v179, 8);
					{ let i = words2(iota(0)); stj_u32(v179, v205, |j| (((cx.fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v211 = fla((cx.fp as u64).wrapping_add(27652), 8);
					{ let i = words2(iota(0)); stj_u32(v179, splat(v147 as u32), |j| (((cx.fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
							v233 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v231.0[r]), vreinterpretq_s32_u32(splat(v197 as u32).0[r]))));
							v234 = any(&v233);
							if v234 {
								'b45: {
									if v132 {
										v260 = splat(1u32 as u32);
										break 'b45;
									} else {
										v258 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v233, v230), 4);
										v260 = v258;
										break 'b45;
									}
								}
								'b61: {
									v261 = fla((cx.fp as u64).wrapping_add(30208), 4);
									v262 = f32::from_bits(2139095040u32 as u32);
									{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<2> = splat(v262.to_bits()); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v233.0[r], v.0[r], o)); } }
									v264 = ((-1i64 as i32) as i16);
									v265 = fla((cx.fp as u64).wrapping_add(30976), 12);
									zrob((cx.fp as u64).wrapping_add(30976), &v233, 12);
									zro(at((cx.fp as u64).wrapping_add(30976), iota(0), 12), &v233, 8);
									{ let i = words2(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30976)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v269 = fla((cx.fp as u64).wrapping_add(30980), 12);
									{ let i = words2(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30980)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v271 = fla((cx.fp as u64).wrapping_add(30984), 12);
									{ let i = words2(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30984)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v273 = fla((cx.fp as u64).wrapping_add(31488), 12);
									zrob((cx.fp as u64).wrapping_add(31488), &v233, 12);
									zro(at((cx.fp as u64).wrapping_add(31488), iota(0), 12), &v233, 8);
									{ let i = words2(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(31488)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v277 = fla((cx.fp as u64).wrapping_add(31492), 12);
									{ let i = words2(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(31492)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v279 = fla((cx.fp as u64).wrapping_add(31496), 12);
									{ let i = words2(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(31496)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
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
														v306 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v303.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v307 = and_r(v283, v306);
														v308 = bic_r(v283, v307);
														v309 = fla((cx.fp as u64).wrapping_add(32768), 4);
														v310 = lda_u32(v301, v308);
														{ let p = ((cx.fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = v310; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v308.0[r], v.0[r], o)); } }
														v312 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
														v313 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
														v315 = ({ let w0 = words2(v312); let w1 = words2(v313); regs2(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v316 = and_r(v308, v315);
														v317 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
														{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<2> = v317; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v316.0[r], v.0[r], o)); } }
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
											v339 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v322.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v340 = and_r(v283, v339);
											v341 = any(&v340);
											if v341 {
												v348 = add64(splat64(v163 as u64), mul64(sx64(mul_r(v231, splat(((v156 as i32)) as u32))), splat64(32u64 as u64)));
												v352 = add64(v348, mul64(cat_w(v322, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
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
											v369 = bsl_r(v233, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v288.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v365 { u32::MAX } else { 0 }));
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
												{ let p = ((cx.fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v382.0[r], v.0[r], o)); } }
												if v383 {
													v415 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
													v416 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v382) as u64 * 4)) as *const u32).read_unaligned();
													if ((v416 < v69)) {
														(v391, v392, v393) = (v382, splat(0u32 as u32), v39);
														'l112: loop {
															v394 = v106.wrapping_mul(v69);
															v395 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
															v396 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v391) as u64 * 4)) as *const u32).read_unaligned();
															v401 = (((base_on(&v391, (v12.wrapping_add((((v394.wrapping_add(v396) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v404 = ceq_r(splat(v401 as u32), v288);
															v405 = and_r(v391, v404);
															v406 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
															v407 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v405) as u64 * 4)) as *const u32).read_unaligned();
															v408 = bsl_r(v405, splat(v407 as u32), v392);
															v409 = orr_r(v393, v405);
															v410 = bic_r(v391, v409);
															v411 = any(&v410);
															if v411 {
																v422 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
																{ let p = ((cx.fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = add_r(v422, splat(1u32 as u32)); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v410.0[r], v.0[r], o)); } }
																if v411 {
																	v427 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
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
												v435 = { let b = bits(&v382); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v436 = bsl_r(v382, v435, splat(4294967295u32 as u32));
												v441 = mul_r(add_r(mul_r(add_r(splat(v159 as u32), v230), splat(v69 as u32)), v413), splat(16u32 as u32));
												v444 = add64(splat64(v16 as u64), mul64(cat_w(v441, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v445 = mul_r(v436, splat(16u32 as u32));
												v448 = add64(splat64(v19 as u64), mul64(cat_w(v445, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												if v383 {
													v451 = 0u32;
													'l132: loop {
														v453 = ((v451 as u64)).wrapping_mul(4u64);
														v454 = add64(v448, splat64(v453 as u64));
														v456 = ld_u32((0u64.wrapping_add((v16 as u64)).wrapping_add((v453 as u64))) as *const u8, ix_on(v382, v441), 4);
														{ let i = words2(v445); stj_u32(v382, v456, |j| ((0u64.wrapping_add((v19 as u64)).wrapping_add((v453 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
										v472 = add64(v469, mul64(cat_w(v230, R([vdupq_n_u32(0); 2])), splat64(40u64 as u64)));
										v473 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
										sta_u32(v472, v233, v473);
										sta_u16(add64(v472, splat64(4u64 as u64)), v233, v289);
										sta_u16(add64(v472, splat64(6u64 as u64)), v233, v290);
										cpy(l64(add64(v472, splat64(8u64 as u64))), at((cx.fp as u64).wrapping_add(30976), iota(0), 12), &v233, 12);
										cpy(l64(add64(v472, splat64(20u64 as u64))), at((cx.fp as u64).wrapping_add(31488), iota(0), 12), &v233, 12);
										sta_u32(add64(v472, splat64(32u64 as u64)), v233, v260);
										sta_u32(add64(v472, splat64(36u64 as u64)), v233, v389);
										v487 = fla((cx.fp as u64).wrapping_add(32768), 4);
										zrob((cx.fp as u64).wrapping_add(32768), &v233, 4);
										{ let i = words2(iota(0)); stj_u16(v233, splat(v264 as i32 as u32), |j| (((cx.fp as u64).wrapping_add(32768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v490 = fla((cx.fp as u64).wrapping_add(32770), 4);
										{ let i = words2(iota(0)); stj_u16(v233, splat(v264 as i32 as u32), |j| (((cx.fp as u64).wrapping_add(32770)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
											v527 = ceq_r(v520, R([vdupq_n_u32(0); 2]));
											v528 = and_r(v233, v527);
											v529 = any(&v528);
											if v529 {
												v532 = ld_u32(((cx.fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v533 = ld_u32(((cx.fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v534 = { let w0 = words2(v532); let w1 = words2(v533); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v536 = bsl_r(v528, v534, v224);
												v537 = ld_u32(((cx.fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v538 = ld_u32(((cx.fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v540 = bsl_r(v528, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v537.0[r]), vreinterpretq_s32_u32(v538.0[r])))), v225);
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
									{ let v: R<2> = splat(v552 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64).wrapping_add(30208)) as *mut u32).add(4 * r), v.0[r]); } }
									v554 = bits(&v549) as u32;
									v558 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v554 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
									v559 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
									v560 = (((cx.fp as u64).wrapping_add(30208).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
									if v234 {
										'b73: {
											v563 = and_r(v233, v549);
											v564 = bic_r(v233, v549);
											v565 = any(&v563);
											if v565 {
												v571 = add64(splat64(v169 as u64), cat_w(v230, R([vdupq_n_u32(0); 2])));
												{ let i = words2(v230); stj_u8(v563, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v574 = v226.wrapping_add(0u32);
												v575 = add_r(splat(v574 as u32), v558);
												{ let i = words2(v575); stj_u16(v563, v230, |j| ((0u64.wrapping_add((v30 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v582 = any(&v564);
										if v582 {
											{ let i = words2(v230); stj_u8(v564, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v656 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v651 as u32), v108), splat(0xffff)).0[r])))))), splat(0xffff));
											v657 = cat_w(v656, R([vdupq_n_u32(0); 2]));
											v659 = add64(splat64(v168 as u64), mul64(v657, splat64(8u64 as u64)));
											v660 = v656;
											v662 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v660.0[r]), vreinterpretq_s32_u32(splat(v197 as u32).0[r]))));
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
															{ let i = words2(v656); stj_u32(v699, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words2(v656); stj_u32(v699, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
															{ let i = words2(v656); stj_u32(v740, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words2(v656); stj_u32(v740, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
														v767 = { let w0 = words2(v764); let w1 = words2(v766); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v769 = bsl_r(v741, v767, splat(0u32 as u32));
														v770 = ld_u32(((cx.fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v771 = ld_u32(((cx.fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v773 = bsl_r(v741, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v770.0[r]), vreinterpretq_s32_u32(v771.0[r])))), splat(if false { u32::MAX } else { 0 }));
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
											v680 = { let v = words2(v676); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v681 = (v680 as i32);
											v683 = ceq_r(v677, R([vdupq_n_u32(0); 2]));
											v684 = bits(&v683) as u32;
											v685 = fla((cx.fp as u64).wrapping_add(32768), 4);
											v686 = (v684.count_ones() as u32);
											{ let v: R<2> = splat(v686 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64).wrapping_add(32768)) as *mut u32).add(4 * r), v.0[r]); } }
											v688 = bits(&v683) as u32;
											v692 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v688 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v693 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
											v694 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											v695 = any(&v683);
											if v695 {
												'b173: {
													v776 = v649.wrapping_add(0u32);
													v777 = add_r(splat(v776 as u32), v692);
													v779 = clt_r(v777, splat(v236 as u32));
													v780 = and_r(v683, v779);
													v781 = bic_r(v683, v779);
													v783 = mul64(cat_w(v777, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64));
													v785 = ld_u16(base_on(&v780, 0u64.wrapping_add((v30 as u64))), ix_on(v780, v777), 2);
													v786 = v785;
													v789 = bsl_r(v781, add_r(splat(v147 as u32), sub_r(v777, splat(v236 as u32))), v786);
													v790 = add64(splat64(v175 as u64), v783);
													v791 = and_r(v789, splat(0xffff));
													{ let i = words2(v777); stj_u16(v683, v791, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words2(v777); stj_u16(v683, v656, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v795 = add_r(splat(1u32 as u32), v777);
													v797 = clt_r(v795, splat(255u32 as u32));
													v798 = and_r(v683, v797);
													v799 = bic_r(v683, v797);
													v800 = any(&v798);
													if v800 {
														v812 = add64(splat64(v169 as u64), cat_w(v789, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v789); stj_u8(v798, and_r(v795, splat(0xff)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words2(v795); stj_u16(v798, v791, |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b173;
													} else {
														break 'b173;
													}
												}
												'b182: {
													v821 = any(&v799);
													if v821 {
														v824 = add64(splat64(v169 as u64), cat_w(v789, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v789); stj_u8(v799, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b182;
													} else {
														break 'b182;
													}
												}
												'b187: {
													v830 = ceq_r(v678, R([vdupq_n_u32(0); 2]));
													v831 = and_r(v683, v830);
													v832 = bic_r(v683, v830);
													v833 = any(&v831);
													if v833 {
														{ let i = words2(v656); stj_u32(v831, v660, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v836 = add64(v659, splat64(4u64 as u64));
														{ let i = words2(v656); stj_u32(v831, v789, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b187;
													} else {
														break 'b187;
													}
												}
												'b190: {
													v841 = any(&v832);
													if v841 {
														{ let i = words2(v656); stj_u32(v832, v789, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words2(v656); stj_u32(v832, v660, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
												v857 = R(core::array::from_fn::<_, 2, _>(|r| vclzq_u32(v679.0[r])));
												v860 = bsl_r(v855, sub_r(splat(31u32 as u32), v857), splat(v856 as u32));
												sta_u32(v852, v683, add_r(v679, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v860.0[r], vdupq_n_u32(31))))))));
												v865 = add64(v659, splat64(4u64 as u64));
												v866 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v683, v656), 8);
												v869 = add64(splat64(v166 as u64), mul64(sx64(v866), splat64(4u64 as u64)));
												sta_u32(v869, v683, add_r(v679, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v860.0[r], vdupq_n_u32(31))))))));
												v874 = fla((cx.fp as u64).wrapping_add(34560), 4);
												zrob((cx.fp as u64).wrapping_add(34560), &v683, 4);
												v876 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v683, v656), 8);
												{ let i = words2(iota(0)); stj_u16(v683, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v876.0[r])))))), |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v879 = fla((cx.fp as u64).wrapping_add(34562), 4);
												v880 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v683, v656), 8);
												{ let i = words2(iota(0)); stj_u16(v683, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v880.0[r])))))), |j| (((cx.fp as u64).wrapping_add(34562)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
							{ let v: R<2> = v668; for r in 0..2 { vst1q_u32((((cx.fp as u64).wrapping_add(30208)) as *mut u32).add(4 * r), v.0[r]); } }
							v892 = v9;
							'l135: loop {
								'b158: {
									v893 = any(&v892);
									if v893 {
										v899 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
										v901 = clt_r(v899, splat(v236 as u32));
										v902 = and_r(v892, v901);
										v903 = any(&v902);
										if v903 {
											v906 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
											v910 = ld_u16((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v902, v906), 2);
											v911 = cat_w(v910, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v910); stj_u8(v902, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words2(v910); stj_u32(v902, splat(0u32 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v903 {
												v919 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
												{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<2> = add_r(v919, splat(8u32 as u32)); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v902.0[r], v.0[r], o)); } }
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
								{ let v: R<2> = splat(v896 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64).wrapping_add(30208)) as *mut u32).add(4 * r), v.0[r]); } }
								(v924, v925) = (v9, v668);
								'l170: loop {
									v926 = any(&v924);
									if v926 {
										v928 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(4 * r))));
										v930 = clt_r(v925, v928);
										v931 = and_r(v924, v930);
										v932 = any(&v931);
										if v932 {
											v935 = add_r(v925, splat(1u32 as u32));
											{ let i = words2(v935); stj_u16(v931, splat(0u16 as u32), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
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
							{ let b = bits(&v179); let xs = words2(splat(1u32 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r | x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words2(splat(v598 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words2(splat(v147 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words2(splat(v592 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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
pub(super) unsafe fn i5dabced0c724e3ac(cx: Cx, st: *mut u8) -> u32 {
	let mut v31: u32;
	let mut v75: u32;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v128: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: u32;
	let mut v170: R<4>;
	let mut v174: R<2>;
	let mut v62: R<2>;
	let mut v0: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v198: u32;
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v0 = R([vdupq_n_u32(u32::MAX); 2]);
	v31 = (st.add(368) as *const u32).read_unaligned();
	v75 = (st.add(384) as *const u32).read_unaligned();
	v109 = (st.add(400) as *const u32).read_unaligned();
	v115 = (st.add(416) as *const u32).read_unaligned();
	v116 = (st.add(432) as *const u64).read_unaligned();
	v128 = (st.add(448) as *const u64).read_unaligned();
	v131 = (st.add(464) as *const u64).read_unaligned();
	v135 = (st.add(480) as *const u64).read_unaligned();
	v137 = (st.add(496) as *const u64).read_unaligned();
	v139 = (st.add(512) as *const R<2>).read_unaligned();
	v141 = (st.add(544) as *const R<2>).read_unaligned();
	v144 = (st.add(576) as *const u32).read_unaligned();
	v170 = (st.add(592) as *const R<4>).read_unaligned();
	v174 = (st.add(656) as *const R<2>).read_unaligned();
	'b3: {
		v190 = and_r(v174, ceq_r(and_r(v62, splat(31u32 as u32)), splat(0u32 as u32)));
		v191 = any(&v190);
		if v191 {
			{ let a = l64(v170); let xs = words2(mvn_r(v141)); let ys = [0; 8]; let b = bits(&v190); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_and((xs[j] as u32), Relaxed) as _; } } regs2(o) };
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
	(st.add(512) as *mut R<2>).write_unaligned(v139);
	(st.add(544) as *mut R<2>).write_unaligned(v141);
	(st.add(576) as *mut u32).write_unaligned(v144);
	return 3;
}

