//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `bestSplitAndAssignBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i796af1fb0b97a4a3(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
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
					v211 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v182, 8);
					{ let i = words2(iota(0)); stj_u32(v182, v208, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v214 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words2(iota(0)); stj_u32(v182, splat(v148 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v221 = v21.wrapping_add((((v63.wrapping_add(v106).wrapping_mul(v65).wrapping_add(v118) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v182) & 7] as *const u8, (v221 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v194 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v195 = fla((fp as u64).wrapping_add(27648), 8);
				{ let o = ld64n((fp as u64).wrapping_add(27648) as u64); st64n((fp as u64).wrapping_add(27648) as u64, bsl_w(v9, splat64(v18.wrapping_add((((v194 as u64)).wrapping_mul(40u64))) as u64), o)); }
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
									v265 = fla((fp as u64).wrapping_add(30208), 4);
									v266 = f32::from_bits(2139095040u32 as u32);
									{ let v = splat(v266.to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v237, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v268 = ((-1i64 as i32) as i16);
									v269 = fla((fp as u64).wrapping_add(30976), 12);
									zrob((fp as u64).wrapping_add(30976), &v237, 12);
									zro(at((fp as u64).wrapping_add(30976), iota(0), 12), &v237, 8);
									{ let i = words2(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30976)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v273 = fla((fp as u64).wrapping_add(30980), 12);
									{ let i = words2(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30980)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v275 = fla((fp as u64).wrapping_add(30984), 12);
									{ let i = words2(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30984)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v277 = fla((fp as u64).wrapping_add(31488), 12);
									zrob((fp as u64).wrapping_add(31488), &v237, 12);
									zro(at((fp as u64).wrapping_add(31488), iota(0), 12), &v237, 8);
									{ let i = words2(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31488)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v281 = fla((fp as u64).wrapping_add(31492), 12);
									{ let i = words2(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31492)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v283 = fla((fp as u64).wrapping_add(31496), 12);
									{ let i = words2(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31496)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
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
														v313 = fla((fp as u64).wrapping_add(32768), 4);
														v314 = lda_u32(v305, v312);
														{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = v314; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v312.0[r], v.0[r], o)); } }
														v316 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
														v317 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
														v319 = ({ let w0 = words2(v316); let w1 = words2(v317); regs2(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v320 = and_r(v312, v319);
														v321 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
														{ let v = v321; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v320, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
												cpy(at((fp as u64).wrapping_add(30976), iota(0), 12), l64(add64(v356, splat64(8u64 as u64))), &v344, 12);
												cpy(at((fp as u64).wrapping_add(31488), iota(0), 12), l64(add64(v356, splat64(20u64 as u64))), &v344, 12);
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
												v389 = fla((fp as u64).wrapping_add(32768), 4);
												{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v386.0[r], v.0[r], o)); } }
												if v387 {
													v419 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
													v420 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v386) as u64 * 4)) as *const u32).read_unaligned();
													if ((v420 < v69)) {
														(v395, v396, v397) = (v386, splat(0u32 as u32), v39);
														'l118: loop {
															v398 = v106.wrapping_mul(v69);
															v399 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
															v400 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v395) as u64 * 4)) as *const u32).read_unaligned();
															v405 = (((base_on(&v395, (v12.wrapping_add((((v398.wrapping_add(v400) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v408 = ceq_r(splat(v405 as u32), v292);
															v409 = and_r(v395, v408);
															v410 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
															v411 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v409) as u64 * 4)) as *const u32).read_unaligned();
															v412 = bsl_r(v409, splat(v411 as u32), v396);
															v413 = orr_r(v397, v409);
															v414 = bic_r(v395, v413);
															v415 = any(&v414);
															if v415 {
																v426 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
																{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = add_r(v426, splat(1u32 as u32)); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v414.0[r], v.0[r], o)); } }
																if v415 {
																	v431 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
																	v432 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v414) as u64 * 4)) as *const u32).read_unaligned();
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
										v473 = ld64n((fp as u64).wrapping_add(27648) as u64);
										v476 = add64(v473, mul64(cat_w(v233, R([vdupq_n_u32(0); 2])), splat64(40u64 as u64)));
										v477 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
										sta_u32(v476, v237, v477);
										sta_u16(add64(v476, splat64(4u64 as u64)), v237, v293);
										sta_u16(add64(v476, splat64(6u64 as u64)), v237, v294);
										cpy(l64(add64(v476, splat64(8u64 as u64))), at((fp as u64).wrapping_add(30976), iota(0), 12), &v237, 12);
										cpy(l64(add64(v476, splat64(20u64 as u64))), at((fp as u64).wrapping_add(31488), iota(0), 12), &v237, 12);
										sta_u32(add64(v476, splat64(32u64 as u64)), v237, v264);
										sta_u32(add64(v476, splat64(36u64 as u64)), v237, v393);
										v491 = fla((fp as u64).wrapping_add(32768), 4);
										zrob((fp as u64).wrapping_add(32768), &v237, 4);
										{ let i = words2(iota(0)); stj_u16(v237, splat(v268 as i32 as u32), |j| (((fp as u64).wrapping_add(32768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v494 = fla((fp as u64).wrapping_add(32770), 4);
										{ let i = words2(iota(0)); stj_u16(v237, splat(v268 as i32 as u32), |j| (((fp as u64).wrapping_add(32770)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v497 = add_r(splat(v194 as u32), v233);
										cpy(at(0u64.wrapping_add((v20 as u64)), v497, 4), at((fp as u64).wrapping_add(32768), iota(0), 4), &v237, 4);
										v503 = ceq_r(v293, splat((-1i64 as i32) as u32));
										v504 = v503;
										v505 = bic_r(v237, v504);
										v506 = ld_u32(((fp as u64).wrapping_add(30976)) as *const u8, iota(0), 12);
										v507 = ceq_r(v506, splat((0i64 as i32) as u32));
										v508 = v507;
										v509 = bic_r(v505, v508);
										v510 = ld_u32(((fp as u64).wrapping_add(30980)) as *const u8, iota(0), 12);
										v512 = orr_r(v507, ceq_r(v510, splat((0i64 as i32) as u32)));
										v513 = v512;
										v514 = and_r(v505, v513);
										v515 = ld_u32(((fp as u64).wrapping_add(31488)) as *const u8, iota(0), 12);
										v516 = ceq_r(v515, splat((0i64 as i32) as u32));
										v517 = v516;
										v518 = bic_r(v514, v517);
										v519 = ld_u32(((fp as u64).wrapping_add(31492)) as *const u8, iota(0), 12);
										v523 = orr_r(v503, and_r(v512, orr_r(v516, ceq_r(v519, splat((0i64 as i32) as u32)))));
										v524 = bsl_r(v237, v523, splat(if false { u32::MAX } else { 0 }));
										if ((v230 == (0i64 as i32))) {
											v528 = bsl_r(v237, v264, v225);
											v529 = bsl_r(v237, v523, v226);
											v531 = ceq_r(v524, R([vdupq_n_u32(0); 2]));
											v532 = and_r(v237, v531);
											v533 = any(&v532);
											if v533 {
												v536 = ld_u32(((fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v537 = ld_u32(((fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v538 = { let w0 = words2(v536); let w1 = words2(v537); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v540 = bsl_r(v532, v538, v227);
												v541 = ld_u32(((fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v542 = ld_u32(((fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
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
										v555 = fla((fp as u64).wrapping_add(30208), 4);
										v556 = (v554.count_ones() as u32);
										{ let v = splat(v556 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v9, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v558 = bits(&v553) as u32;
										v562 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v558 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v179.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										v563 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
										v564 = (((fp as u64).wrapping_add(30208).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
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
														v717 = ld64n((fp as u64).wrapping_add(27648) as u64);
														v719 = add64(v717, mul64(v669, splat64(40u64 as u64)));
														v721 = lda_i16(add64(v719, splat64(4u64 as u64)), v675);
														v722 = fla((fp as u64).wrapping_add(32512), 12);
														cpy(at((fp as u64).wrapping_add(32512), iota(0), 12), l64(add64(v719, splat64(8u64 as u64))), &v675, 12);
														v725 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), l64(add64(v719, splat64(20u64 as u64))), &v675, 12);
														v729 = ceq_r(v721, splat((-1i64 as i32) as u32));
														v730 = v729;
														v731 = bic_r(v675, v730);
														v732 = ld_u32(((fp as u64).wrapping_add(32512)) as *const u8, iota(0), 12);
														v733 = ceq_r(v732, splat((0i64 as i32) as u32));
														v734 = v733;
														v735 = bic_r(v731, v734);
														v736 = fla((fp as u64).wrapping_add(32516), 12);
														v737 = ld_u32(((fp as u64).wrapping_add(32516)) as *const u8, iota(0), 12);
														v739 = orr_r(v733, ceq_r(v737, splat((0i64 as i32) as u32)));
														v740 = v739;
														v741 = and_r(v731, v740);
														v742 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v743 = ceq_r(v742, splat((0i64 as i32) as u32));
														v744 = v743;
														v745 = bic_r(v741, v744);
														v746 = fla((fp as u64).wrapping_add(33028), 12);
														v747 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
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
														v777 = fla((fp as u64).wrapping_add(32520), 12);
														v778 = ld_u32(((fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v779 = fla((fp as u64).wrapping_add(33032), 12);
														v780 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v781 = { let w0 = words2(v778); let w1 = words2(v780); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v783 = bsl_r(v755, v781, splat(0u32 as u32));
														v784 = ld_u32(((fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v785 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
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
											v699 = fla((fp as u64).wrapping_add(32768), 4);
											v700 = (v698.count_ones() as u32);
											{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = splat(v700 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v9.0[r], v.0[r], o)); } }
											v702 = bits(&v697) as u32;
											v706 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v702 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v179.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v707 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
											v708 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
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
												v885 = fla((fp as u64).wrapping_add(34560), 4);
												zrob((fp as u64).wrapping_add(34560), &v697, 4);
												v887 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v697, v668), 8);
												{ let i = words2(iota(0)); stj_u16(v697, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v887.0[r])))))), |j| (((fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v890 = fla((fp as u64).wrapping_add(34562), 4);
												v891 = ld_u32((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v697, v668), 8);
												{ let i = words2(iota(0)); stj_u16(v697, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v891.0[r])))))), |j| (((fp as u64).wrapping_add(34562)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v895 = add_r(splat(v194 as u32), v668);
												cpy(at(0u64.wrapping_add((v20 as u64)), v895, 4), at((fp as u64).wrapping_add(34560), iota(0), 4), &v697, 4);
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
							v680 = fla((fp as u64).wrapping_add(30208), 4);
							v681 = add_r(splat(v678 as u32), v179);
							{ let v = v681; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v9, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v911 = v9;
							'l141: loop {
								'b164: {
									v912 = any(&v911);
									if v912 {
										v918 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
										v920 = clt_r(v918, splat(v240 as u32));
										v921 = and_r(v911, v920);
										v922 = any(&v921);
										if v922 {
											v925 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
											v929 = ld_u16((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v921, v925), 2);
											v930 = cat_w(v929, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v929); stj_u8(v921, splat(0u8 as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words2(v929); stj_u32(v921, splat(0u32 as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v922 {
												v938 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
												{ let v = add_r(v938, splat(8u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v921, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
								{ let v = splat(v915 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v9, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								(v943, v944) = (v9, v681);
								'l176: loop {
									v945 = any(&v943);
									if v945 {
										v947 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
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

/// `decompressRowsKernel`'s chunk of every lane.
pub(super) unsafe fn i7b8824c961e5d6b9(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v7: R<2>;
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
	let mut v77: R<2>;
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
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v97: u32;
	let mut v100: u64;
	let mut v108: u64;
	let mut v102: R<2>;
	let mut v103: u32;
	let mut v106: u64;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: u32;
	let mut v115: u32;
	let mut v122: u32;
	let mut v117: R<2>;
	let mut v118: u32;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v129: u32;
	let mut v136: u32;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v138: u64;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: u32;
	let mut v162: R<4>;
	let mut v164: i64;
	let mut v165: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v187: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v197: R<4>;
	let mut v203: R<4>;
	let mut v206: R<4>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v215: R<4>;
	let mut v213: R<4>;
	let mut v217: R<2>;
	let mut v218: u64;
	let mut v219: R<4>;
	let mut v222: R<2>;
	let mut v223: u32;
	let mut v225: u64;
	let mut v226: i32;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v247: R<4>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v263: R<2>;
	let mut v278: R<2>;
	let mut v284: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v267: u64;
	let mut v271: R<2>;
	let mut v273: f32;
	let mut v285: R<2>;
	let mut v288: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v299: R<4>;
	let mut v303: R<2>;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 2]);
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
		{ let v = splat(v93 as u32); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), v.0[r]); } }
		v96 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
		v97 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v97 >= 64u32)) {
			v100 = ((-1i64 as i32) as u64);
			v108 = v100;
			break 'b15;
		} else {
			v102 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
			v103 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v106 = 1u64.wrapping_shl(((v103 as u64)) as u32).wrapping_sub(1u64);
			v108 = v106;
			break 'b15;
		}
	}
	'b18: {
		v109 = (v38 as u32);
		{ let v = splat(v109 as u32); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), v.0[r]); } }
		v111 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
		v112 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v122 = v115;
			break 'b18;
		} else {
			v117 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
			v118 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v120 = 1u32.wrapping_shl(v118 as u32).wrapping_sub(1u32);
			v122 = v120;
			break 'b18;
		}
	}
	'b21: {
		{ let v = splat(((v36 as u32)) as u32); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), v.0[r]); } }
		v125 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
		v126 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v126 >= 32u32)) {
			v129 = ((-1i64 as i32) as u32);
			v136 = v129;
			break 'b21;
		} else {
			v131 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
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
					{ let v = v141; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v157 = fla((fp as u64).wrapping_add(12800), 4);
					{ let v = splat(v34 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v159 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
					v160 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
					v161 = (((fp as u64).wrapping_add(12800).wrapping_add(first(&v152) as u64 * 4)) as *const u32).read_unaligned();
					v162 = fla((fp as u64).wrapping_add(17920), 4);
					{ let v = v159; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v164 = (v93 as i64);
					v165 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r))));
					v167 = mul64(splat64(v164 as u64), cat_w(v165, R([vdupq_n_u32(0); 2])));
					v169 = lo::<2, 4>(sar64(v167, ((6i64 as i64) as u32) % 64));
					v173 = lo::<2, 4>(sub64(v167, cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2]))));
					v175 = cge_r(v169, splat(v161 as u32));
					v176 = and_r(v152, v175);
					v177 = bic_r(v152, v176);
					v178 = any(&v177);
					if v178 {
						v182 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v173));
						v183 = sub_r(splat(v93 as u32), v182);
						v187 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v177, v169), 8);
						v189 = shrv64(v187, and_r(lo::<2, 4>(cat_w(v173, R([vdupq_n_u32(0); 2]))), splat(63)));
						v191 = cgt_r(v183, splat(0u32 as u32));
						v192 = and_r(v177, v191);
						v193 = add_r(v169, splat(1u32 as u32));
						v197 = ld_u64(base_on(&v192, 0u64.wrapping_add((v9 as u64))), ix_on(v192, v193), 8);
						v203 = bsl_w(v177, and_r(bsl_w(v192, orr_r(v189, shlv64(v197, and_r(lo::<2, 4>(cat_w(v182, R([vdupq_n_u32(0); 2]))), splat(63)))), v189), splat64(v108 as u64)), splat64(0u64 as u64));
						v206 = v203;
						break 'b29;
					} else {
						v206 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v109 == 0u32)) {
						v209 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
						v210 = cat_w(v209, R([vdupq_n_u32(0); 2]));
						v215 = v210;
						break 'b32;
					} else {
						v213 = and_r(v206, splat64(((v122 as u64)) as u64));
						v215 = v213;
						break 'b32;
					}
				}
				'b35: {
					v217 = bsl_r(v152, (lo::<2, 4>(v215)), v142);
					v218 = (v38 as u64);
					v219 = shr64(v206, (v218 as u32) % 64);
					v222 = lo::<2, 4>(and_r(v219, splat64(((v136 as u64)) as u64)));
					v223 = (v42 as u32);
					{ let v = splat(v44.to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v225 = (v10 as u64);
					v226 = (v223 as i32);
					if ((v226 == (0i64 as i32))) {
						v229 = { let w0 = words2(v222); regs2(core::array::from_fn(|j| (((w0[j] as u32)) as f32).to_bits())) };
						v230 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r))));
						v231 = R(core::array::from_fn::<_, 2, _>(|r| vfmulq_f32_bits(v229.0[r], v230.0[r])));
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
								v271 = ld_u32((0u64.wrapping_add((v267 as u64))) as *const u8, ix_on(v152, v222), 4);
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
					{ let v = v217; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = v236; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = and_r(v239, splat(1)); stj_u8(v152, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v247 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v152, 12);
					v250 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v252 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v254 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
					v255 = bsl_r(v152, v250, v145);
					v256 = bsl_r(v152, v252, v146);
					v257 = bsl_r(v152, v254, v147);
					if ((v46 != 0u32)) {
						v278 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v152, v255), 4);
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
				v288 = add64(splat64(v12 as u64), mul64(cat_w(v285, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let v = ({ let w0 = words2(v256); regs2(core::array::from_fn(|j| (-(f32::from_bits(w0[j] as u32))).to_bits())) }); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v256; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v292 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
				v293 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
				v294 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v292.0[r], v284.0[r], v293.0[r])));
				{ let i = words2(v285); stj_u32(v152, v294, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v296 = add_r(v285, splat(1u32 as u32));
				v299 = add64(splat64(v12 as u64), mul64(cat_w(v296, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let i = words2(v296); stj_u32(v152, R(core::array::from_fn::<_, 2, _>(|r| vfmulq_f32_bits(v256.0[r], v284.0[r]))), |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

/// `clearBucketsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i7d7fbc597471afa9(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<2>;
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
	let mut v62: R<2>;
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
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: u32;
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
					v100 = and_r(v0, v99);
					v101 = any(&v100);
					if v101 {
						(((v9.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v110 = (((v5.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v110 == 0u32)) {
					return 4294967295;
				} else {
					v116 = (((v2.wrapping_add(v81).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v117 = (fp as u64).wrapping_add(12032);
					core::ptr::write_bytes((v117 as u64) as *mut u8, 0, 12);
					core::ptr::write_bytes((v117 as u64) as *mut u8, 0, 8);
					(((v117 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v121 = (fp as u64).wrapping_add(12036);
					(((v121 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v123 = (fp as u64).wrapping_add(12040);
					(((v123 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v125 = v76.wrapping_mul(v29);
					v129 = v6.wrapping_add((((v125.wrapping_mul(v27) as u64)).wrapping_mul(12u64)));
					v130 = (v125 as u64);
					v132 = v7.wrapping_add(v130.wrapping_mul(12u64));
					v136 = v8.wrapping_add((((v125.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
					v138 = v4.wrapping_add(v130.wrapping_mul(2u64));
					v139 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v140 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v139.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v142 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v139, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
					if ((v63 < v110)) {
						v145 = v63;
						(st.add(16) as *mut R<2>).write_unaligned(v0);
						(st.add(48) as *mut u32).write_unaligned(v31);
						(st.add(64) as *mut u32).write_unaligned(v75);
						(st.add(80) as *mut u32).write_unaligned(v110);
						(st.add(96) as *mut u32).write_unaligned(v116);
						(st.add(112) as *mut u64).write_unaligned(v117);
						(st.add(128) as *mut u64).write_unaligned(v129);
						(st.add(144) as *mut u64).write_unaligned(v132);
						(st.add(160) as *mut u64).write_unaligned(v136);
						(st.add(176) as *mut u64).write_unaligned(v138);
						(st.add(192) as *mut R<2>).write_unaligned(v140);
						(st.add(224) as *mut R<2>).write_unaligned(v142);
						(st.add(256) as *mut u32).write_unaligned(v145);
						return 1;
					} else {
						return 4294967295;
					}
				}
			}
		}
	}
}

/// `packBucketsKernel`'s chunk of every lane.
pub(super) unsafe fn i8723d27b80a1bc4b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v3: R<2>;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v13: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v77: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v103: u32;
	'b5: {
		v3 = R([vdupq_n_u32(u32::MAX); 2]);
		v4 = (*cx.argv.add(0) as u64);
		v5 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = R([vdupq_n_u32(0); 2]);
		v15 = (((v4 as u64)) as *const u32).read_unaligned();
		v17 = (((v4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v4.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v22 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v26 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v26)) {
				return;
			} else {
				v31 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v36 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v31 >= v36)) {
					return;
				} else {
					v40 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v45 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v40 >= v45)) {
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
	v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v52 = cge_r(v50, splat(v19 as u32));
	v53 = bic_r(v3, v52);
	v54 = any(&v53);
	if v54 {
		'b15: {
			v56 = mul_r(splat(32u32 as u32), v50);
			v57 = bsl_r(v53, { let w0 = words2(v56); let w1 = words2(splat(v17 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			if v54 {
				(v60, v61, v62, v63) = (v53, 0u32, v13, splat(0u32 as u32));
				'l14: loop {
					'b20: {
						v64 = add_r(v57, splat(v61 as u32));
						v65 = cge_r(v64, splat(v15 as u32));
						v66 = mul_r(v64, splat(v17 as u32));
						v70 = orr_r(v65, cge_r(v66, add_r(v56, splat(32u32 as u32))));
						v71 = and_r(v60, v70);
						v72 = orr_r(v62, v71);
						v73 = bic_r(v60, v72);
						v74 = bic_r(v73, v52);
						v75 = any(&v74);
						if v75 {
							v81 = v66;
							v83 = sub_r(v81, v56);
							v87 = ld_u32((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v74, v64), 4);
							v89 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v90 = bic_r(v74, v89);
							v92 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v87.0[r], vreinterpretq_s32_u32(vandq_u32(v83.0[r], vdupq_n_u32(31))))));
							v98 = bsl_r(v74, orr_r(v63, bsl_r(v90, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v87.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 2]), v83).0[r], vdupq_n_u32(31))))))), v92)), v63);
							v101 = v98;
							break 'b20;
						} else {
							v101 = v63;
							break 'b20;
						}
					}
					if v75 {
						v103 = v61.wrapping_add(1u32);
						if v75 {
							if ((v103 < 34u32)) {
								(v60, v61, v62, v63) = (v74, v103, v72, v101);
								continue 'l14;
							} else {
								v77 = v101;
								break 'b15;
							}
						} else {
							v77 = v101;
							break 'b15;
						}
					} else {
						v77 = v101;
						break 'b15;
					}
				}
			} else {
				v77 = splat(0u32 as u32);
				break 'b15;
			}
		}
		if v54 {
			stj_u32(v53, v77, |j| ((0u64.wrapping_add((v6 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `rootWeightsBatchKernel`'s region 1 (Split(156, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i8f696c98ad5d2d70(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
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

/// `rowBucketOf`, called.
#[inline]
pub(super) unsafe extern "C" fn i914f2eca5016c6d5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a5 = R([a5_0, a5_1]);
	let a1: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v10: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: i64;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v142: R<2>;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v139: R<2>;
	let mut v146: bool;
	let mut v140: R<2>;
	let mut v152: bool;
	let mut v148: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v150: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v170: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: u32;
	'b3: {
		v10 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v27 = lda_u32(add64(a0, splat64(0u64 as u64)), v10);
		v29 = ceq_r(v27, splat(2u32 as u32));
		v30 = and_r(v10, v29);
		v31 = any(&v30);
		if v31 {
			v34 = lda_u32(add64(a0, splat64(8u64 as u64)), v30);
			v35 = add_r(v34, a5);
			v39 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v35), 4);
			v41 = lda_u32(add64(a0, splat64(12u64 as u64)), v30);
			v43 = clt_r(v39, v41);
			v44 = bic_r(v30, v43);
			v46 = lda_u32(add64(a0, splat64(24u64 as u64)), v44);
			v47 = bsl_r(v44, v46, v39);
			(v50, v51) = (v30, v47);
			break 'b3;
		} else {
			(v50, v51) = (v18, splat(v19 as u32));
			break 'b3;
		}
	}
	'b8: {
		v52 = bic_r(v10, v50);
		v53 = any(&v52);
		if v53 {
			'b9: {
				v56 = ceq_r(v27, splat(1u32 as u32));
				v57 = and_r(v52, v56);
				v58 = any(&v57);
				if v58 {
					v64 = lda_u32(add64(a0, splat64(8u64 as u64)), v57);
					v65 = add_r(v64, a5);
					v69 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v57, v65), 4);
					v71 = lda_u32(add64(a0, splat64(16u64 as u64)), v57);
					v72 = add64(a0, splat64(12u64 as u64));
					v73 = lda_u32(v72, v57);
					v75 = clt_r(v69, v73);
					v76 = bic_r(v57, v75);
					v77 = lda_u32(v72, v76);
					v79 = add_r(v71, bsl_r(v76, v77, v69));
					v83 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v57, v79), 4);
					v84 = bsl_r(v57, v83, v51);
					v85 = orr_r(v50, v57);
					(v88, v89) = (v85, v84);
					break 'b9;
				} else {
					(v88, v89) = (v50, v51);
					break 'b9;
				}
			}
			v90 = bic_r(v52, v88);
			v91 = any(&v90);
			if v91 {
				'b15: {
					v94 = lda_u32(add64(a0, splat64(8u64 as u64)), v90);
					v95 = add_r(v94, a5);
					v99 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v90, v95), 8);
					v102 = lt64(splat64(9218868437227405312u64 as u64), and_r(v99, splat64(9223372036854775807u64 as u64)));
					v103 = and_r(v90, v102);
					v104 = (9223372036854775808u64 as i64);
					v105 = bic_r(v90, v103);
					v107 = eq64(v99, splat64(9223372036854775808u64 as u64));
					v108 = and_r(v105, v107);
					v110 = bsl_w(v108, splat64(0u64 as u64), v99);
					v112 = lt64s(v110, splat64((0i64 as i64) as u64));
					v113 = bic_r(v105, v112);
					v116 = bsl_w(v105, bsl_w(v113, v110, eor_r(v110, splat64((9223372036854775807i64 as i64) as u64))), splat64(v104 as u64));
					v118 = eq64(v116, splat64(v104 as u64));
					v119 = and_r(v90, v118);
					v120 = bic_r(v90, v118);
					v122 = lda_u32(add64(a0, splat64(24u64 as u64)), v119);
					v123 = any(&v120);
					if v123 {
						v127 = lda_u32(add64(a0, splat64(16u64 as u64)), v120);
						v130 = add64(splat64(a3 as u64), mul64(cat_w(v127, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
						v132 = lda_u32(add64(a0, splat64(12u64 as u64)), v120);
						v134 = lda_u32(add64(a0, splat64(20u64 as u64)), v120);
						v135 = v116;
						v136 = v130;
						(v142, v143, v144, v145) = (v120, 0u32, splat(0u32 as u32), v132);
						'l14: loop {
							'b20: {
								v146 = any(&v142);
								if v146 {
									'b21: {
										v152 = (v143 < 32u32);
										if v152 {
											v156 = bsl_r(v142, clt_r(v144, v145), splat(if v152 { u32::MAX } else { 0 }));
											v159 = v156;
											break 'b21;
										} else {
											v159 = splat(if v152 { u32::MAX } else { 0 });
											break 'b21;
										}
									}
									v160 = v159;
									v161 = and_r(v142, v160);
									v162 = any(&v161);
									if v162 {
										v165 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v144, v145).0[r], vdupq_n_s32(-1))));
										v166 = v136;
										v170 = lda_u64(add64(v166, mul64(cat_w(v165, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v161);
										v173 = lt64s(v170, v135);
										v174 = and_r(v161, v173);
										v175 = bic_r(v161, v173);
										v177 = bsl_r(v174, add_r(v165, splat(1u32 as u32)), v144);
										v178 = bsl_r(v175, v165, v145);
										if v162 {
											v181 = v143.wrapping_add(1u32);
											(v142, v143, v144, v145) = (v161, v181, v177, v178);
											continue 'l14;
										} else {
											v148 = v177;
											break 'b20;
										}
									} else {
										v148 = v144;
										break 'b20;
									}
								} else {
									v148 = v144;
									break 'b20;
								}
							}
							v150 = bsl_r(v120, add_r(v134, v148), v122);
							v139 = v150;
							break 'b15;
						}
					} else {
						v139 = v122;
						break 'b15;
					}
				}
				v140 = bsl_r(v90, v139, v89);
				v61 = v140;
				break 'b8;
			} else {
				v61 = v89;
				break 'b8;
			}
		} else {
			v61 = v51;
			break 'b8;
		}
	}
	return v61;
}

