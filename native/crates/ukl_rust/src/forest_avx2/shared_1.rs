//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `rootWeightsBatchKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i077c20b2330a1a72(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i3e2b4ef2bee374bb(cx, st),
		1 => i80070ea90afd97e5(cx, st),
		_ => 4294967295,
	}
}

/// `bestSplitAndAssignBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c4294c6bdc37924(cx: Cx, k: R<1>) {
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
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: bool;
	let mut v146: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v147: u16;
	let mut v148: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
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
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v200: i32;
	let mut v201: bool;
	let mut v208: R<1>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v221: u64;
	let mut v224: u16;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: u32;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v230: i32;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v604: u32;
	let mut v264: R<1>;
	let mut v262: R<1>;
	let mut v256: bool;
	let mut v610: u32;
	let mut v265: R<2>;
	let mut v266: f32;
	let mut v268: i16;
	let mut v269: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v550: u32;
	let mut v612: u32;
	let mut v615: u32;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: u32;
	let mut v555: R<2>;
	let mut v556: u32;
	let mut v558: u32;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: u32;
	let mut v622: u32;
	let mut v620: u32;
	let mut v616: u32;
	let mut v328: u32;
	let mut v326: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v594: u16;
	let mut v623: u32;
	let mut v625: bool;
	let mut v296: u32;
	let mut v297: R<1>;
	let mut v369: bool;
	let mut v575: R<2>;
	let mut v578: u32;
	let mut v579: R<1>;
	let mut v572: u32;
	let mut v633: bool;
	let mut v628: u32;
	let mut v630: u32;
	let mut v631: bool;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v586: bool;
	let mut v634: bool;
	let mut v334: u32;
	let mut v352: R<2>;
	let mut v356: R<2>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v382: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v389: R<2>;
	let mut v393: R<1>;
	let mut v646: u64;
	let mut v419: R<1>;
	let mut v420: u32;
	let mut v417: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v497: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v657: u32;
	let mut v398: u32;
	let mut v399: R<1>;
	let mut v400: u32;
	let mut v405: u32;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: u32;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v445: R<1>;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v452: R<2>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v660: u16;
	let mut v661: u32;
	let mut v662: u32;
	let mut v678: u32;
	let mut v679: u32;
	let mut v426: R<1>;
	let mut v455: u32;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v663: i32;
	let mut v668: R<1>;
	let mut v669: R<2>;
	let mut v671: R<2>;
	let mut v672: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v680: R<2>;
	let mut v681: R<1>;
	let mut v911: R<1>;
	let mut v972: u64;
	let mut v431: R<1>;
	let mut v432: u32;
	let mut v457: u64;
	let mut v458: R<2>;
	let mut v460: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v912: bool;
	let mut v978: u32;
	let mut v976: u32;
	let mut v465: u32;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: bool;
	let mut v717: R<2>;
	let mut v719: R<2>;
	let mut v721: R<1>;
	let mut v722: R<2>;
	let mut v725: R<2>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<2>;
	let mut v747: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v693: u32;
	let mut v694: i32;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: u32;
	let mut v699: R<2>;
	let mut v700: u32;
	let mut v702: u32;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: u32;
	let mut v709: bool;
	let mut v918: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v790: u32;
	let mut v791: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v797: R<2>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v803: R<1>;
	let mut v804: R<2>;
	let mut v805: R<1>;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: bool;
	let mut v925: R<1>;
	let mut v929: R<1>;
	let mut v930: R<2>;
	let mut v915: u32;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v989: R<1>;
	let mut v991: R<1>;
	let mut v993: R<1>;
	let mut v995: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v772: bool;
	let mut v823: R<2>;
	let mut v818: u32;
	let mut v819: u32;
	let mut v820: bool;
	let mut v938: R<1>;
	let mut v945: bool;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<2>;
	let mut v778: R<1>;
	let mut v779: R<2>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v832: bool;
	let mut v902: u16;
	let mut v947: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: bool;
	let mut v835: R<2>;
	let mut v954: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v961: R<1>;
	let mut v847: R<2>;
	let mut v852: bool;
	let mut v860: R<1>;
	let mut v863: R<2>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: u32;
	let mut v868: R<1>;
	let mut v871: R<1>;
	let mut v876: R<2>;
	let mut v877: R<1>;
	let mut v880: R<2>;
	let mut v885: R<2>;
	let mut v887: R<1>;
	let mut v890: R<2>;
	let mut v891: R<1>;
	let mut v895: R<1>;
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
					v208 = { let b = bits(&v182); let x = (v148 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					(((v40.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words1(v208)[last(&v182)] as u32));
					v211 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v182, 8);
					{ let i = words1(iota(0)); stj_u32(v182, v208, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v214 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v182, splat(v148 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
							v236 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v234.0[r]), vreinterpretq_s32_u32(splat(v200 as u32).0[r]))));
							v237 = and_r(v9, v236);
							v238 = any(&v237);
							if v238 {
								'b45: {
									if v133 {
										v264 = splat(1u32 as u32);
										break 'b45;
									} else {
										v262 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v168 as u64))) as *const u32, v233.0[r], v237.0[r])));
										v264 = v262;
										break 'b45;
									}
								}
								'b61: {
									v265 = fla((fp as u64).wrapping_add(30208), 4);
									v266 = f32::from_bits(2139095040u32 as u32);
									{ let v = splat(v266.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v237, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v268 = ((-1i64 as i32) as i16);
									v269 = fla((fp as u64).wrapping_add(30976), 12);
									zrob((fp as u64).wrapping_add(30976), &v237, 12);
									zro(at((fp as u64).wrapping_add(30976), iota(0), 12), &v237, 8);
									{ let i = words1(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30976)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v273 = fla((fp as u64).wrapping_add(30980), 12);
									{ let i = words1(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30980)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v275 = fla((fp as u64).wrapping_add(30984), 12);
									{ let i = words1(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30984)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v277 = fla((fp as u64).wrapping_add(31488), 12);
									zrob((fp as u64).wrapping_add(31488), &v237, 12);
									zro(at((fp as u64).wrapping_add(31488), iota(0), 12), &v237, 8);
									{ let i = words1(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31488)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v281 = fla((fp as u64).wrapping_add(31492), 12);
									{ let i = words1(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31492)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v283 = fla((fp as u64).wrapping_add(31496), 12);
									{ let i = words1(iota(0)); stj_u32(v237, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31496)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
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
														v310 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v307.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v311 = and_r(v287, v310);
														v312 = bic_r(v287, v311);
														v313 = fla((fp as u64).wrapping_add(32768), 4);
														v314 = lda_u32(v305, v312);
														{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = v314; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v312.0[r], v.0[r], o)); } }
														v316 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
														v317 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
														v319 = ({ let w0 = words1(v316); let w1 = words1(v317); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v320 = and_r(v312, v319);
														v321 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
														{ let v = v321; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v320, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
											v343 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v326.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v344 = and_r(v287, v343);
											v345 = any(&v344);
											if v345 {
												v352 = add64(splat64(v165 as u64), mul64(sx64(mul_r(v234, splat(((v158 as i32)) as u32))), splat64(32u64 as u64)));
												v356 = add64(v352, mul64(cat_w(v326, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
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
											v373 = bsl_r(v237, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v292.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v369 { u32::MAX } else { 0 }));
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
												{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v386.0[r], v.0[r], o)); } }
												if v387 {
													v419 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
													v420 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v386) as u64 * 4)) as *const u32).read_unaligned();
													if ((v420 < v69)) {
														(v395, v396, v397) = (v386, splat(0u32 as u32), v39);
														'l118: loop {
															v398 = v106.wrapping_mul(v69);
															v399 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
															v400 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v395) as u64 * 4)) as *const u32).read_unaligned();
															v405 = (((base_on(&v395, (v12.wrapping_add((((v398.wrapping_add(v400) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v408 = ceq_r(splat(v405 as u32), v292);
															v409 = and_r(v395, v408);
															v410 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
															v411 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v409) as u64 * 4)) as *const u32).read_unaligned();
															v412 = bsl_r(v409, splat(v411 as u32), v396);
															v413 = orr_r(v397, v409);
															v414 = bic_r(v395, v413);
															v415 = any(&v414);
															if v415 {
																v426 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
																{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = add_r(v426, splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v414.0[r], v.0[r], o)); } }
																if v415 {
																	v431 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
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
												v439 = { let b = bits(&v386); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v440 = bsl_r(v386, v439, splat(4294967295u32 as u32));
												v445 = mul_r(add_r(mul_r(add_r(splat(v161 as u32), v233), splat(v69 as u32)), v417), splat(16u32 as u32));
												v448 = add64(splat64(v16 as u64), mul64(cat_w(v445, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v449 = mul_r(v440, splat(16u32 as u32));
												v452 = add64(splat64(v19 as u64), mul64(cat_w(v449, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												if v387 {
													v455 = 0u32;
													'l138: loop {
														v457 = ((v455 as u64)).wrapping_mul(4u64);
														v458 = add64(v452, splat64(v457 as u64));
														v460 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v16 as u64)).wrapping_add((v457 as u64))) as *const u32, v445.0[r], v386.0[r])));
														{ let i = words1(v449); stj_u32(v386, v460, |j| ((0u64.wrapping_add((v19 as u64)).wrapping_add((v457 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
										v476 = add64(v473, mul64(cat_w(v233, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										v477 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
										sta_u32(v476, v237, v477);
										sta_u16(add64(v476, splat64(4u64 as u64)), v237, v293);
										sta_u16(add64(v476, splat64(6u64 as u64)), v237, v294);
										cpy(l64(add64(v476, splat64(8u64 as u64))), at((fp as u64).wrapping_add(30976), iota(0), 12), &v237, 12);
										cpy(l64(add64(v476, splat64(20u64 as u64))), at((fp as u64).wrapping_add(31488), iota(0), 12), &v237, 12);
										sta_u32(add64(v476, splat64(32u64 as u64)), v237, v264);
										sta_u32(add64(v476, splat64(36u64 as u64)), v237, v393);
										v491 = fla((fp as u64).wrapping_add(32768), 4);
										zrob((fp as u64).wrapping_add(32768), &v237, 4);
										{ let i = words1(iota(0)); stj_u16(v237, splat(v268 as i32 as u32), |j| (((fp as u64).wrapping_add(32768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v494 = fla((fp as u64).wrapping_add(32770), 4);
										{ let i = words1(iota(0)); stj_u16(v237, splat(v268 as i32 as u32), |j| (((fp as u64).wrapping_add(32770)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
											v531 = ceq_r(v524, R([vdupq_n_u32(0); 1]));
											v532 = and_r(v237, v531);
											v533 = any(&v532);
											if v533 {
												v536 = ld_u32(((fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v537 = ld_u32(((fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v538 = { let w0 = words1(v536); let w1 = words1(v537); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v540 = bsl_r(v532, v538, v227);
												v541 = ld_u32(((fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v542 = ld_u32(((fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v544 = bsl_r(v532, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v541.0[r]), vreinterpretq_s32_u32(v542.0[r])))), v228);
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
										{ let v = splat(v556 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v9, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v558 = bits(&v553) as u32;
										v562 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v558 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v179.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										v563 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
										v564 = (((fp as u64).wrapping_add(30208).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
										if v238 {
											'b84: {
												v567 = and_r(v237, v552);
												v568 = bic_r(v237, v552);
												v569 = any(&v567);
												if v569 {
													v575 = add64(splat64(v171 as u64), cat_w(v233, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v233); stj_u8(v567, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v578 = v229.wrapping_add(0u32);
													v579 = add_r(splat(v578 as u32), v562);
													{ let i = words1(v579); stj_u16(v567, v233, |j| ((0u64.wrapping_add((v30 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													break 'b84;
												} else {
													break 'b84;
												}
											}
											v586 = any(&v568);
											if v586 {
												{ let i = words1(v233); stj_u8(v568, splat(0u8 as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v668 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v663 as u32), v108), splat(0xffff)).0[r])))))), splat(0xffff));
											v669 = cat_w(v668, R([vdupq_n_u32(0); 1]));
											v671 = add64(splat64(v170 as u64), mul64(v669, splat64(8u64 as u64)));
											v672 = v668;
											v674 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v672.0[r]), vreinterpretq_s32_u32(splat(v200 as u32).0[r]))));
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
															{ let i = words1(v668); stj_u32(v713, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v668); stj_u32(v713, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
															{ let i = words1(v668); stj_u32(v754, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v668); stj_u32(v754, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
														v781 = { let w0 = words1(v778); let w1 = words1(v780); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v783 = bsl_r(v755, v781, splat(0u32 as u32));
														v784 = ld_u32(((fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v785 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v787 = bsl_r(v755, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v784.0[r]), vreinterpretq_s32_u32(v785.0[r])))), splat(if false { u32::MAX } else { 0 }));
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
											v693 = { let v = words1(v689); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v694 = (v693 as i32);
											v696 = ceq_r(v690, R([vdupq_n_u32(0); 1]));
											v697 = and_r(v9, v696);
											v698 = bits(&v697) as u32;
											v699 = fla((fp as u64).wrapping_add(32768), 4);
											v700 = (v698.count_ones() as u32);
											{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = splat(v700 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v9.0[r], v.0[r], o)); } }
											v702 = bits(&v697) as u32;
											v706 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v702 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v179.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v707 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(8 * r))));
											v708 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											v709 = any(&v697);
											if v709 {
												'b179: {
													v790 = v661.wrapping_add(0u32);
													v791 = add_r(splat(v790 as u32), v706);
													v793 = clt_r(v791, splat(v240 as u32));
													v794 = and_r(v697, v793);
													v795 = bic_r(v697, v793);
													v797 = mul64(cat_w(v791, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
													v799 = ld_u16(base_on(&v794, 0u64.wrapping_add((v30 as u64))), ix_on(v794, v791), 2);
													v800 = v799;
													v803 = bsl_r(v795, add_r(splat(v148 as u32), sub_r(v791, splat(v240 as u32))), v800);
													v804 = add64(splat64(v177 as u64), v797);
													v805 = and_r(v803, splat(0xffff));
													{ let i = words1(v791); stj_u16(v697, v805, |j| ((0u64.wrapping_add((v177 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words1(v791); stj_u16(v697, v668, |j| ((0u64.wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v809 = add_r(splat(1u32 as u32), v791);
													v811 = clt_r(v809, splat(255u32 as u32));
													v812 = and_r(v697, v811);
													v813 = bic_r(v697, v811);
													v814 = any(&v812);
													if v814 {
														v823 = add64(splat64(v171 as u64), cat_w(v803, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v803); stj_u8(v812, and_r(v809, splat(0xff)), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words1(v809); stj_u16(v812, v805, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b179;
													} else {
														break 'b179;
													}
												}
												'b190: {
													v832 = any(&v813);
													if v832 {
														v835 = add64(splat64(v171 as u64), cat_w(v803, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v803); stj_u8(v813, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												'b197: {
													v841 = ceq_r(v691, R([vdupq_n_u32(0); 1]));
													v842 = and_r(v697, v841);
													v843 = bic_r(v697, v841);
													v844 = any(&v842);
													if v844 {
														{ let i = words1(v668); stj_u32(v842, v672, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v847 = add64(v671, splat64(4u64 as u64));
														{ let i = words1(v668); stj_u32(v842, v803, |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b197;
													} else {
														break 'b197;
													}
												}
												'b200: {
													v852 = any(&v843);
													if v852 {
														{ let i = words1(v668); stj_u32(v843, v803, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words1(v668); stj_u32(v843, v672, |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
												v868 = R(core::array::from_fn::<_, 1, _>(|r| vclzq_u32(v692.0[r])));
												v871 = bsl_r(v866, sub_r(splat(31u32 as u32), v868), splat(v867 as u32));
												sta_u32(v863, v697, add_r(v692, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v871.0[r], vdupq_n_u32(31))))))));
												v876 = add64(v671, splat64(4u64 as u64));
												v877 = ld_u32((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v697, v668), 8);
												v880 = add64(splat64(v168 as u64), mul64(sx64(v877), splat64(4u64 as u64)));
												sta_u32(v880, v697, add_r(v692, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v871.0[r], vdupq_n_u32(31))))))));
												v885 = fla((fp as u64).wrapping_add(34560), 4);
												zrob((fp as u64).wrapping_add(34560), &v697, 4);
												v887 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v697, v668), 8);
												{ let i = words1(iota(0)); stj_u16(v697, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v887.0[r])))))), |j| (((fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v890 = fla((fp as u64).wrapping_add(34562), 4);
												v891 = ld_u32((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v697, v668), 8);
												{ let i = words1(iota(0)); stj_u16(v697, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v891.0[r])))))), |j| (((fp as u64).wrapping_add(34562)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
							{ let v = v681; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v9, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v911 = v9;
							'l141: loop {
								'b164: {
									v912 = any(&v911);
									if v912 {
										v918 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
										v920 = clt_r(v918, splat(v240 as u32));
										v921 = and_r(v911, v920);
										v922 = any(&v921);
										if v922 {
											v925 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
											v929 = ld_u16((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v921, v925), 2);
											v930 = cat_w(v929, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v929); stj_u8(v921, splat(0u8 as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words1(v929); stj_u32(v921, splat(0u32 as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v922 {
												v938 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
												{ let v = add_r(v938, splat(8u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v921, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
								{ let v = splat(v915 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v9, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								(v943, v944) = (v9, v681);
								'l176: loop {
									v945 = any(&v943);
									if v945 {
										v947 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(8 * r))));
										v949 = clt_r(v944, v947);
										v950 = and_r(v943, v949);
										v951 = any(&v950);
										if v951 {
											v954 = add_r(v944, splat(1u32 as u32));
											{ let i = words1(v954); stj_u16(v950, splat(0u16 as u32), |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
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
							{ let b = bits(&v182); let xs = words1(splat(1u32 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r | x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v182); let xs = words1(splat(v610 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v182); let xs = words1(splat(v148 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v182); let xs = words1(splat(v604 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `categoricalBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e0f658f5c5252dc(cx: Cx, k: R<1>) {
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
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	'b5: {
		v1 = k;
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
	v47 = and_r(v1, v46);
	v48 = bic_r(v1, v47);
	v49 = any(&v48);
	if v49 {
		v52 = mul64(cat_w(v44, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v54 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(8 * r), v48.0[r])));
		v55 = add64(splat64(v5 as u64), v52);
		v57 = clt_r(v54, splat(v13 as u32));
		v58 = bic_r(v48, v57);
		v59 = bsl_r(v58, splat(v13 as u32), v54);
		v63 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v59.0[r], v48.0[r])));
		{ let v: R<1> = v63; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v48.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(529, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f44858567eca6af(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v19: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v538: R<1>;
	let mut v543: R<1>;
	let mut v550: R<2>;
	let mut v573: R<1>;
	let mut v554: u32;
	let mut v555: R<1>;
	let mut v574: R<1>;
	let mut v579: R<1>;
	let mut v582: R<2>;
	let mut v583: R<1>;
	let mut v558: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v591: u32;
	v19 = R([vdupq_n_u32(u32::MAX); 1]);
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v73 = (st.add(320) as *const u32).read_unaligned();
	v110 = (st.add(336) as *const u32).read_unaligned();
	v112 = (st.add(352) as *const R<1>).read_unaligned();
	v113 = (st.add(384) as *const R<1>).read_unaligned();
	v121 = (st.add(416) as *const R<1>).read_unaligned();
	v126 = (st.add(448) as *const R<1>).read_unaligned();
	v127 = (st.add(480) as *const R<1>).read_unaligned();
	v128 = (st.add(512) as *const bool).read_unaligned();
	v135 = (st.add(528) as *const R<1>).read_unaligned();
	v136 = (st.add(560) as *const R<1>).read_unaligned();
	if ((v73 == 1u32)) {
		if v128 {
			v538 = mul_r(splat(2u32 as u32), v121);
			{ let i = words1(v538); stj_u32(v127, v135, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v543 = add_r(v538, splat(1u32 as u32));
			{ let i = words1(v543); stj_u32(v127, v136, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v535 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v536 = any(&v535);
		if v536 {
			'b11: {
				v550 = fla((fp as u64).wrapping_add(19200), 4);
				{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v535, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				if v536 {
					if ((0u32 < v73)) {
						(v554, v555) = (0u32, splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v558 = mul_r(splat(2u32 as u32), add_r(splat(v554.wrapping_mul(v110) as u32), v112));
							v562 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v558.0[r], v535.0[r])));
							v563 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v555.0[r], v562.0[r])));
							v564 = add_r(v558, splat(1u32 as u32));
							v568 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v564.0[r], v535.0[r])));
							v569 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(8 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v569.0[r], v568.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v535, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							if v536 {
								v591 = v554.wrapping_add(1u32);
								if v536 {
									if ((v591 < v73)) {
										(v554, v555) = (v591, v563);
										continue 'l12;
									} else {
										v573 = v563;
										break 'b11;
									}
								} else {
									v573 = v563;
									break 'b11;
								}
							} else {
								v573 = v563;
								break 'b11;
							}
						}
					} else {
						v573 = splat(f32::from_bits(0u32).to_bits());
						break 'b11;
					}
				} else {
					v573 = splat(f32::from_bits(0u32).to_bits());
					break 'b11;
				}
			}
			v574 = mul_r(splat(2u32 as u32), v121);
			{ let i = words1(v574); stj_u32(v535, v573, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v579 = add_r(v574, splat(1u32 as u32));
			v582 = add64(splat64(v32 as u64), mul64(cat_w(v579, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v583 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(8 * r))));
			{ let i = words1(v579); stj_u32(v535, v583, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13d773f987cc93c0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u16;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	'b3: {
		v1 = k;
		v11 = 0u16;
		v13 = mul_r(a1, a2);
		v14 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-5))));
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = a1;
		v22 = { let w0 = words1(v17); let w1 = words1(and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(v17, v23), splat(0xffff));
		v29 = ceq_r(v26, splat((0i64 as i32) as u32));
		v30 = and_r(v1, v29);
		v31 = bic_r(v1, v29);
		v32 = any(&v30);
		if v32 {
			v37 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v30.0[r])));
			v38 = v23;
			v40 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v37.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))));
			v42 = cge_r(v38, splat(32u32 as u32));
			v43 = bic_r(v30, v42);
			v48 = and_r(and_r(v40, bsl_r(v43, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v38.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat(v11 as u32);
			break 'b3;
		}
	}
	'b6: {
		v52 = any(&v31);
		if v52 {
			v57 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v31.0[r])));
			v58 = v23;
			v60 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))));
			v62 = cge_r(v58, splat(32u32 as u32));
			v63 = bic_r(v31, v62);
			v69 = and_r(and_r(v60, bsl_r(v63, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v70 = add_r(v14, splat(1u32 as u32));
			v74 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v70.0[r], v31.0[r])));
			v75 = v26;
			v76 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v74.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32)))));
			v78 = cge_r(v75, splat(32u32 as u32));
			v79 = bic_r(v31, v78);
			v87 = bsl_r(v31, and_r(orr_r(v69, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v76, bsl_r(v79, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v75.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31))))))), splat(0xffff)), v51);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v51;
			break 'b6;
		}
	}
	return v90;
}

/// `emitFlatTreesBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1417c5aa4a1585aa(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v226: u64;
	let mut v227: u32;
	let mut v230: u64;
	let mut v232: u32;
	let mut v236: u32;
	let mut v237: u32;
	let mut v454: u64;
	let mut v455: u64;
	let mut v457: u64;
	let mut v460: u32;
	let mut v462: u64;
	let mut v464: u64;
	let mut v466: u32;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: u32;
	let mut v217: i32;
	let mut v218: u32;
	let mut v238: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v243: u64;
	let mut v247: u64;
	let mut v250: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v260: u32;
	let mut v263: u64;
	let mut v265: u64;
	let mut v266: u32;
	let mut v470: u64;
	let mut v471: i16;
	let mut v488: u8;
	let mut v489: u32;
	let mut v270: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v276: u32;
	let mut v281: u32;
	let mut v283: u32;
	let mut v286: u32;
	let mut v289: u32;
	let mut v295: i32;
	let mut v309: i32;
	let mut v297: u64;
	let mut v299: u64;
	let mut v302: u32;
	let mut v305: u8;
	let mut v476: u64;
	let mut v479: u64;
	let mut v481: i16;
	let mut v482: u32;
	let mut v483: u64;
	let mut v484: u32;
	let mut v311: u64;
	let mut v313: u64;
	let mut v315: u32;
	let mut v318: u32;
	let mut v322: u64;
	let mut v323: i32;
	let mut v326: u32;
	let mut v330: u64;
	let mut v331: i32;
	let mut v492: u32;
	let mut v493: i16;
	let mut v495: u32;
	let mut v498: u64;
	let mut v499: u64;
	let mut v501: u64;
	let mut v502: u32;
	let mut v547: u64;
	let mut v548: u64;
	let mut v553: u64;
	let mut v558: u32;
	let mut v560: u32;
	let mut v561: u32;
	let mut v562: u32;
	let mut v563: u64;
	let mut v564: u64;
	let mut v565: i32;
	let mut v569: u64;
	let mut v570: u64;
	let mut v571: i32;
	let mut v575: f32;
	let mut v576: f32;
	let mut v577: f32;
	let mut v578: u32;
	let mut v581: u64;
	let mut v582: f32;
	let mut v588: u64;
	let mut v589: f32;
	let mut v595: u64;
	let mut v334: i16;
	let mut v351: bool;
	let mut v352: u32;
	let mut v526: bool;
	let mut v507: u64;
	let mut v508: i16;
	let mut v339: u64;
	let mut v342: u64;
	let mut v344: i16;
	let mut v345: u32;
	let mut v346: u64;
	let mut v347: u32;
	let mut v527: u8;
	let mut v513: u64;
	let mut v514: i16;
	let mut v354: u32;
	let mut v355: i16;
	let mut v357: u32;
	let mut v360: u64;
	let mut v361: u64;
	let mut v363: u64;
	let mut v364: u32;
	let mut v406: u64;
	let mut v407: u64;
	let mut v412: u64;
	let mut v417: u32;
	let mut v419: u32;
	let mut v420: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v423: i32;
	let mut v425: f32;
	let mut v426: u64;
	let mut v427: i32;
	let mut v429: f32;
	let mut v430: f32;
	let mut v431: u32;
	let mut v434: u64;
	let mut v440: u64;
	let mut v443: u32;
	let mut v447: u64;
	let mut v519: u64;
	let mut v520: i32;
	let mut v521: u64;
	let mut v522: i32;
	let mut v369: u64;
	let mut v370: i16;
	let mut v530: u64;
	let mut v531: i32;
	let mut v532: u64;
	let mut v533: i32;
	let mut v375: u64;
	let mut v376: i16;
	let mut v538: u64;
	let mut v539: i32;
	let mut v540: u64;
	let mut v541: i32;
	let mut v381: u64;
	let mut v382: i32;
	let mut v383: u64;
	let mut v384: i32;
	let mut v389: u64;
	let mut v390: i32;
	let mut v391: u64;
	let mut v392: i32;
	let mut v397: u64;
	let mut v398: i32;
	let mut v399: u64;
	let mut v400: i32;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 1]);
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
					'b28: {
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
							'b25: {
								v187 = (fp as u64).wrapping_add(20992);
								v188 = (v178 as u64);
								v190 = v12.wrapping_add(v188.wrapping_mul(40u64));
								core::ptr::copy((v190 as u64) as *const u8, (v187 as u64) as *mut u8, 40);
								v192 = (fp as u64).wrapping_add(20996);
								v193 = (((v192 as u64)) as *const i16).read_unaligned();
								v197 = (((v8.wrapping_add((((v193 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v199 = (((v197 & 65535u32)) as u16);
								v202 = (((v197.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v205 = (((v197.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v206 = (fp as u64).wrapping_add(20998);
								v207 = (((v206 as u64)) as *const i16).read_unaligned();
								v208 = (v207 as u32);
								if ((((v205 as u32)) == 2u32)) {
									'b30: {
										v221 = v111.wrapping_add(v170);
										v222 = (((v109 as u64)) as *const u32).read_unaligned();
										v224 = v222.wrapping_add(v170).wrapping_mul(16u32);
										v225 = (fp as u64).wrapping_add(23808);
										v226 = (fp as u64).wrapping_add(21028);
										v227 = (((v226 as u64)) as *const u32).read_unaligned();
										(((v225 as u64)) as *mut u32).write_unaligned(v227.wrapping_mul(16u32));
										v230 = (fp as u64).wrapping_add(24064);
										(((v230 as u64)) as *mut u32).write_unaligned(0u32);
										v232 = (((v230 as u64)) as *const u32).read_unaligned();
										if ((v232 < 16u32)) {
											'l29: loop {
												v270 = (((v230 as u64)) as *const u32).read_unaligned();
												v274 = v18.wrapping_add((((v224.wrapping_add(v270) as u64)).wrapping_mul(4u64)));
												v275 = (((v225 as u64)) as *const u32).read_unaligned();
												v276 = (((v230 as u64)) as *const u32).read_unaligned();
												v281 = (((v13.wrapping_add((((v275.wrapping_add(v276) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												(((v274 as u64)) as *mut u32).write_unaligned(v281);
												v283 = (((v230 as u64)) as *const u32).read_unaligned();
												(((v230 as u64)) as *mut u32).write_unaligned(v283.wrapping_add(1u32));
												v286 = (((v230 as u64)) as *const u32).read_unaligned();
												if ((v286 < 16u32)) {
													continue 'l29;
												} else {
													break 'b30;
												}
											}
										} else {
											break 'b30;
										}
									}
									v289 = v170.wrapping_add(1u32);
									(v236, v237) = (v221, v289);
									break 'b25;
								} else {
									(v236, v237) = (v208, v170);
									break 'b25;
								}
							}
							'b40: {
								v238 = v171.wrapping_add(1u32);
								v239 = (fp as u64).wrapping_add(23808);
								v240 = (((v83 as u64)) as *const u32).read_unaligned();
								(((v239 as u64)) as *mut u32).write_unaligned(v240.wrapping_add(v171));
								v243 = (fp as u64).wrapping_add(24064);
								(((v243 as u64)) as *mut i32).write_unaligned(((v105.wrapping_add(v171) as i32)));
								v247 = (fp as u64).wrapping_add(24320);
								core::ptr::write_bytes((v247 as u64) as *mut u8, 0, 16);
								(((v247 as u64)) as *mut u16).write_unaligned(v199);
								v250 = (fp as u64).wrapping_add(24322);
								(((v250 as u64)) as *mut u8).write_unaligned(v202);
								v252 = (fp as u64).wrapping_add(24323);
								(((v252 as u64)) as *mut u8).write_unaligned(v205);
								v254 = (fp as u64).wrapping_add(24324);
								(((v254 as u64)) as *mut u32).write_unaligned(v236);
								v256 = (fp as u64).wrapping_add(24328);
								(((v256 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v258 = (fp as u64).wrapping_add(24332);
								(((v258 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v260 = (((v239 as u64)) as *const u32).read_unaligned();
								v263 = v16.wrapping_add((((v260 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v247 as u64) as *const u8, (v263 as u64) as *mut u8, 16);
								v265 = v27.wrapping_add(v176);
								v266 = (((v239 as u64)) as *const u32).read_unaligned();
								(((v265 as u64)) as *mut u32).write_unaligned(v266);
								if ((v169 == 1u32)) {
									v295 = (((v243 as u64)) as *const i32).read_unaligned();
									v309 = v295;
									break 'b40;
								} else {
									v297 = (fp as u64).wrapping_add(24832);
									v299 = (v174.wrapping_sub(1u32) as u64);
									v302 = (((v27.wrapping_add(v299.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									(((v297 as u64)) as *mut u32).write_unaligned(v302);
									v305 = (((v29.wrapping_add(v299) as u64)) as *const u8).read_unaligned();
									if ((((v305 as u32)) == 1u32)) {
										v318 = (((v297 as u64)) as *const u32).read_unaligned();
										v322 = v16.wrapping_add((((v318 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										v323 = (((v243 as u64)) as *const i32).read_unaligned();
										(((v322 as u64)) as *mut i32).write_unaligned(v323);
										v309 = v172;
										break 'b40;
									} else {
										v326 = (((v297 as u64)) as *const u32).read_unaligned();
										v330 = v16.wrapping_add((((v326 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										v331 = (((v243 as u64)) as *const i32).read_unaligned();
										(((v330 as u64)) as *mut i32).write_unaligned(v331);
										v309 = v172;
										break 'b40;
									}
								}
							}
							'b53: {
								(((v182 as u64)) as *mut u8).write_unaligned(1u8);
								v311 = (fp as u64).wrapping_add(24832);
								v313 = v14.wrapping_add(v188.wrapping_mul(4u64));
								core::ptr::copy((v313 as u64) as *const u8, (v311 as u64) as *mut u8, 4);
								v315 = v181.wrapping_add(1u32);
								if ((v315 < v157)) {
									v334 = (((v311 as u64)) as *const i16).read_unaligned();
									if ((((v334 as i32)) >= (0i64 as i32))) {
										v339 = (fp as u64).wrapping_add(25600);
										v342 = v156.wrapping_add((((v315 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v342 as u64) as *const u8, (v339 as u64) as *mut u8, 8);
										v344 = (((v311 as u64)) as *const i16).read_unaligned();
										v345 = (v344 as u32);
										v346 = (fp as u64).wrapping_add(25604);
										v347 = (((v346 as u64)) as *const u32).read_unaligned();
										if ((v345 < v347)) {
											v354 = (((v339 as u64)) as *const u32).read_unaligned();
											v355 = (((v311 as u64)) as *const i16).read_unaligned();
											v357 = v354.wrapping_add(((v355 as u32)));
											v360 = v12.wrapping_add((((v357 as u64)).wrapping_mul(40u64)));
											v361 = (fp as u64).wrapping_add(27648);
											core::ptr::copy((v360 as u64) as *const u8, (v361 as u64) as *mut u8, 40);
											v363 = (fp as u64).wrapping_add(27680);
											v364 = (((v363 as u64)) as *const u32).read_unaligned();
											if ((v364 == 0u32)) {
												(v351, v352) = (false, v357);
												break 'b53;
											} else {
												v369 = (fp as u64).wrapping_add(27652);
												v370 = (((v369 as u64)) as *const i16).read_unaligned();
												if ((((v370 as i32)) < (0i64 as i32))) {
													(v351, v352) = (false, v357);
													break 'b53;
												} else {
													v375 = (fp as u64).wrapping_add(27654);
													v376 = (((v375 as u64)) as *const i16).read_unaligned();
													if ((((v376 as i32)) < (0i64 as i32))) {
														(v351, v352) = (false, v357);
														break 'b53;
													} else {
														v381 = (fp as u64).wrapping_add(27664);
														v382 = (((v381 as u64)) as *const i32).read_unaligned();
														v383 = (fp as u64).wrapping_add(27676);
														v384 = (((v383 as u64)) as *const i32).read_unaligned();
														if ((v382.wrapping_add(v384) == (0i64 as i32))) {
															(v351, v352) = (false, v357);
															break 'b53;
														} else {
															v389 = (fp as u64).wrapping_add(27656);
															v390 = (((v389 as u64)) as *const i32).read_unaligned();
															v391 = (fp as u64).wrapping_add(27668);
															v392 = (((v391 as u64)) as *const i32).read_unaligned();
															if ((v390.wrapping_add(v392) == (0i64 as i32))) {
																(v351, v352) = (false, v357);
																break 'b53;
															} else {
																v397 = (fp as u64).wrapping_add(27660);
																v398 = (((v397 as u64)) as *const i32).read_unaligned();
																v399 = (fp as u64).wrapping_add(27672);
																v400 = (((v399 as u64)) as *const i32).read_unaligned();
																if ((v398.wrapping_add(v400) == (0i64 as i32))) {
																	(v351, v352) = (false, v357);
																	break 'b53;
																} else {
																	(v351, v352) = (true, v357);
																	break 'b53;
																}
															}
														}
													}
												}
											}
										} else {
											(v351, v352) = (false, 0u32);
											break 'b53;
										}
									} else {
										(v351, v352) = (false, 0u32);
										break 'b53;
									}
								} else {
									(v351, v352) = (false, 0u32);
									break 'b53;
								}
							}
							if v351 {
								v406 = (v169 as u64);
								v407 = v406.wrapping_mul(4u64);
								(((v26.wrapping_add(v407) as u64)) as *mut u32).write_unaligned(v352);
								(((v27.wrapping_add(v407) as u64)) as *mut u32).write_unaligned(0u32);
								v412 = v28.wrapping_add(v406);
								(((v412 as u64)) as *mut u8).write_unaligned(((v315 as u8)));
								(((v29.wrapping_add(v406) as u64)) as *mut u8).write_unaligned(0u8);
								v417 = v169.wrapping_add(1u32);
								(v214, v215, v216, v217, v218) = (v417, v237, v238, v309, v173);
								break 'b28;
							} else {
								v419 = v173.wrapping_add(1u32);
								v420 = (((v106 as u64)) as *const u32).read_unaligned();
								v421 = v420.wrapping_add(v173);
								v422 = (fp as u64).wrapping_add(21000);
								v423 = (((v422 as u64)) as *const i32).read_unaligned();
								v425 = (((v423 as f32)) * f32::from_bits(813694976u32));
								v426 = (fp as u64).wrapping_add(21004);
								v427 = (((v426 as u64)) as *const i32).read_unaligned();
								v429 = (((v427 as f32)) * f32::from_bits(813694976u32));
								v430 = (v425 + v429);
								v431 = v421.wrapping_mul(2u32);
								v434 = v17.wrapping_add((((v431 as u64)).wrapping_mul(4u64)));
								(((v434 as u64)) as *mut f32).write_unaligned(((v425 / v430)));
								v440 = v17.wrapping_add((((v431.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v440 as u64)) as *mut f32).write_unaligned(((v429 / v430)));
								v443 = (((v239 as u64)) as *const u32).read_unaligned();
								v447 = v16.wrapping_add((((v443 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
								(((v447 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v214, v215, v216, v217, v218) = (v169, v237, v238, v309, v419);
								break 'b28;
							}
						} else {
							if ((v184 == 1u32)) {
								'b35: {
									v454 = (fp as u64).wrapping_add(20992);
									v455 = (v178 as u64);
									v457 = v12.wrapping_add(v455.wrapping_mul(40u64));
									core::ptr::copy((v457 as u64) as *const u8, (v454 as u64) as *mut u8, 40);
									v460 = (((v27.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
									(((v182 as u64)) as *mut u8).write_unaligned(2u8);
									v462 = (fp as u64).wrapping_add(22528);
									v464 = v14.wrapping_add(v455.wrapping_mul(4u64));
									core::ptr::copy((v464 as u64) as *const u8, (v462 as u64) as *mut u8, 4);
									v466 = v181.wrapping_add(1u32);
									if ((v466 < v157)) {
										v470 = (fp as u64).wrapping_add(22530);
										v471 = (((v470 as u64)) as *const i16).read_unaligned();
										if ((((v471 as i32)) >= (0i64 as i32))) {
											v476 = (fp as u64).wrapping_add(23296);
											v479 = v156.wrapping_add((((v466 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v479 as u64) as *const u8, (v476 as u64) as *mut u8, 8);
											v481 = (((v470 as u64)) as *const i16).read_unaligned();
											v482 = (v481 as u32);
											v483 = (fp as u64).wrapping_add(23300);
											v484 = (((v483 as u64)) as *const u32).read_unaligned();
											if ((v482 < v484)) {
												'b54: {
													v492 = (((v476 as u64)) as *const u32).read_unaligned();
													v493 = (((v470 as u64)) as *const i16).read_unaligned();
													v495 = v492.wrapping_add(((v493 as u32)));
													v498 = v12.wrapping_add((((v495 as u64)).wrapping_mul(40u64)));
													v499 = (fp as u64).wrapping_add(27648);
													core::ptr::copy((v498 as u64) as *const u8, (v499 as u64) as *mut u8, 40);
													v501 = (fp as u64).wrapping_add(27680);
													v502 = (((v501 as u64)) as *const u32).read_unaligned();
													if ((v502 == 0u32)) {
														v526 = false;
														break 'b54;
													} else {
														v507 = (fp as u64).wrapping_add(27652);
														v508 = (((v507 as u64)) as *const i16).read_unaligned();
														if ((((v508 as i32)) < (0i64 as i32))) {
															v526 = false;
															break 'b54;
														} else {
															v513 = (fp as u64).wrapping_add(27654);
															v514 = (((v513 as u64)) as *const i16).read_unaligned();
															if ((((v514 as i32)) < (0i64 as i32))) {
																v526 = false;
																break 'b54;
															} else {
																v519 = (fp as u64).wrapping_add(27664);
																v520 = (((v519 as u64)) as *const i32).read_unaligned();
																v521 = (fp as u64).wrapping_add(27676);
																v522 = (((v521 as u64)) as *const i32).read_unaligned();
																if ((v520.wrapping_add(v522) == (0i64 as i32))) {
																	v526 = false;
																	break 'b54;
																} else {
																	v530 = (fp as u64).wrapping_add(27656);
																	v531 = (((v530 as u64)) as *const i32).read_unaligned();
																	v532 = (fp as u64).wrapping_add(27668);
																	v533 = (((v532 as u64)) as *const i32).read_unaligned();
																	if ((v531.wrapping_add(v533) == (0i64 as i32))) {
																		v526 = false;
																		break 'b54;
																	} else {
																		v538 = (fp as u64).wrapping_add(27660);
																		v539 = (((v538 as u64)) as *const i32).read_unaligned();
																		v540 = (fp as u64).wrapping_add(27672);
																		v541 = (((v540 as u64)) as *const i32).read_unaligned();
																		if ((v539.wrapping_add(v541) == (0i64 as i32))) {
																			v526 = false;
																			break 'b54;
																		} else {
																			v526 = true;
																			break 'b54;
																		}
																	}
																}
															}
														}
													}
												}
												v527 = (v526 as u8);
												(v488, v489) = (v527, v495);
												break 'b35;
											} else {
												(v488, v489) = (0u8, 0u32);
												break 'b35;
											}
										} else {
											(v488, v489) = (0u8, 0u32);
											break 'b35;
										}
									} else {
										(v488, v489) = (0u8, 0u32);
										break 'b35;
									}
								}
								if ((v488 != 0)) {
									v547 = (v169 as u64);
									v548 = v547.wrapping_mul(4u64);
									(((v26.wrapping_add(v548) as u64)) as *mut u32).write_unaligned(v489);
									(((v27.wrapping_add(v548) as u64)) as *mut u32).write_unaligned(0u32);
									v553 = v28.wrapping_add(v547);
									(((v553 as u64)) as *mut u8).write_unaligned(((v466 as u8)));
									(((v29.wrapping_add(v547) as u64)) as *mut u8).write_unaligned(0u8);
									v558 = v169.wrapping_add(1u32);
									(v214, v215, v216, v217, v218) = (v558, v170, v171, v172, v173);
									break 'b28;
								} else {
									v560 = v173.wrapping_add(1u32);
									v561 = (((v106 as u64)) as *const u32).read_unaligned();
									v562 = v561.wrapping_add(v173);
									v563 = (fp as u64).wrapping_add(23808);
									v564 = (fp as u64).wrapping_add(21012);
									v565 = (((v564 as u64)) as *const i32).read_unaligned();
									(((v563 as u64)) as *mut f32).write_unaligned(((((v565 as f32)) * f32::from_bits(813694976u32))));
									v569 = (fp as u64).wrapping_add(24064);
									v570 = (fp as u64).wrapping_add(21016);
									v571 = (((v570 as u64)) as *const i32).read_unaligned();
									(((v569 as u64)) as *mut f32).write_unaligned(((((v571 as f32)) * f32::from_bits(813694976u32))));
									v575 = (((v563 as u64)) as *const f32).read_unaligned();
									v576 = (((v569 as u64)) as *const f32).read_unaligned();
									v577 = (v575 + v576);
									v578 = v562.wrapping_mul(2u32);
									v581 = v17.wrapping_add((((v578 as u64)).wrapping_mul(4u64)));
									v582 = (((v563 as u64)) as *const f32).read_unaligned();
									(((v581 as u64)) as *mut f32).write_unaligned(((v582 / v577)));
									v588 = v17.wrapping_add((((v578.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									v589 = (((v569 as u64)) as *const f32).read_unaligned();
									(((v588 as u64)) as *mut f32).write_unaligned(((v589 / v577)));
									v595 = v16.wrapping_add((((v460 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v595 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v214, v215, v216, v217, v218) = (v169, v170, v171, v172, v560);
									break 'b28;
								}
							} else {
								(v214, v215, v216, v217, v218) = (v174, v170, v171, v172, v173);
								break 'b28;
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

/// `predictForestKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i158f69cb53f9e4f8(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i1965e196f18bee08(cx, st),
		1 => i3322ea8c62ea805b(cx, st),
		_ => 4294967295,
	}
}

