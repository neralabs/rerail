//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `bestSplitAndAssignBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14424160236904ae(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v7: R<1>;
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
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v91: u32;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v95: u32;
	let mut v100: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: u32;
	let mut v121: u32;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: bool;
	let mut v144: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u16;
	let mut v146: u32;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: u16;
	let mut v157: u16;
	let mut v158: u32;
	let mut v162: u64;
	let mut v163: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v168: u64;
	let mut v172: u64;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v190: u32;
	let mut v191: R<2>;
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
	let mut v591: u32;
	let mut v259: R<1>;
	let mut v257: R<1>;
	let mut v597: u32;
	let mut v260: R<2>;
	let mut v261: f32;
	let mut v263: i16;
	let mut v264: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v548: R<1>;
	let mut v549: u32;
	let mut v550: R<2>;
	let mut v551: u32;
	let mut v553: u32;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: u32;
	let mut v542: u32;
	let mut v599: u32;
	let mut v602: u32;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v544: u16;
	let mut v609: u32;
	let mut v607: u32;
	let mut v603: u32;
	let mut v323: u32;
	let mut v321: R<1>;
	let mut v570: R<2>;
	let mut v573: u32;
	let mut v574: R<1>;
	let mut v567: u32;
	let mut v610: u32;
	let mut v612: bool;
	let mut v291: u32;
	let mut v292: R<1>;
	let mut v364: bool;
	let mut v581: bool;
	let mut v620: bool;
	let mut v615: u32;
	let mut v617: u32;
	let mut v618: bool;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v621: bool;
	let mut v329: u32;
	let mut v347: R<2>;
	let mut v351: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v384: R<2>;
	let mut v388: R<1>;
	let mut v633: u64;
	let mut v414: R<1>;
	let mut v415: u32;
	let mut v412: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v468: R<2>;
	let mut v471: R<2>;
	let mut v472: R<1>;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v492: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v644: u32;
	let mut v393: u32;
	let mut v394: R<1>;
	let mut v395: u32;
	let mut v400: u32;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: u32;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v440: R<1>;
	let mut v443: R<2>;
	let mut v444: R<1>;
	let mut v447: R<2>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v647: u16;
	let mut v648: u32;
	let mut v649: u32;
	let mut v664: u32;
	let mut v665: u32;
	let mut v421: R<1>;
	let mut v450: u32;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v650: i32;
	let mut v655: R<1>;
	let mut v656: R<2>;
	let mut v658: R<2>;
	let mut v659: R<1>;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v666: R<2>;
	let mut v667: R<1>;
	let mut v891: R<1>;
	let mut v952: u64;
	let mut v426: R<1>;
	let mut v427: u32;
	let mut v452: u64;
	let mut v453: R<2>;
	let mut v455: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v892: bool;
	let mut v958: u32;
	let mut v956: u32;
	let mut v460: u32;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v706: R<1>;
	let mut v707: R<2>;
	let mut v710: R<2>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<2>;
	let mut v722: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<2>;
	let mut v732: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: bool;
	let mut v679: u32;
	let mut v680: i32;
	let mut v682: R<1>;
	let mut v683: u32;
	let mut v684: R<2>;
	let mut v685: u32;
	let mut v687: u32;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: u32;
	let mut v694: bool;
	let mut v898: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v775: u32;
	let mut v776: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v782: R<2>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v788: R<1>;
	let mut v789: R<2>;
	let mut v790: R<1>;
	let mut v794: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v905: R<1>;
	let mut v909: R<1>;
	let mut v910: R<2>;
	let mut v895: u32;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v969: R<1>;
	let mut v971: R<1>;
	let mut v973: R<1>;
	let mut v975: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v757: bool;
	let mut v811: R<2>;
	let mut v803: u32;
	let mut v804: u32;
	let mut v806: u16;
	let mut v918: R<1>;
	let mut v925: bool;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<2>;
	let mut v763: R<1>;
	let mut v764: R<2>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v820: bool;
	let mut v927: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: bool;
	let mut v823: R<2>;
	let mut v934: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v941: R<1>;
	let mut v835: R<2>;
	let mut v840: bool;
	let mut v848: R<1>;
	let mut v851: R<2>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: u32;
	let mut v856: R<1>;
	let mut v859: R<1>;
	let mut v864: R<2>;
	let mut v865: R<1>;
	let mut v868: R<2>;
	let mut v873: R<2>;
	let mut v875: R<1>;
	let mut v878: R<2>;
	let mut v879: R<1>;
	let mut v883: R<1>;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as u64);
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u32).read_unaligned();
		v37 = R([vdupq_n_u32(0); 1]);
		v38 = (cx.tg as u64).wrapping_add(32);
		v60 = (((v8 as u64)) as *const u32).read_unaligned();
		v62 = (((v8.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v8.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v8.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v8.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v8.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v74 = (((v8.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v77 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v81 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v77 >= v81)) {
				return;
			} else {
				v86 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v91 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v86 >= v91)) {
					return;
				} else {
					v95 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v100 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v95 >= v100)) {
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
	v105 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v106 = iota(cx.lid0);
	v107 = and_r(v106, splat(0xffff));
	if ((v105 >= v60)) {
		return;
	} else {
		'b16: {
			v111 = (v105 as u64);
			v112 = v111.wrapping_mul(28u64);
			v113 = v9.wrapping_add(v112);
			v114 = v12.wrapping_add(v112);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v117 = (((v115 as u16)) as u32);
			if ((v117 != 0u32)) {
				v121 = (((v114.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v121 != 0u32)) {
					v127 = ceq_r(v107, splat(0u32 as u32));
					v128 = any(&v127);
					if v128 {
						(((v25.wrapping_add(v111.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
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
			v131 = (v117 == 0u32);
			if v131 {
				v144 = 1u32;
				break 'b21;
			} else {
				v140 = (((v114.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v142 = (((v140 as u16)) as u32);
				v144 = v142;
				break 'b21;
			}
		}
		v145 = (v144 as u16);
		v146 = (v145 as u32);
		if ((v146 == 0u32)) {
			v151 = ceq_r(v107, splat(0u32 as u32));
			v152 = any(&v151);
			if v152 {
				(((v25.wrapping_add(v111.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v155 = (((v113.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v157 = (((v113.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v158 = v105.wrapping_mul(v70);
				v162 = v13.wrapping_add((((v158.wrapping_mul(v66) as u64)).wrapping_mul(32u64)));
				v163 = (v158 as u64);
				v165 = v15.wrapping_add(v163.wrapping_mul(4u64));
				v167 = v20.wrapping_add(v163.wrapping_mul(8u64));
				v168 = v21.wrapping_add(v163);
				v172 = v22.wrapping_add((((v105.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v173 = v163.wrapping_mul(2u64);
				v174 = v23.wrapping_add(v173);
				v175 = v24.wrapping_add(v173);
				v176 = v107;
				v178 = ceq_r(v176, splat(0u32 as u32));
				v179 = any(&v178);
				if v179 {
					'b31: {
						if v131 {
							(((v114.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v204 = { let b = bits(&v178); let x = (v146 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					(((v38.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words1(v204)[last(&v178)] as u32));
					v207 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v178, 8);
					{ let i = words1(iota(0)); stj_u32(v178, v204, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v210 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v178, splat(v146 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v217 = v19.wrapping_add((((v62.wrapping_add(v105).wrapping_mul(v64).wrapping_add(v117) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v178) & 15] as *const u8, (v217 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v190 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v191 = fla((fp as u64).wrapping_add(27648), 8);
				st64n((fp as u64).wrapping_add(27648) as u64, splat64(v16.wrapping_add((((v190 as u64)).wrapping_mul(40u64))) as u64));
				v196 = (v145 as i32);
				v197 = ((0i64 as i32) < v196);
				if v197 {
					(v220, v221, v222, v223, v224, v225) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v226 = (v220 as i32);
							v229 = and_r(add_r(splat(v226 as u32), v107), splat(0xffff));
							v230 = v229;
							v232 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v230.0[r]), vreinterpretq_s32_u32(splat(v196 as u32).0[r]))));
							v233 = any(&v232);
							if v233 {
								'b45: {
									if v131 {
										v259 = splat(1u32 as u32);
										break 'b45;
									} else {
										v257 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v165 as u64))) as *const u32, v229.0[r], v232.0[r])));
										v259 = v257;
										break 'b45;
									}
								}
								'b61: {
									v260 = fla((fp as u64).wrapping_add(30208), 4);
									v261 = f32::from_bits(2139095040u32 as u32);
									{ let v = splat(v261.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v232, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v263 = ((-1i64 as i32) as i16);
									v264 = fla((fp as u64).wrapping_add(30976), 12);
									zrob((fp as u64).wrapping_add(30976), &v232, 12);
									zro(at((fp as u64).wrapping_add(30976), iota(0), 12), &v232, 8);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30976)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v268 = fla((fp as u64).wrapping_add(30980), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30980)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v270 = fla((fp as u64).wrapping_add(30984), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30984)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v272 = fla((fp as u64).wrapping_add(31488), 12);
									zrob((fp as u64).wrapping_add(31488), &v232, 12);
									zro(at((fp as u64).wrapping_add(31488), iota(0), 12), &v232, 8);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31488)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v276 = fla((fp as u64).wrapping_add(31492), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31492)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v278 = fla((fp as u64).wrapping_add(31496), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31496)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v281 = cne_r(v259, splat(0u32 as u32));
									v282 = and_r(v232, v281);
									v283 = any(&v282);
									if v283 {
										'b70: {
											if v283 {
												v323 = (v155 as u32);
												if ((0u32 < v323)) {
													(v291, v292) = (0u32, splat((-1i64 as i32) as u32));
													'l76: loop {
														v297 = add64(splat64(v162 as u64), mul64(sx64(mul_r(v230, splat(((v155 as i32)) as u32))), splat64(32u64 as u64)));
														v300 = add64(v297, splat64((((v291 as u64)).wrapping_mul(32u64)) as u64));
														v302 = lda_i16(add64(v300, splat64(6u64 as u64)), v282);
														v305 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v302.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v306 = and_r(v282, v305);
														v307 = bic_r(v282, v306);
														v308 = fla((fp as u64).wrapping_add(32768), 4);
														v309 = lda_u32(v300, v307);
														{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = v309; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v307.0[r], v.0[r], o)); } }
														v311 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
														v312 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
														v314 = ({ let w0 = words1(v311); let w1 = words1(v312); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v315 = and_r(v307, v314);
														v316 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
														{ let v = v316; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v315, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v319 = bsl_r(v315, splat(((v291 as i32)) as u32), v292);
														if v283 {
															v329 = v291.wrapping_add(1u32);
															if v283 {
																if ((v329 < v323)) {
																	(v291, v292) = (v329, v319);
																	continue 'l76;
																} else {
																	v321 = v319;
																	break 'b70;
																}
															} else {
																v321 = v319;
																break 'b70;
															}
														} else {
															v321 = v319;
															break 'b70;
														}
													}
												} else {
													v321 = splat((-1i64 as i32) as u32);
													break 'b70;
												}
											} else {
												v321 = splat((-1i64 as i32) as u32);
												break 'b70;
											}
										}
										if v283 {
											v338 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v321.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v339 = and_r(v282, v338);
											v340 = any(&v339);
											if v340 {
												v347 = add64(splat64(v162 as u64), mul64(sx64(mul_r(v230, splat(((v155 as i32)) as u32))), splat64(32u64 as u64)));
												v351 = add64(v347, mul64(cat_w(v321, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
												v353 = lda_i16(add64(v351, splat64(4u64 as u64)), v339);
												v354 = bsl_r(v339, v353, splat(v263 as i32 as u32));
												v356 = lda_i16(add64(v351, splat64(6u64 as u64)), v339);
												v357 = bsl_r(v339, v356, splat(v263 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(30976), iota(0), 12), l64(add64(v351, splat64(8u64 as u64))), &v339, 12);
												cpy(at((fp as u64).wrapping_add(31488), iota(0), 12), l64(add64(v351, splat64(20u64 as u64))), &v339, 12);
												(v287, v288, v289) = (v321, v354, v357);
												break 'b61;
											} else {
												(v287, v288, v289) = (v321, splat(v263 as i32 as u32), splat(v263 as i32 as u32));
												break 'b61;
											}
										} else {
											(v287, v288, v289) = (v321, splat(v263 as i32 as u32), splat(v263 as i32 as u32));
											break 'b61;
										}
									} else {
										(v287, v288, v289) = (splat((-1i64 as i32) as u32), splat(v263 as i32 as u32), splat(v263 as i32 as u32));
										break 'b61;
									}
								}
								if v233 {
									'b88: {
										v364 = (v74 != 0u32);
										if v364 {
											v368 = bsl_r(v232, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v287.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v364 { u32::MAX } else { 0 }));
											v371 = v368;
											break 'b88;
										} else {
											v371 = splat(if v364 { u32::MAX } else { 0 });
											break 'b88;
										}
									}
									'b103: {
										v372 = v371;
										v373 = and_r(v232, v372);
										v377 = lda_u32(add64(splat64(v11 as u64), mul64(sx64(v288), splat64(4u64 as u64))), v373);
										v380 = and_r(v371, ceq_r(v377, splat(2u32 as u32)));
										v381 = and_r(v232, v380);
										v382 = any(&v381);
										if v382 {
											'b107: {
												v384 = fla((fp as u64).wrapping_add(32768), 4);
												{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v381.0[r], v.0[r], o)); } }
												if v382 {
													v414 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
													v415 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v381) as u64 * 4)) as *const u32).read_unaligned();
													if ((v415 < v68)) {
														(v390, v391, v392) = (v381, splat(0u32 as u32), v37);
														'l112: loop {
															v393 = v105.wrapping_mul(v68);
															v394 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
															v395 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v390) as u64 * 4)) as *const u32).read_unaligned();
															v400 = (((base_on(&v390, (v10.wrapping_add((((v393.wrapping_add(v395) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v403 = ceq_r(splat(v400 as u32), v287);
															v404 = and_r(v390, v403);
															v405 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
															v406 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v404) as u64 * 4)) as *const u32).read_unaligned();
															v407 = bsl_r(v404, splat(v406 as u32), v391);
															v408 = orr_r(v392, v404);
															v409 = bic_r(v390, v408);
															v410 = any(&v409);
															if v410 {
																v421 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
																{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = add_r(v421, splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v409.0[r], v.0[r], o)); } }
																if v410 {
																	v426 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
																	v427 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v409) as u64 * 4)) as *const u32).read_unaligned();
																	if ((v427 < v68)) {
																		(v390, v391, v392) = (v409, v407, v408);
																		continue 'l112;
																	} else {
																		v412 = v407;
																		break 'b107;
																	}
																} else {
																	v412 = v407;
																	break 'b107;
																}
															} else {
																v412 = v407;
																break 'b107;
															}
														}
													} else {
														v412 = splat(0u32 as u32);
														break 'b107;
													}
												} else {
													v412 = splat(0u32 as u32);
													break 'b107;
												}
											}
											if v382 {
												v434 = { let b = bits(&v381); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v435 = bsl_r(v381, v434, splat(4294967295u32 as u32));
												v440 = mul_r(add_r(mul_r(add_r(splat(v158 as u32), v229), splat(v68 as u32)), v412), splat(16u32 as u32));
												v443 = add64(splat64(v14 as u64), mul64(cat_w(v440, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v444 = mul_r(v435, splat(16u32 as u32));
												v447 = add64(splat64(v17 as u64), mul64(cat_w(v444, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												if v382 {
													v450 = 0u32;
													'l132: loop {
														v452 = ((v450 as u64)).wrapping_mul(4u64);
														v453 = add64(v447, splat64(v452 as u64));
														v455 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v14 as u64)).wrapping_add((v452 as u64))) as *const u32, v440.0[r], v381.0[r])));
														{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v455, v444, v381); for r in 0..1 { scatter_u32((0u64.wrapping_add((v17 as u64)).wrapping_add((v452 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
														if v382 {
															v460 = v450.wrapping_add(1u32);
															if v382 {
																if ((v460 < 16u32)) {
																	v450 = v460;
																	continue 'l132;
																} else {
																	v388 = v435;
																	break 'b103;
																}
															} else {
																v388 = v435;
																break 'b103;
															}
														} else {
															v388 = v435;
															break 'b103;
														}
													}
												} else {
													v388 = v435;
													break 'b103;
												}
											} else {
												v388 = splat(4294967295u32 as u32);
												break 'b103;
											}
										} else {
											v388 = splat(4294967295u32 as u32);
											break 'b103;
										}
									}
									if v233 {
										v468 = ld64n((fp as u64).wrapping_add(27648) as u64);
										v471 = add64(v468, mul64(cat_w(v229, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										v472 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
										sta_u32(v471, v232, v472);
										sta_u16(add64(v471, splat64(4u64 as u64)), v232, v288);
										sta_u16(add64(v471, splat64(6u64 as u64)), v232, v289);
										cpy(l64(add64(v471, splat64(8u64 as u64))), at((fp as u64).wrapping_add(30976), iota(0), 12), &v232, 12);
										cpy(l64(add64(v471, splat64(20u64 as u64))), at((fp as u64).wrapping_add(31488), iota(0), 12), &v232, 12);
										sta_u32(add64(v471, splat64(32u64 as u64)), v232, v259);
										sta_u32(add64(v471, splat64(36u64 as u64)), v232, v388);
										v486 = fla((fp as u64).wrapping_add(32768), 4);
										zrob((fp as u64).wrapping_add(32768), &v232, 4);
										{ let i = words1(iota(0)); stj_u16(v232, splat(v263 as i32 as u32), |j| (((fp as u64).wrapping_add(32768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v489 = fla((fp as u64).wrapping_add(32770), 4);
										{ let i = words1(iota(0)); stj_u16(v232, splat(v263 as i32 as u32), |j| (((fp as u64).wrapping_add(32770)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v492 = add_r(splat(v190 as u32), v229);
										cpy(at(0u64.wrapping_add((v18 as u64)), v492, 4), at((fp as u64).wrapping_add(32768), iota(0), 4), &v232, 4);
										v498 = ceq_r(v288, splat((-1i64 as i32) as u32));
										v499 = v498;
										v500 = bic_r(v232, v499);
										v501 = ld_u32(((fp as u64).wrapping_add(30976)) as *const u8, iota(0), 12);
										v502 = ceq_r(v501, splat((0i64 as i32) as u32));
										v503 = v502;
										v504 = bic_r(v500, v503);
										v505 = ld_u32(((fp as u64).wrapping_add(30980)) as *const u8, iota(0), 12);
										v507 = orr_r(v502, ceq_r(v505, splat((0i64 as i32) as u32)));
										v508 = v507;
										v509 = and_r(v500, v508);
										v510 = ld_u32(((fp as u64).wrapping_add(31488)) as *const u8, iota(0), 12);
										v511 = ceq_r(v510, splat((0i64 as i32) as u32));
										v512 = v511;
										v513 = bic_r(v509, v512);
										v514 = ld_u32(((fp as u64).wrapping_add(31492)) as *const u8, iota(0), 12);
										v518 = orr_r(v498, and_r(v507, orr_r(v511, ceq_r(v514, splat((0i64 as i32) as u32)))));
										v519 = bsl_r(v232, v518, splat(if false { u32::MAX } else { 0 }));
										if ((v226 == (0i64 as i32))) {
											v523 = bsl_r(v232, v259, v221);
											v524 = bsl_r(v232, v518, v222);
											v526 = ceq_r(v519, R([vdupq_n_u32(0); 1]));
											v527 = and_r(v232, v526);
											v528 = any(&v527);
											if v528 {
												v531 = ld_u32(((fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v532 = ld_u32(((fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v533 = { let w0 = words1(v531); let w1 = words1(v532); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v535 = bsl_r(v527, v533, v223);
												v536 = ld_u32(((fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v537 = ld_u32(((fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v539 = bsl_r(v527, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v536.0[r]), vreinterpretq_s32_u32(v537.0[r])))), v224);
												(v246, v247, v248, v249, v250) = (v519, v523, v524, v535, v539);
												break 'b42;
											} else {
												(v246, v247, v248, v249, v250) = (v519, v523, v524, v223, v224);
												break 'b42;
											}
										} else {
											(v246, v247, v248, v249, v250) = (v519, v221, v222, v223, v224);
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
							if ((v72 != 0u32)) {
								'b64: {
									v548 = v246;
									v549 = bits(&v548) as u32;
									v550 = fla((fp as u64).wrapping_add(30208), 4);
									v551 = (v549.count_ones() as u32);
									{ let v = splat(v551 as u32); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(16 * r), v.0[r]); } }
									v553 = bits(&v548) as u32;
									v557 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v553 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v176.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
									v558 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
									v559 = (((fp as u64).wrapping_add(30208).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
									if v233 {
										'b73: {
											v562 = and_r(v232, v548);
											v563 = bic_r(v232, v548);
											v564 = any(&v562);
											if v564 {
												v570 = add64(splat64(v168 as u64), cat_w(v229, R([vdupq_n_u32(0); 1])));
												{ let i = words1(v229); stj_u8(v562, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v573 = v225.wrapping_add(0u32);
												v574 = add_r(splat(v573 as u32), v557);
												{ let i = words1(v574); stj_u16(v562, v229, |j| ((0u64.wrapping_add((v28 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v581 = any(&v563);
										if v581 {
											{ let i = words1(v229); stj_u8(v563, splat(0u8 as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b64;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								}
								v567 = v225.wrapping_add(v559);
								v542 = v567;
								break 'b55;
							} else {
								v542 = v225;
								break 'b55;
							}
						}
						v544 = (v226.wrapping_add((16i64 as i32)) as u16);
						if ((((v544 as i32)) < v196)) {
							(v220, v221, v222, v223, v224, v225) = (v544, v247, v248, v249, v250, v542);
							continue 'l34;
						} else {
							(v235, v236, v237, v238, v239) = (v542, v248, v247, v249, v250);
							break 'b35;
						}
					}
				} else {
					(v235, v236, v237, v238, v239) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v72 == 0u32)) {
				return;
			} else {
				'b48: {
					v591 = v146.wrapping_sub(v235);
					if ((v591 == 0u32)) {
						v597 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v591 > v235)) {
								v599 = v591.wrapping_sub(v235);
								v602 = v599;
								break 'b58;
							} else {
								v602 = 0u32;
								break 'b58;
							}
						}
						v603 = v146.wrapping_add(v602);
						v597 = v603;
						break 'b48;
					}
				}
				'b67: {
					if v131 {
						v609 = 0u32;
						break 'b67;
					} else {
						v607 = (((v114.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v609 = v607;
						break 'b67;
					}
				}
				'b83: {
					v610 = v609.wrapping_add(v146);
					v612 = (v597 > ((v157 as u32)));
					if v612 {
						v620 = v612;
						break 'b83;
					} else {
						v615 = v610.wrapping_add(v597);
						v617 = (((v113.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v618 = (v615 > v617);
						v620 = v618;
						break 'b83;
					}
				}
				v621 = v620;
				if v621 {
					if v179 {
						(((v114.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v25.wrapping_add(v111.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b104: {
						if v179 {
							v633 = v172.wrapping_add(0u64);
							(((v172.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v633 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b119: {
						if ((v591 > 0u32)) {
							'b127: {
								if v197 {
									(v647, v648, v649) = (0u16, 0u32, 0u32);
									'l126: loop {
										'b144: {
											v650 = (v647 as i32);
											v655 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v650 as u32), v107), splat(0xffff)).0[r])))))), splat(0xffff));
											v656 = cat_w(v655, R([vdupq_n_u32(0); 1]));
											v658 = add64(splat64(v167 as u64), mul64(v656, splat64(8u64 as u64)));
											v659 = v655;
											v661 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v659.0[r]), vreinterpretq_s32_u32(splat(v196 as u32).0[r]))));
											v662 = any(&v661);
											if v662 {
												if ((v650 == (0i64 as i32))) {
													'b163: {
														v696 = bsl_r(v661, v236, splat(if true { u32::MAX } else { 0 }));
														v697 = v696;
														v698 = and_r(v661, v697);
														v699 = bic_r(v661, v697);
														v700 = any(&v698);
														if v700 {
															{ let i = words1(v655); stj_u32(v698, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v167 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v655); stj_u32(v698, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b163;
														} else {
															break 'b163;
														}
													}
													v748 = bsl_r(v699, v237, splat(0u32 as u32));
													v749 = bsl_r(v699, v238, splat(0u32 as u32));
													v750 = bsl_r(v699, v239, splat(if false { u32::MAX } else { 0 }));
													(v675, v676, v677, v678) = (v749, v696, v750, v748);
													break 'b144;
												} else {
													'b164: {
														v702 = ld64n((fp as u64).wrapping_add(27648) as u64);
														v704 = add64(v702, mul64(v656, splat64(40u64 as u64)));
														v706 = lda_i16(add64(v704, splat64(4u64 as u64)), v661);
														v707 = fla((fp as u64).wrapping_add(32512), 12);
														cpy(at((fp as u64).wrapping_add(32512), iota(0), 12), l64(add64(v704, splat64(8u64 as u64))), &v661, 12);
														v710 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), l64(add64(v704, splat64(20u64 as u64))), &v661, 12);
														v714 = ceq_r(v706, splat((-1i64 as i32) as u32));
														v715 = v714;
														v716 = bic_r(v661, v715);
														v717 = ld_u32(((fp as u64).wrapping_add(32512)) as *const u8, iota(0), 12);
														v718 = ceq_r(v717, splat((0i64 as i32) as u32));
														v719 = v718;
														v720 = bic_r(v716, v719);
														v721 = fla((fp as u64).wrapping_add(32516), 12);
														v722 = ld_u32(((fp as u64).wrapping_add(32516)) as *const u8, iota(0), 12);
														v724 = orr_r(v718, ceq_r(v722, splat((0i64 as i32) as u32)));
														v725 = v724;
														v726 = and_r(v716, v725);
														v727 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v728 = ceq_r(v727, splat((0i64 as i32) as u32));
														v729 = v728;
														v730 = bic_r(v726, v729);
														v731 = fla((fp as u64).wrapping_add(33028), 12);
														v732 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v737 = bsl_r(v661, orr_r(v714, and_r(v724, orr_r(v728, ceq_r(v732, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v738 = v737;
														v739 = and_r(v661, v738);
														v740 = bic_r(v661, v738);
														v741 = any(&v739);
														if v741 {
															{ let i = words1(v655); stj_u32(v739, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v167 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v655); stj_u32(v739, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b164;
														} else {
															break 'b164;
														}
													}
													v757 = any(&v740);
													if v757 {
														v760 = lda_u32(add64(v704, splat64(32u64 as u64)), v740);
														v761 = bsl_r(v740, v760, splat(0u32 as u32));
														v762 = fla((fp as u64).wrapping_add(32520), 12);
														v763 = ld_u32(((fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v764 = fla((fp as u64).wrapping_add(33032), 12);
														v765 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v766 = { let w0 = words1(v763); let w1 = words1(v765); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v768 = bsl_r(v740, v766, splat(0u32 as u32));
														v769 = ld_u32(((fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v770 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v772 = bsl_r(v740, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v769.0[r]), vreinterpretq_s32_u32(v770.0[r])))), splat(if false { u32::MAX } else { 0 }));
														(v675, v676, v677, v678) = (v768, v737, v772, v761);
														break 'b144;
													} else {
														(v675, v676, v677, v678) = (splat(0u32 as u32), v737, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
														break 'b144;
													}
												}
											} else {
												(v675, v676, v677, v678) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
												break 'b144;
											}
										}
										'b167: {
											v679 = { let mut _a = v675.0[0]; for _r in 1..1 { _a = vaddq_u32(_a, v675.0[_r]); } vaddvq_u32(_a) };
											v680 = (v679 as i32);
											v682 = ceq_r(v676, R([vdupq_n_u32(0); 1]));
											v683 = bits(&v682) as u32;
											v684 = fla((fp as u64).wrapping_add(32768), 4);
											v685 = (v683.count_ones() as u32);
											{ let v: R<1> = splat(v685 as u32); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(32768)) as *mut u32).add(16 * r), v.0[r]); } }
											v687 = bits(&v682) as u32;
											v691 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v687 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v176.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v692 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
											v693 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
											v694 = any(&v682);
											if v694 {
												'b173: {
													v775 = v648.wrapping_add(0u32);
													v776 = add_r(splat(v775 as u32), v691);
													v778 = clt_r(v776, splat(v235 as u32));
													v779 = and_r(v682, v778);
													v780 = bic_r(v682, v778);
													v782 = mul64(cat_w(v776, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
													v784 = ld_u16(base_on(&v779, 0u64.wrapping_add((v28 as u64))), ix_on(v779, v776), 2);
													v785 = v784;
													v788 = bsl_r(v780, add_r(splat(v146 as u32), sub_r(v776, splat(v235 as u32))), v785);
													v789 = add64(splat64(v174 as u64), v782);
													v790 = and_r(v788, splat(0xffff));
													{ let i = words1(v776); stj_u16(v682, v790, |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words1(v776); stj_u16(v682, v655, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v794 = add_r(splat(1u32 as u32), v776);
													v796 = clt_r(v794, splat(255u32 as u32));
													v797 = and_r(v682, v796);
													v798 = bic_r(v682, v796);
													v799 = any(&v797);
													if v799 {
														v811 = add64(splat64(v168 as u64), cat_w(v788, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v788); stj_u8(v797, and_r(v794, splat(0xff)), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words1(v794); stj_u16(v797, v790, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b173;
													} else {
														break 'b173;
													}
												}
												'b182: {
													v820 = any(&v798);
													if v820 {
														v823 = add64(splat64(v168 as u64), cat_w(v788, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v788); stj_u8(v798, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b182;
													} else {
														break 'b182;
													}
												}
												'b187: {
													v829 = ceq_r(v677, R([vdupq_n_u32(0); 1]));
													v830 = and_r(v682, v829);
													v831 = bic_r(v682, v829);
													v832 = any(&v830);
													if v832 {
														{ let i = words1(v655); stj_u32(v830, v659, |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v835 = add64(v658, splat64(4u64 as u64));
														{ let i = words1(v655); stj_u32(v830, v788, |j| ((0u64.wrapping_add((v167 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b187;
													} else {
														break 'b187;
													}
												}
												'b190: {
													v840 = any(&v831);
													if v840 {
														{ let i = words1(v655); stj_u32(v831, v788, |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words1(v655); stj_u32(v831, v659, |j| ((0u64.wrapping_add((v167 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												v848 = ld_u32((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v682, v655), 8);
												v851 = add64(splat64(v165 as u64), mul64(sx64(v848), splat64(4u64 as u64)));
												v853 = ceq_r(v678, splat(0u32 as u32));
												v854 = bic_r(v682, v853);
												v855 = ((-1i64 as i32) as u32);
												v856 = R(core::array::from_fn::<_, 1, _>(|r| vclzq_u32(v678.0[r])));
												v859 = bsl_r(v854, sub_r(splat(31u32 as u32), v856), splat(v855 as u32));
												sta_u32(v851, v682, add_r(v678, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v859.0[r], vdupq_n_u32(31))))))));
												v864 = add64(v658, splat64(4u64 as u64));
												v865 = ld_u32((0u64.wrapping_add((v167 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v682, v655), 8);
												v868 = add64(splat64(v165 as u64), mul64(sx64(v865), splat64(4u64 as u64)));
												sta_u32(v868, v682, add_r(v678, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v859.0[r], vdupq_n_u32(31))))))));
												v873 = fla((fp as u64).wrapping_add(34560), 4);
												zrob((fp as u64).wrapping_add(34560), &v682, 4);
												v875 = ld_u32((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v682, v655), 8);
												{ let i = words1(iota(0)); stj_u16(v682, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v875.0[r])))))), |j| (((fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v878 = fla((fp as u64).wrapping_add(34562), 4);
												v879 = ld_u32((0u64.wrapping_add((v167 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v682, v655), 8);
												{ let i = words1(iota(0)); stj_u16(v682, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v879.0[r])))))), |j| (((fp as u64).wrapping_add(34562)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v883 = add_r(splat(v190 as u32), v655);
												cpy(at(0u64.wrapping_add((v18 as u64)), v883, 4), at((fp as u64).wrapping_add(34560), iota(0), 4), &v682, 4);
												break 'b167;
											} else {
												break 'b167;
											}
										}
										v803 = v649.wrapping_add(((v680 as u32)));
										v804 = v648.wrapping_add(v693);
										v806 = (v650.wrapping_add((16i64 as i32)) as u16);
										if ((((v806 as i32)) < v196)) {
											(v647, v648, v649) = (v806, v804, v803);
											continue 'l126;
										} else {
											(v664, v665) = (v804, v803);
											break 'b127;
										}
									}
								} else {
									(v664, v665) = (0u32, 0u32);
									break 'b127;
								}
							}
							v666 = fla((fp as u64).wrapping_add(30208), 4);
							v667 = add_r(splat(v664 as u32), v176);
							{ let v = v667; for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(16 * r), v.0[r]); } }
							v891 = v7;
							'l135: loop {
								'b158: {
									v892 = any(&v891);
									if v892 {
										v898 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
										v900 = clt_r(v898, splat(v235 as u32));
										v901 = and_r(v891, v900);
										v902 = any(&v901);
										if v902 {
											v905 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
											v909 = ld_u16((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v901, v905), 2);
											v910 = cat_w(v909, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v909); stj_u8(v901, splat(0u8 as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(0u32 as u32), v909, v901); for r in 0..1 { scatter_u32((0u64.wrapping_add((v165 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
											if v902 {
												v918 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
												{ let v = add_r(v918, splat(16u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v901, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
												v891 = v901;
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
								v895 = 255u32.min(v597.checked_div(2u32).unwrap_or(0));
								{ let v = splat(v895 as u32); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(16 * r), v.0[r]); } }
								(v923, v924) = (v7, v667);
								'l170: loop {
									v925 = any(&v923);
									if v925 {
										v927 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(16 * r))));
										v929 = clt_r(v924, v927);
										v930 = and_r(v923, v929);
										v931 = any(&v930);
										if v931 {
											v934 = add_r(v924, splat(1u32 as u32));
											{ let i = words1(v934); stj_u16(v930, splat(0u16 as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v931 {
												v941 = add_r(v924, splat(16u32 as u32));
												(v923, v924) = (v930, v941);
												continue 'l170;
											} else {
												v644 = v665;
												break 'b119;
											}
										} else {
											v644 = v665;
											break 'b119;
										}
									} else {
										v644 = v665;
										break 'b119;
									}
								}
							}
						} else {
							v644 = 0u32;
							break 'b119;
						}
					}
					if v179 {
						'b147: {
							(((v114.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v146);
							(((v114.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v597);
							(((v114.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v644);
							(((v114.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v190);
							v952 = v114.wrapping_add(12u64);
							if v131 {
								v958 = 0u32;
								break 'b147;
							} else {
								v956 = (((v952 as u64)) as *const u32).read_unaligned();
								v958 = v956;
								break 'b147;
							}
						}
						(((v952 as u64)) as *mut u32).write_unaligned(v958.wrapping_add(v146));
						(((v114 as u64)) as *mut u32).write_unaligned(v117.wrapping_add(1u32));
						(((v25.wrapping_add(v111.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v591);
						if ((v597 > 0u32)) {
							{ let b = bits(&v178); let xs = words1(splat(1u32 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r | x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v178); let xs = words1(splat(v597 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v178); let xs = words1(splat(v146 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v178); let xs = words1(splat(v591 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `predictForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15f5469cfde96223(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v14: R<1>;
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
	let mut v26: u32;
	let mut v32: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v88: u32;
	let mut v93: u32;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v128: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v170: u64;
	let mut v172: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v490: R<1>;
	let mut v494: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<2>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v506: bool;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v487: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v771: u32;
	let mut v193: R<2>;
	let mut v515: R<2>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v522: u32;
	let mut v523: R<1>;
	let mut v199: u64;
	let mut v201: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v524: bool;
	let mut v774: u32;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v209: R<2>;
	let mut v540: bool;
	let mut v526: R<1>;
	let mut v776: u16;
	let mut v777: R<1>;
	let mut v778: R<2>;
	let mut v780: R<1>;
	let mut v781: R<2>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: u32;
	let mut v787: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v795: R<1>;
	let mut v797: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v802: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v830: R<1>;
	let mut v833: R<2>;
	let mut v834: R<1>;
	let mut v836: R<1>;
	let mut v839: R<2>;
	let mut v840: R<1>;
	let mut v215: u64;
	let mut v217: u32;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v545: R<1>;
	let mut v548: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: f32;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v822: u32;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v733: R<1>;
	let mut v734: R<2>;
	let mut v736: R<1>;
	let mut v741: R<2>;
	let mut v742: R<1>;
	let mut v744: R<1>;
	let mut v745: R<2>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v230: u64;
	let mut v232: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v553: R<2>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v562: R<2>;
	let mut v563: u64;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v569: R<2>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v580: R<2>;
	let mut v582: R<2>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v589: R<1>;
	let mut v594: R<1>;
	let mut v599: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v610: R<1>;
	let mut v613: R<1>;
	let mut v768: R<1>;
	let mut v244: u64;
	let mut v246: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v625: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v631: R<2>;
	let mut v633: R<2>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v640: R<1>;
	let mut v645: R<1>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v656: R<1>;
	let mut v661: R<1>;
	let mut v666: R<1>;
	let mut v671: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v681: R<1>;
	let mut v686: R<2>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v696: R<2>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v706: R<1>;
	let mut v712: R<1>;
	let mut v715: R<1>;
	let mut v258: u64;
	let mut v260: u32;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v728: u32;
	let mut v272: u64;
	let mut v274: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v297: R<2>;
	let mut v304: u64;
	let mut v306: u32;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v319: u64;
	let mut v321: u32;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v333: u64;
	let mut v335: u32;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v347: u64;
	let mut v349: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v361: u64;
	let mut v363: u32;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v375: u64;
	let mut v377: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v389: u64;
	let mut v391: u32;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v424: R<1>;
	'b5: {
		v14 = R([vdupq_n_u32(u32::MAX); 1]);
		v15 = (*cx.argv.add(0) as u64);
		v16 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(11) as *const u32).read_unaligned();
		v32 = R([vdupq_n_u32(0); 1]);
		v57 = (((v15 as u64)) as *const u32).read_unaligned();
		v59 = (((v15.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v15.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v15.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v70 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v74 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v70 >= v74)) {
				return;
			} else {
				v79 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v84 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v79 >= v84)) {
					return;
				} else {
					v88 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v93 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v88 >= v93)) {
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
		v98 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v99 = iota(cx.lid0);
		v100 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v101 = and_r(v99, splat(0xffff));
		v104 = ((((v100 as u16)) as u32)).checked_div(v65).unwrap_or(0);
		v105 = v101;
		v106 = { let w0 = words1(v105); let w1 = words1(splat(v104 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v107 = { let w0 = words1(v105); let w1 = words1(splat(v104 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v109 = add_r(splat(v98.wrapping_mul(v104) as u32), v106);
		v110 = (v65 == 1u32);
		if v110 {
			v112 = cge_r(v109, splat(v57 as u32));
			v115 = v112;
			break 'b12;
		} else {
			v115 = splat(if v110 { u32::MAX } else { 0 });
			break 'b12;
		}
	}
	v116 = v115;
	v117 = bic_r(v14, v116);
	v118 = any(&v117);
	if v118 {
		'b19: {
			v120 = v57.checked_div(v59).unwrap_or(0);
			v121 = bsl_r(v117, { let w0 = words1(v109); let w1 = words1(splat(v120 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v123 = sub_r(v109, mul_r(v121, splat(v120 as u32)));
			v125 = add_r(mul_r(v123, splat(v59 as u32)), v121);
			v126 = clt_r(v109, splat(v57 as u32));
			v127 = (v61 <= 8u32);
			v128 = (v61 <= 16u32);
			if v128 {
				'b22: {
					v133 = and_r(v126, ceq_r(v107, splat(0u32 as u32)));
					v134 = and_r(v117, v133);
					v135 = any(&v134);
					if v135 {
						'b25: {
							if ((0u32 < v61)) {
								v170 = v16.wrapping_add((((0u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v172 = (((v17.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v174 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v170, ((v172 as u16)), v123);
								v175 = v174;
								v178 = v175;
								break 'b25;
							} else {
								v178 = splat(0u32 as u32);
								break 'b25;
							}
						}
						'b38: {
							if ((1u32 < v61)) {
								v184 = v16.wrapping_add((((1u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v186 = (((v17.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v188 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v184, ((v186 as u16)), v123);
								v189 = v188;
								v192 = v189;
								break 'b38;
							} else {
								v192 = splat(0u32 as u32);
								break 'b38;
							}
						}
						'b49: {
							v193 = fla((fp as u64).wrapping_add(18176), 4);
							if ((2u32 < v61)) {
								v199 = v16.wrapping_add((((2u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v201 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v203 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v199, ((v201 as u16)), v123);
								v204 = v203;
								v207 = v204;
								break 'b49;
							} else {
								v207 = splat(0u32 as u32);
								break 'b49;
							}
						}
						'b62: {
							{ let v = v207; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v134, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v209 = fla((fp as u64).wrapping_add(18432), 4);
							if ((3u32 < v61)) {
								v215 = v16.wrapping_add((((3u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v217 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v219 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v215, ((v217 as u16)), v123);
								v220 = v219;
								v223 = v220;
								break 'b62;
							} else {
								v223 = splat(0u32 as u32);
								break 'b62;
							}
						}
						'b75: {
							{ let v = v223; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v134, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							if ((4u32 < v61)) {
								v230 = v16.wrapping_add((((4u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v232 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v234 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v230, ((v232 as u16)), v123);
								v235 = v234;
								v238 = v235;
								break 'b75;
							} else {
								v238 = splat(0u32 as u32);
								break 'b75;
							}
						}
						'b85: {
							if ((5u32 < v61)) {
								v244 = v16.wrapping_add((((5u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v246 = (((v17.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v248 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v244, ((v246 as u16)), v123);
								v249 = v248;
								v252 = v249;
								break 'b85;
							} else {
								v252 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b91: {
							if ((6u32 < v61)) {
								v258 = v16.wrapping_add((((6u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v260 = (((v17.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v262 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v258, ((v260 as u16)), v123);
								v263 = v262;
								v266 = v263;
								break 'b91;
							} else {
								v266 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b96: {
							if ((7u32 < v61)) {
								v272 = v16.wrapping_add((((7u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v274 = (((v17.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v276 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v272, ((v274 as u16)), v123);
								v277 = v276;
								v280 = v277;
								break 'b96;
							} else {
								v280 = splat(0u32 as u32);
								break 'b96;
							}
						}
						v283 = bsl_r(v134, orr_r(v178, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v284 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r))));
						v285 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r))));
						v288 = bsl_r(v134, orr_r(v284, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v285.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v291 = bsl_r(v134, orr_r(v238, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v252.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v294 = bsl_r(v134, orr_r(v266, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v280.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						if ((!v127)) {
							'b101: {
								v297 = fla((fp as u64).wrapping_add(19712), 4);
								if ((8u32 < v61)) {
									v304 = v16.wrapping_add((((8u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v306 = (((v17.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v308 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v304, ((v306 as u16)), v123);
									v309 = v308;
									v312 = v309;
									break 'b101;
								} else {
									v312 = splat(0u32 as u32);
									break 'b101;
								}
							}
							'b104: {
								{ let v = v312; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v134, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								if ((9u32 < v61)) {
									v319 = v16.wrapping_add((((9u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v321 = (((v17.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v323 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v319, ((v321 as u16)), v123);
									v324 = v323;
									v327 = v324;
									break 'b104;
								} else {
									v327 = splat(0u32 as u32);
									break 'b104;
								}
							}
							'b107: {
								if ((10u32 < v61)) {
									v333 = v16.wrapping_add((((10u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v335 = (((v17.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v337 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v333, ((v335 as u16)), v123);
									v338 = v337;
									v341 = v338;
									break 'b107;
								} else {
									v341 = splat(0u32 as u32);
									break 'b107;
								}
							}
							'b110: {
								if ((11u32 < v61)) {
									v347 = v16.wrapping_add((((11u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v349 = (((v17.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v351 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v347, ((v349 as u16)), v123);
									v352 = v351;
									v355 = v352;
									break 'b110;
								} else {
									v355 = splat(0u32 as u32);
									break 'b110;
								}
							}
							'b113: {
								if ((12u32 < v61)) {
									v361 = v16.wrapping_add((((12u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v363 = (((v17.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v365 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v361, ((v363 as u16)), v123);
									v366 = v365;
									v369 = v366;
									break 'b113;
								} else {
									v369 = splat(0u32 as u32);
									break 'b113;
								}
							}
							'b116: {
								if ((13u32 < v61)) {
									v375 = v16.wrapping_add((((13u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v377 = (((v17.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v379 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v375, ((v377 as u16)), v123);
									v380 = v379;
									v383 = v380;
									break 'b116;
								} else {
									v383 = splat(0u32 as u32);
									break 'b116;
								}
							}
							'b119: {
								if ((14u32 < v61)) {
									v389 = v16.wrapping_add((((14u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v391 = (((v17.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
									v393 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v389, ((v391 as u16)), v123);
									v394 = v393;
									v397 = v394;
									break 'b119;
								} else {
									v397 = splat(0u32 as u32);
									break 'b119;
								}
							}
							'b122: {
								if ((15u32 < v61)) {
									v403 = v16.wrapping_add((((15u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v405 = (((v17.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
									v407 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v134, v403, ((v405 as u16)), v123);
									v408 = v407;
									v411 = v408;
									break 'b122;
								} else {
									v411 = splat(0u32 as u32);
									break 'b122;
								}
							}
							v412 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r))));
							v415 = bsl_r(v134, orr_r(v412, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v327.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v418 = bsl_r(v134, orr_r(v341, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v355.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v421 = bsl_r(v134, orr_r(v369, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v383.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v424 = bsl_r(v134, orr_r(v397, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v411.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							(v157, v158, v159, v160, v161, v162, v163, v164) = (v283, v288, v291, v294, v415, v418, v421, v424);
							break 'b22;
						} else {
							(v157, v158, v159, v160, v161, v162, v163, v164) = (v283, v288, v291, v294, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b22;
						}
					} else {
						(v157, v158, v159, v160, v161, v162, v163, v164) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b22;
					}
				}
				if ((v65 > 1u32)) {
					v426 = v157;
					v427 = and_r(v106, splat(0xffff));
					v428 = fla((fp as u64).wrapping_add(23552), 4);
					{ let v = v426; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v430 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
					v431 = v430;
					v432 = v427;
					v433 = { let v = words1(v431); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v435 = v433;
					{ let v = v158; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v438 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
					v440 = { let v = words1(v438); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v442 = v440;
					{ let v = v159; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v445 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
					v447 = { let v = words1(v445); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v449 = v447;
					{ let v = v160; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v452 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
					v454 = { let v = words1(v452); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v456 = v454;
					if ((!v127)) {
						{ let v = v161; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v462 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
						v464 = { let v = words1(v462); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v466 = v464;
						{ let v = v162; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v469 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
						v471 = { let v = words1(v469); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v473 = v471;
						{ let v = v163; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v476 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
						v478 = { let v = words1(v476); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v480 = v478;
						{ let v = v164; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v483 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
						v485 = { let v = words1(v483); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v487 = v485;
						(v138, v139, v140, v141, v142, v143, v144, v145) = (v435, v442, v449, v456, v466, v473, v480, v487);
						break 'b19;
					} else {
						(v138, v139, v140, v141, v142, v143, v144, v145) = (v435, v442, v449, v456, v161, v162, v163, v164);
						break 'b19;
					}
				} else {
					(v138, v139, v140, v141, v142, v143, v144, v145) = (v157, v158, v159, v160, v161, v162, v163, v164);
					break 'b19;
				}
			} else {
				(v138, v139, v140, v141, v142, v143, v144, v145) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b29: {
			v146 = fla((fp as u64).wrapping_add(18176), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v148 = fla((fp as u64).wrapping_add(18432), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v150 = v126;
			v151 = and_r(v117, v150);
			v152 = any(&v151);
			if v152 {
				v490 = add_r(v121, splat(1u32 as u32));
				v494 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v490.0[r], v151.0[r])));
				v498 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v121.0[r], v151.0[r])));
				v499 = add_r(v498, v107);
				(v503, v504, v505) = (v151, v499, v32);
				'l28: loop {
					v506 = any(&v503);
					if v506 {
						v509 = clt_r(v504, v494);
						v510 = and_r(v503, v509);
						v511 = any(&v510);
						if v511 {
							v515 = mul64(cat_w(v504, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v517 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v504.0[r], v510.0[r])));
							v518 = v517;
							(v521, v522, v523) = (v510, 0u32, v518);
							'l45: loop {
								'b59: {
									v524 = any(&v521);
									if v524 {
										'b63: {
											v540 = (v522 < v63);
											if v540 {
												v545 = bsl_r(v521, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v523.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v540 { u32::MAX } else { 0 }));
												v548 = v545;
												break 'b63;
											} else {
												v548 = splat(if v540 { u32::MAX } else { 0 });
												break 'b63;
											}
										}
										v549 = v548;
										v550 = and_r(v521, v549);
										v551 = any(&v550);
										if v551 {
											'b82: {
												v553 = fla((fp as u64).wrapping_add(19712), 4);
												{ let v = v523; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v550, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
												v557 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r))));
												v558 = mul_r(v557, splat(2u32 as u32));
												v562 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v550, v558), 8);
												v563 = v18.wrapping_add(8u64);
												v564 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r))));
												v565 = mul_r(v564, splat(2u32 as u32));
												v569 = ld_u64((0u64.wrapping_add((v563 as u64))) as *const u8, ix_on(v550, v565), 8);
												v570 = lo::<1, 2>(v562);
												v572 = lo::<1, 2>(shr64(v562, (32u64 as u32) % 64));
												v573 = lo::<1, 2>(v569);
												v575 = lo::<1, 2>(shr64(v569, (32u64 as u32) % 64));
												v576 = and_r(v570, splat(65535u32 as u32));
												v577 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v570.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v127 {
													v580 = fla((fp as u64).wrapping_add(23552), 4);
													{ let v = v576; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v550, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
													v582 = fla((fp as u64).wrapping_add(24576), 4);
													{ let v = v141; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v550, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
													v584 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
													v585 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v584.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v589 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(0u32 as u32)), splat(1))), v138);
													v594 = orr_r(v589, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(1u32 as u32)), splat(1))), v139));
													v599 = orr_r(v594, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(2u32 as u32)), splat(1))), v140));
													v602 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(3u32 as u32)), splat(1)));
													v603 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r))));
													v605 = orr_r(v599, and_r(v602, v603));
													v606 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
													v610 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v605.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v606, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v613 = v610;
													break 'b82;
												} else {
													if v128 {
														v631 = fla((fp as u64).wrapping_add(23552), 4);
														{ let v = v576; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v550, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v633 = fla((fp as u64).wrapping_add(24576), 4);
														{ let v = v141; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v550, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v635 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
														v636 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v635.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
														v640 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(0u32 as u32)), splat(1))), v138);
														v645 = orr_r(v640, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(1u32 as u32)), splat(1))), v139));
														v650 = orr_r(v645, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(2u32 as u32)), splat(1))), v140));
														v653 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(3u32 as u32)), splat(1)));
														v654 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r))));
														v656 = orr_r(v650, and_r(v653, v654));
														v661 = orr_r(v656, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(4u32 as u32)), splat(1))), v142));
														v666 = orr_r(v661, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(5u32 as u32)), splat(1))), v143));
														v671 = orr_r(v666, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(6u32 as u32)), splat(1))), v144));
														v676 = orr_r(v671, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(7u32 as u32)), splat(1))), v145));
														v677 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
														v681 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v676.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v677, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
														v613 = v681;
														break 'b82;
													} else {
														v686 = add64(splat64(v16 as u64), mul64(cat_w(mul_r(v576, splat(v67 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v690 = iffe0b0e71ee6c51d(cx, fp.wrapping_add(23552), v550, v686, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v570.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v123);
														v691 = v690;
														v613 = v691;
														break 'b82;
													}
												}
											}
											'b90: {
												v614 = ceq_r(v577, splat(1u32 as u32));
												v615 = clt_r(v613, v572);
												v616 = and_r(v614, splat(1));
												v618 = and_r(v616, and_r(v615, splat(1)));
												v619 = ceq_r(v577, splat(0u32 as u32));
												v620 = ceq_r(v613, v572);
												v621 = and_r(v619, splat(1));
												v625 = cne_r(orr_r(v618, and_r(v621, and_r(v620, splat(1)))), R([vdupq_n_u32(0); 1]));
												v627 = ceq_r(v577, splat(2u32 as u32));
												v628 = and_r(v550, v627);
												v629 = any(&v628);
												if v629 {
													v696 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v572, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v698 = and_r(v613, splat(0xffff));
													v699 = clt_r(v698, splat(512u32 as u32));
													v700 = v699;
													v701 = and_r(v628, v700);
													v706 = lda_u32(add64(v696, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v698.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v701);
													v712 = bsl_r(v628, and_r(v699, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v706.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v698, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v625);
													v715 = v712;
													break 'b90;
												} else {
													v715 = v625;
													break 'b90;
												}
											}
											v717 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v715, splat(1)));
											v718 = and_r(v717, v573);
											v724 = bsl_r(v550, orr_r(v718, and_r(mvn_r(v717), v575)), v523);
											v725 = bic_r(v550, v116);
											v726 = any(&v725);
											if v726 {
												v728 = v522.wrapping_add(1u32);
												(v521, v522, v523) = (v725, v728, v724);
												continue 'l45;
											} else {
												v526 = v724;
												break 'b59;
											}
										} else {
											v526 = v523;
											break 'b59;
										}
									} else {
										v526 = v523;
										break 'b59;
									}
								}
								'b72: {
									v527 = bic_r(v510, v116);
									v528 = v526;
									v530 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v528.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v531 = and_r(v527, v530);
									v532 = f32::from_bits(2143289344u32 as u32);
									{ let v = splat(v532.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v531, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									{ let v = splat(v532.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v531, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v535 = orr_r(v505, v531);
									v536 = bic_r(v527, v535);
									v537 = bic_r(v536, v116);
									v538 = any(&v537);
									if v538 {
										v733 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v528, splat((1i64 as i32) as u32)));
										v734 = fla((fp as u64).wrapping_add(19712), 4);
										v736 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v504.0[r], v537.0[r])));
										{ let v = v736; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v537, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v741 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v537, v733), 8);
										v742 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r))));
										v744 = (lo::<1, 2>(v741));
										v745 = fla((fp as u64).wrapping_add(23552), 4);
										{ let v = v744; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v537, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v747 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
										v748 = v747;
										v749 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r))));
										v750 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v742.0[r], v748.0[r], v749.0[r])));
										{ let v = v750; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v537, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v752 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r))));
										{ let v = ((lo::<1, 2>(shr64(v741, (32u64 as u32) % 64)))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v537, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v757 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
										v758 = v757;
										v759 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r))));
										v760 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v752.0[r], v758.0[r], v759.0[r])));
										{ let v = v760; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v537, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										break 'b72;
									} else {
										break 'b72;
									}
								}
								v764 = bic_r(v510, v535);
								v765 = bic_r(v764, v116);
								v766 = any(&v765);
								if v766 {
									v768 = add_r(v504, splat(v65 as u32));
									(v503, v504, v505) = (v765, v768, v535);
									continue 'l28;
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					} else {
						break 'b29;
					}
				}
			} else {
				break 'b29;
			}
		}
		if v118 {
			'b48: {
				v771 = v65.wrapping_shr(1u32 as u32);
				if v118 {
					if ((v771 > 0u32)) {
						v774 = v771;
						'l52: loop {
							v776 = (v774.wrapping_mul(v104) as u16);
							v777 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r))));
							v778 = fla((fp as u64).wrapping_add(23552), 4);
							{ let v = v777; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v780 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
							v781 = fla((fp as u64).wrapping_add(24576), 4);
							{ let v = v780; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v783 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r))));
							v784 = v783;
							v785 = v784;
							v786 = (v776 as u32);
							v787 = { let v = words1(v785); let l = words1(splat(v786 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v787; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v790 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r))));
							v791 = v790;
							v792 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v792.0[r], v791.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v795 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = v795; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v797 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = v797; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v799 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r))));
							v800 = v799;
							v802 = { let v = words1(v800); let l = words1(splat(v786 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v802; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v805 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r))));
							v806 = v805;
							v807 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v807.0[r], v806.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							if v118 {
								v822 = v774.wrapping_shr(1u32 as u32);
								if v118 {
									if ((v822 > 0u32)) {
										v774 = v822;
										continue 'l52;
									} else {
										break 'b48;
									}
								} else {
									break 'b48;
								}
							} else {
								break 'b48;
							}
						}
					} else {
						break 'b48;
					}
				} else {
					break 'b48;
				}
			}
			v813 = and_r(v126, ceq_r(v107, splat(0u32 as u32)));
			v814 = and_r(v117, v813);
			v815 = any(&v814);
			if v815 {
				v830 = mul_r(splat(2u32 as u32), v125);
				v833 = add64(splat64(v24 as u64), mul64(cat_w(v830, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v834 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r))));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v834, v830, v814); for r in 0..1 { scatter_u32((0u64.wrapping_add((v24 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v836 = add_r(v830, splat(1u32 as u32));
				v839 = add64(splat64(v24 as u64), mul64(cat_w(v836, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v840 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r))));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v840, v836, v814); for r in 0..1 { scatter_u32((0u64.wrapping_add((v24 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				return;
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

/// `rootWeightsBatchKernel`'s region 1 (Split(153, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f7069562e62460c(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v79: u64;
	let mut v58: R<1>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v160: u64;
	let mut v161: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v79 = (st.add(96) as *const u64).read_unaligned();
	v155 = ceq_r(v58, splat(0u32 as u32));
	v156 = any(&v155);
	if v156 {
		v160 = v7.wrapping_add((((v57 as u64)).wrapping_mul(12u64)));
		v161 = v79.wrapping_add(0u64);
		core::ptr::copy((v161 as u64) as *const u8, (v160 as u64) as *mut u8, 12);
		return 4294967295;
	} else {
		return 4294967295;
	}
}

/// `packBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2321077493d443eb(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v3: R<1>;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v13: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v78: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v104: u32;
	'b5: {
		v3 = k;
		v4 = (*cx.argv.add(0) as u64);
		v5 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = R([vdupq_n_u32(0); 1]);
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
	v53 = and_r(v3, v52);
	v54 = bic_r(v3, v53);
	v55 = any(&v54);
	if v55 {
		'b15: {
			v57 = mul_r(splat(32u32 as u32), v50);
			v58 = bsl_r(v54, { let w0 = words1(v57); let w1 = words1(splat(v17 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			if v55 {
				(v61, v62, v63, v64) = (v54, 0u32, v13, splat(0u32 as u32));
				'l14: loop {
					'b20: {
						v65 = add_r(v58, splat(v62 as u32));
						v66 = cge_r(v65, splat(v15 as u32));
						v67 = mul_r(v65, splat(v17 as u32));
						v71 = orr_r(v66, cge_r(v67, add_r(v57, splat(32u32 as u32))));
						v72 = and_r(v61, v71);
						v73 = orr_r(v63, v72);
						v74 = bic_r(v61, v73);
						v75 = bic_r(v74, v53);
						v76 = any(&v75);
						if v76 {
							v82 = v67;
							v84 = sub_r(v82, v57);
							v88 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v5 as u64))) as *const u32, v65.0[r], v75.0[r])));
							v90 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v84.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v91 = bic_r(v75, v90);
							v93 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v88.0[r], vreinterpretq_s32_u32(vandq_u32(v84.0[r], vdupq_n_u32(31))))));
							v99 = bsl_r(v75, orr_r(v64, bsl_r(v91, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v88.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v84).0[r], vdupq_n_u32(31))))))), v93)), v64);
							v102 = v99;
							break 'b20;
						} else {
							v102 = v64;
							break 'b20;
						}
					}
					if v76 {
						v104 = v62.wrapping_add(1u32);
						if v76 {
							if ((v104 < 34u32)) {
								(v61, v62, v63, v64) = (v75, v104, v73, v102);
								continue 'l14;
							} else {
								v78 = v102;
								break 'b15;
							}
						} else {
							v78 = v102;
							break 'b15;
						}
					} else {
						v78 = v102;
						break 'b15;
					}
				}
			} else {
				v78 = splat(0u32 as u32);
				break 'b15;
			}
		}
		if v55 {
			{ let v: R<1> = v78; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v54.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictValuesForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i233b63f35a0eb2d4(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i8ac6c38fb0f38cdd(cx, k, st),
		1 => id5782ad3e62fedba(cx, k, st),
		_ => 4294967295,
	}
}

