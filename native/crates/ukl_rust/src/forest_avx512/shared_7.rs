//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `bestSplitAndAssignBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5926feec0052be5(cx: Cx) {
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
					v207 = fla((cx.fp as u64).wrapping_add(27648), 8);
					zrob((cx.fp as u64).wrapping_add(27648), &v178, 8);
					{ let i = words1(iota(0)); stj_u32(v178, v204, |j| (((cx.fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v210 = fla((cx.fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v178, splat(v146 as u32), |j| (((cx.fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v217 = v19.wrapping_add((((v62.wrapping_add(v105).wrapping_mul(v64).wrapping_add(v117) as u64)).wrapping_mul(8u64)));
					{ let f = at((cx.fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v178) & 15] as *const u8, (v217 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v190 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v191 = fla((cx.fp as u64).wrapping_add(27648), 8);
				st64n((cx.fp as u64).wrapping_add(27648) as u64, splat64(v16.wrapping_add((((v190 as u64)).wrapping_mul(40u64))) as u64));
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
									v260 = fla((cx.fp as u64).wrapping_add(30208), 4);
									v261 = f32::from_bits(2139095040u32 as u32);
									{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<1> = splat(v261.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v232.0[r], v.0[r], o)); } }
									v263 = ((-1i64 as i32) as i16);
									v264 = fla((cx.fp as u64).wrapping_add(30976), 12);
									zrob((cx.fp as u64).wrapping_add(30976), &v232, 12);
									zro(at((cx.fp as u64).wrapping_add(30976), iota(0), 12), &v232, 8);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30976)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v268 = fla((cx.fp as u64).wrapping_add(30980), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30980)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v270 = fla((cx.fp as u64).wrapping_add(30984), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30984)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v272 = fla((cx.fp as u64).wrapping_add(31488), 12);
									zrob((cx.fp as u64).wrapping_add(31488), &v232, 12);
									zro(at((cx.fp as u64).wrapping_add(31488), iota(0), 12), &v232, 8);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(31488)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v276 = fla((cx.fp as u64).wrapping_add(31492), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(31492)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v278 = fla((cx.fp as u64).wrapping_add(31496), 12);
									{ let i = words1(iota(0)); stj_u32(v232, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(31496)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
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
														v308 = fla((cx.fp as u64).wrapping_add(32768), 4);
														v309 = lda_u32(v300, v307);
														{ let p = ((cx.fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = v309; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v307.0[r], v.0[r], o)); } }
														v311 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
														v312 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(16 * r))));
														v314 = ({ let w0 = words1(v311); let w1 = words1(v312); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v315 = and_r(v307, v314);
														v316 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
														{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<1> = v316; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v315.0[r], v.0[r], o)); } }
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
												cpy(at((cx.fp as u64).wrapping_add(30976), iota(0), 12), l64(add64(v351, splat64(8u64 as u64))), &v339, 12);
												cpy(at((cx.fp as u64).wrapping_add(31488), iota(0), 12), l64(add64(v351, splat64(20u64 as u64))), &v339, 12);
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
												v384 = fla((cx.fp as u64).wrapping_add(32768), 4);
												{ let p = ((cx.fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v381.0[r], v.0[r], o)); } }
												if v382 {
													v414 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
													v415 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v381) as u64 * 4)) as *const u32).read_unaligned();
													if ((v415 < v68)) {
														(v390, v391, v392) = (v381, splat(0u32 as u32), v37);
														'l112: loop {
															v393 = v105.wrapping_mul(v68);
															v394 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
															v395 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v390) as u64 * 4)) as *const u32).read_unaligned();
															v400 = (((base_on(&v390, (v10.wrapping_add((((v393.wrapping_add(v395) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v403 = ceq_r(splat(v400 as u32), v287);
															v404 = and_r(v390, v403);
															v405 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
															v406 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v404) as u64 * 4)) as *const u32).read_unaligned();
															v407 = bsl_r(v404, splat(v406 as u32), v391);
															v408 = orr_r(v392, v404);
															v409 = bic_r(v390, v408);
															v410 = any(&v409);
															if v410 {
																v421 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
																{ let p = ((cx.fp as u64).wrapping_add(32768)) as *mut u32; let v: R<1> = add_r(v421, splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v409.0[r], v.0[r], o)); } }
																if v410 {
																	v426 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
																	v427 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v409) as u64 * 4)) as *const u32).read_unaligned();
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
										v468 = ld64n((cx.fp as u64).wrapping_add(27648) as u64);
										v471 = add64(v468, mul64(cat_w(v229, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										v472 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(16 * r))));
										sta_u32(v471, v232, v472);
										sta_u16(add64(v471, splat64(4u64 as u64)), v232, v288);
										sta_u16(add64(v471, splat64(6u64 as u64)), v232, v289);
										cpy(l64(add64(v471, splat64(8u64 as u64))), at((cx.fp as u64).wrapping_add(30976), iota(0), 12), &v232, 12);
										cpy(l64(add64(v471, splat64(20u64 as u64))), at((cx.fp as u64).wrapping_add(31488), iota(0), 12), &v232, 12);
										sta_u32(add64(v471, splat64(32u64 as u64)), v232, v259);
										sta_u32(add64(v471, splat64(36u64 as u64)), v232, v388);
										v486 = fla((cx.fp as u64).wrapping_add(32768), 4);
										zrob((cx.fp as u64).wrapping_add(32768), &v232, 4);
										{ let i = words1(iota(0)); stj_u16(v232, splat(v263 as i32 as u32), |j| (((cx.fp as u64).wrapping_add(32768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v489 = fla((cx.fp as u64).wrapping_add(32770), 4);
										{ let i = words1(iota(0)); stj_u16(v232, splat(v263 as i32 as u32), |j| (((cx.fp as u64).wrapping_add(32770)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v492 = add_r(splat(v190 as u32), v229);
										cpy(at(0u64.wrapping_add((v18 as u64)), v492, 4), at((cx.fp as u64).wrapping_add(32768), iota(0), 4), &v232, 4);
										v498 = ceq_r(v288, splat((-1i64 as i32) as u32));
										v499 = v498;
										v500 = bic_r(v232, v499);
										v501 = ld_u32(((cx.fp as u64).wrapping_add(30976)) as *const u8, iota(0), 12);
										v502 = ceq_r(v501, splat((0i64 as i32) as u32));
										v503 = v502;
										v504 = bic_r(v500, v503);
										v505 = ld_u32(((cx.fp as u64).wrapping_add(30980)) as *const u8, iota(0), 12);
										v507 = orr_r(v502, ceq_r(v505, splat((0i64 as i32) as u32)));
										v508 = v507;
										v509 = and_r(v500, v508);
										v510 = ld_u32(((cx.fp as u64).wrapping_add(31488)) as *const u8, iota(0), 12);
										v511 = ceq_r(v510, splat((0i64 as i32) as u32));
										v512 = v511;
										v513 = bic_r(v509, v512);
										v514 = ld_u32(((cx.fp as u64).wrapping_add(31492)) as *const u8, iota(0), 12);
										v518 = orr_r(v498, and_r(v507, orr_r(v511, ceq_r(v514, splat((0i64 as i32) as u32)))));
										v519 = bsl_r(v232, v518, splat(if false { u32::MAX } else { 0 }));
										if ((v226 == (0i64 as i32))) {
											v523 = bsl_r(v232, v259, v221);
											v524 = bsl_r(v232, v518, v222);
											v526 = ceq_r(v519, R([vdupq_n_u32(0); 1]));
											v527 = and_r(v232, v526);
											v528 = any(&v527);
											if v528 {
												v531 = ld_u32(((cx.fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v532 = ld_u32(((cx.fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v533 = { let w0 = words1(v531); let w1 = words1(v532); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v535 = bsl_r(v527, v533, v223);
												v536 = ld_u32(((cx.fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v537 = ld_u32(((cx.fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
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
									v550 = fla((cx.fp as u64).wrapping_add(30208), 4);
									v551 = (v549.count_ones() as u32);
									{ let v: R<1> = splat(v551 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(30208)) as *mut u32).add(16 * r), v.0[r]); } }
									v553 = bits(&v548) as u32;
									v557 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v553 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v176.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
									v558 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(16 * r))));
									v559 = (((cx.fp as u64).wrapping_add(30208).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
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
														v702 = ld64n((cx.fp as u64).wrapping_add(27648) as u64);
														v704 = add64(v702, mul64(v656, splat64(40u64 as u64)));
														v706 = lda_i16(add64(v704, splat64(4u64 as u64)), v661);
														v707 = fla((cx.fp as u64).wrapping_add(32512), 12);
														cpy(at((cx.fp as u64).wrapping_add(32512), iota(0), 12), l64(add64(v704, splat64(8u64 as u64))), &v661, 12);
														v710 = fla((cx.fp as u64).wrapping_add(33024), 12);
														cpy(at((cx.fp as u64).wrapping_add(33024), iota(0), 12), l64(add64(v704, splat64(20u64 as u64))), &v661, 12);
														v714 = ceq_r(v706, splat((-1i64 as i32) as u32));
														v715 = v714;
														v716 = bic_r(v661, v715);
														v717 = ld_u32(((cx.fp as u64).wrapping_add(32512)) as *const u8, iota(0), 12);
														v718 = ceq_r(v717, splat((0i64 as i32) as u32));
														v719 = v718;
														v720 = bic_r(v716, v719);
														v721 = fla((cx.fp as u64).wrapping_add(32516), 12);
														v722 = ld_u32(((cx.fp as u64).wrapping_add(32516)) as *const u8, iota(0), 12);
														v724 = orr_r(v718, ceq_r(v722, splat((0i64 as i32) as u32)));
														v725 = v724;
														v726 = and_r(v716, v725);
														v727 = ld_u32(((cx.fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v728 = ceq_r(v727, splat((0i64 as i32) as u32));
														v729 = v728;
														v730 = bic_r(v726, v729);
														v731 = fla((cx.fp as u64).wrapping_add(33028), 12);
														v732 = ld_u32(((cx.fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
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
														v762 = fla((cx.fp as u64).wrapping_add(32520), 12);
														v763 = ld_u32(((cx.fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v764 = fla((cx.fp as u64).wrapping_add(33032), 12);
														v765 = ld_u32(((cx.fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v766 = { let w0 = words1(v763); let w1 = words1(v765); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v768 = bsl_r(v740, v766, splat(0u32 as u32));
														v769 = ld_u32(((cx.fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v770 = ld_u32(((cx.fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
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
											v679 = { let v = words1(v675); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v680 = (v679 as i32);
											v682 = ceq_r(v676, R([vdupq_n_u32(0); 1]));
											v683 = bits(&v682) as u32;
											v684 = fla((cx.fp as u64).wrapping_add(32768), 4);
											v685 = (v683.count_ones() as u32);
											{ let v: R<1> = splat(v685 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(32768)) as *mut u32).add(16 * r), v.0[r]); } }
											v687 = bits(&v682) as u32;
											v691 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v687 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v176.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v692 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32768)) as *const u32).add(16 * r))));
											v693 = (((cx.fp as u64).wrapping_add(32768).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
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
												v873 = fla((cx.fp as u64).wrapping_add(34560), 4);
												zrob((cx.fp as u64).wrapping_add(34560), &v682, 4);
												v875 = ld_u32((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v682, v655), 8);
												{ let i = words1(iota(0)); stj_u16(v682, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v875.0[r])))))), |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v878 = fla((cx.fp as u64).wrapping_add(34562), 4);
												v879 = ld_u32((0u64.wrapping_add((v167 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v682, v655), 8);
												{ let i = words1(iota(0)); stj_u16(v682, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v879.0[r])))))), |j| (((cx.fp as u64).wrapping_add(34562)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v883 = add_r(splat(v190 as u32), v655);
												cpy(at(0u64.wrapping_add((v18 as u64)), v883, 4), at((cx.fp as u64).wrapping_add(34560), iota(0), 4), &v682, 4);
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
							v666 = fla((cx.fp as u64).wrapping_add(30208), 4);
							v667 = add_r(splat(v664 as u32), v176);
							{ let v: R<1> = v667; for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(30208)) as *mut u32).add(16 * r), v.0[r]); } }
							v891 = v7;
							'l135: loop {
								'b158: {
									v892 = any(&v891);
									if v892 {
										v898 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(16 * r))));
										v900 = clt_r(v898, splat(v235 as u32));
										v901 = and_r(v891, v900);
										v902 = any(&v901);
										if v902 {
											v905 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(16 * r))));
											v909 = ld_u16((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v901, v905), 2);
											v910 = cat_w(v909, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v909); stj_u8(v901, splat(0u8 as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(0u32 as u32), v909, v901); for r in 0..1 { scatter_u32((0u64.wrapping_add((v165 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
											if v902 {
												v918 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(16 * r))));
												{ let p = ((cx.fp as u64).wrapping_add(30208)) as *mut u32; let v: R<1> = add_r(v918, splat(16u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v901.0[r], v.0[r], o)); } }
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
								{ let v: R<1> = splat(v895 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(30208)) as *mut u32).add(16 * r), v.0[r]); } }
								(v923, v924) = (v7, v667);
								'l170: loop {
									v925 = any(&v923);
									if v925 {
										v927 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30208)) as *const u32).add(16 * r))));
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

/// `predictForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5ab48005bdf4628(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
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
	let mut v26: u32;
	let mut v33: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v89: u32;
	let mut v94: u32;
	let mut v122: bool;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v636: R<1>;
	let mut v402: bool;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v411: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: u32;
	let mut v419: R<1>;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v420: bool;
	let mut v434: bool;
	let mut v422: R<1>;
	let mut v197: u64;
	let mut v199: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: f32;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v206: R<2>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v606: R<1>;
	let mut v607: R<2>;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v212: u64;
	let mut v214: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v447: R<2>;
	let mut v452: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v471: R<1>;
	let mut v476: R<1>;
	let mut v481: R<1>;
	let mut v486: R<1>;
	let mut v490: R<1>;
	let mut v493: R<1>;
	let mut v632: R<1>;
	let mut v227: u64;
	let mut v229: u32;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v511: R<1>;
	let mut v515: R<1>;
	let mut v520: R<1>;
	let mut v525: R<1>;
	let mut v530: R<1>;
	let mut v535: R<1>;
	let mut v540: R<1>;
	let mut v545: R<1>;
	let mut v550: R<1>;
	let mut v554: R<1>;
	let mut v559: R<2>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v569: R<2>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v579: R<1>;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v241: u64;
	let mut v243: u32;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v589: R<1>;
	let mut v592: R<1>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v601: u32;
	let mut v255: u64;
	let mut v257: u32;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v281: u64;
	let mut v283: u32;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v295: u64;
	let mut v297: u32;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v309: u64;
	let mut v311: u32;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v323: u64;
	let mut v325: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v351: u64;
	let mut v353: u32;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v365: u64;
	let mut v367: u32;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v379: u64;
	let mut v381: u32;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v395: R<1>;
	'b5: {
		v13 = k;
		v14 = (*cx.argv.add(0) as u64);
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u32).read_unaligned();
		v33 = R([vdupq_n_u32(0); 1]);
		v58 = (((v14 as u64)) as *const u32).read_unaligned();
		v60 = (((v14.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v14.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v71 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v75 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v71 >= v75)) {
				return 4294967295;
			} else {
				v80 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v85 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v80 >= v85)) {
					return 4294967295;
				} else {
					v89 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v94 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v89 >= v94)) {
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
	'b14: {
		v99 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v100 = iota(cx.lid0);
		v101 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v102 = and_r(v100, splat(0xffff));
		v105 = ((((v101 as u16)) as u32)).checked_div(v66).unwrap_or(0);
		v106 = v102;
		v107 = bsl_r(v13, { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v108 = bsl_r(v13, { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = bsl_r(v13, { let w0 = words1(v110); let w1 = words1(splat(v111 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v114 = sub_r(v110, mul_r(v112, splat(v111 as u32)));
		v116 = add_r(mul_r(v114, splat(v60 as u32)), v112);
		v117 = clt_r(v110, splat(v58 as u32));
		v118 = v117;
		v119 = and_r(v13, v118);
		v120 = any(&v119);
		if v120 {
			'b17: {
				v122 = (v62 <= 8u32);
				v123 = (v62 <= 16u32);
				if v123 {
					'b20: {
						if ((0u32 < v62)) {
							v155 = v15.wrapping_add((((0u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v157 = (((v16.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v159 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v155, ((v157 as u16)), v114);
							v160 = v159;
							v163 = v160;
							break 'b20;
						} else {
							v163 = splat(0u32 as u32);
							break 'b20;
						}
					}
					'b27: {
						if ((1u32 < v62)) {
							v169 = v15.wrapping_add((((1u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v171 = (((v16.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v173 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v169, ((v171 as u16)), v114);
							v174 = v173;
							v177 = v174;
							break 'b27;
						} else {
							v177 = splat(0u32 as u32);
							break 'b27;
						}
					}
					'b33: {
						if ((2u32 < v62)) {
							v183 = v15.wrapping_add((((2u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v185 = (((v16.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v187 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v183, ((v185 as u16)), v114);
							v188 = v187;
							v191 = v188;
							break 'b33;
						} else {
							v191 = splat(0u32 as u32);
							break 'b33;
						}
					}
					'b41: {
						if ((3u32 < v62)) {
							v197 = v15.wrapping_add((((3u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v199 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v201 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v197, ((v199 as u16)), v114);
							v202 = v201;
							v205 = v202;
							break 'b41;
						} else {
							v205 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						v206 = fla((cx.fp as u64).wrapping_add(19968), 4);
						if ((4u32 < v62)) {
							v212 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v214 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v216 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v212, ((v214 as u16)), v114);
							v217 = v216;
							v220 = v217;
							break 'b50;
						} else {
							v220 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<1> = v220; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v119.0[r], v.0[r], o)); } }
						if ((5u32 < v62)) {
							v227 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v229 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v231 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v227, ((v229 as u16)), v114);
							v232 = v231;
							v235 = v232;
							break 'b60;
						} else {
							v235 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b66: {
						if ((6u32 < v62)) {
							v241 = v15.wrapping_add((((6u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v243 = (((v16.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v245 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v241, ((v243 as u16)), v114);
							v246 = v245;
							v249 = v246;
							break 'b66;
						} else {
							v249 = splat(0u32 as u32);
							break 'b66;
						}
					}
					'b71: {
						if ((7u32 < v62)) {
							v255 = v15.wrapping_add((((7u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v257 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v259 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v255, ((v257 as u16)), v114);
							v260 = v259;
							v263 = v260;
							break 'b71;
						} else {
							v263 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v265 = orr_r(v163, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v267 = orr_r(v191, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v205.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v268 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(16 * r))));
					v270 = orr_r(v268, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v235.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v272 = orr_r(v249, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v263.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					if ((!v122)) {
						'b76: {
							if ((8u32 < v62)) {
								v281 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v283 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v285 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v281, ((v283 as u16)), v114);
								v286 = v285;
								v289 = v286;
								break 'b76;
							} else {
								v289 = splat(0u32 as u32);
								break 'b76;
							}
						}
						'b79: {
							if ((9u32 < v62)) {
								v295 = v15.wrapping_add((((9u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v297 = (((v16.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v299 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v295, ((v297 as u16)), v114);
								v300 = v299;
								v303 = v300;
								break 'b79;
							} else {
								v303 = splat(0u32 as u32);
								break 'b79;
							}
						}
						'b82: {
							if ((10u32 < v62)) {
								v309 = v15.wrapping_add((((10u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v311 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v313 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v309, ((v311 as u16)), v114);
								v314 = v313;
								v317 = v314;
								break 'b82;
							} else {
								v317 = splat(0u32 as u32);
								break 'b82;
							}
						}
						'b85: {
							if ((11u32 < v62)) {
								v323 = v15.wrapping_add((((11u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v325 = (((v16.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v327 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v323, ((v325 as u16)), v114);
								v328 = v327;
								v331 = v328;
								break 'b85;
							} else {
								v331 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b88: {
							if ((12u32 < v62)) {
								v337 = v15.wrapping_add((((12u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v339 = (((v16.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v341 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v337, ((v339 as u16)), v114);
								v342 = v341;
								v345 = v342;
								break 'b88;
							} else {
								v345 = splat(0u32 as u32);
								break 'b88;
							}
						}
						'b91: {
							if ((13u32 < v62)) {
								v351 = v15.wrapping_add((((13u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v353 = (((v16.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v355 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v351, ((v353 as u16)), v114);
								v356 = v355;
								v359 = v356;
								break 'b91;
							} else {
								v359 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b94: {
							if ((14u32 < v62)) {
								v365 = v15.wrapping_add((((14u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v367 = (((v16.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v369 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v365, ((v367 as u16)), v114);
								v370 = v369;
								v373 = v370;
								break 'b94;
							} else {
								v373 = splat(0u32 as u32);
								break 'b94;
							}
						}
						'b97: {
							if ((15u32 < v62)) {
								v379 = v15.wrapping_add((((15u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v381 = (((v16.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v383 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v379, ((v381 as u16)), v114);
								v384 = v383;
								v387 = v384;
								break 'b97;
							} else {
								v387 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v389 = orr_r(v289, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v303.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v391 = orr_r(v317, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v331.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v393 = orr_r(v345, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v359.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v395 = orr_r(v373, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v387.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						(v133, v134, v135, v136, v137, v138, v139, v140) = (v265, v267, v270, v272, v389, v391, v393, v395);
						break 'b17;
					} else {
						(v133, v134, v135, v136, v137, v138, v139, v140) = (v265, v267, v270, v272, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v133, v134, v135, v136, v137, v138, v139, v140) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b17;
				}
			}
			v141 = add_r(v112, splat(1u32 as u32));
			v145 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v141.0[r], v119.0[r])));
			v149 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v112.0[r], v119.0[r])));
			v150 = add_r(v149, v108);
			(v397, v398, v399, v400, v401) = (v119, v150, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v402 = any(&v397);
				if v402 {
					v405 = clt_r(v398, v145);
					v406 = and_r(v397, v405);
					v407 = any(&v406);
					if v407 {
						v411 = mul64(cat_w(v398, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v413 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v398.0[r], v406.0[r])));
						v414 = v413;
						(v417, v418, v419) = (v406, 0u32, v414);
						'l32: loop {
							'b40: {
								v420 = any(&v417);
								if v420 {
									'b42: {
										v434 = (v418 < v64);
										if v434 {
											v439 = bsl_r(v417, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v419.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v434 { u32::MAX } else { 0 }));
											v442 = v439;
											break 'b42;
										} else {
											v442 = splat(if v434 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									v443 = v442;
									v444 = and_r(v417, v443);
									v445 = any(&v444);
									if v445 {
										'b57: {
											v447 = fla((cx.fp as u64).wrapping_add(19968), 4);
											{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v419.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v444.0[r], v.0[r], o)); } }
											v452 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(16 * r))));
											v456 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v452.0[r], v444.0[r])));
											v457 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(16 * r))));
											v458 = add_r(v457, splat(1u32 as u32));
											v462 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v458.0[r], v444.0[r])));
											v463 = and_r(v456, splat(65535u32 as u32));
											v464 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v456.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v122 {
												v467 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v463.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v471 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v467, splat(0u32 as u32)), splat(1))), v133);
												v476 = orr_r(v471, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v467, splat(1u32 as u32)), splat(1))), v134));
												v481 = orr_r(v476, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v467, splat(2u32 as u32)), splat(1))), v135));
												v486 = orr_r(v481, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v467, splat(3u32 as u32)), splat(1))), v136));
												v490 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v486.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v463, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v493 = v490;
												break 'b57;
											} else {
												if v123 {
													v511 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v463.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v515 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(0u32 as u32)), splat(1))), v133);
													v520 = orr_r(v515, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(1u32 as u32)), splat(1))), v134));
													v525 = orr_r(v520, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(2u32 as u32)), splat(1))), v135));
													v530 = orr_r(v525, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(3u32 as u32)), splat(1))), v136));
													v535 = orr_r(v530, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(4u32 as u32)), splat(1))), v137));
													v540 = orr_r(v535, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(5u32 as u32)), splat(1))), v138));
													v545 = orr_r(v540, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(6u32 as u32)), splat(1))), v139));
													v550 = orr_r(v545, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(7u32 as u32)), splat(1))), v140));
													v554 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v550.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v463, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v493 = v554;
													break 'b57;
												} else {
													v559 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v463, splat(v68 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v563 = i445bf51bda385124(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v444, v559, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v456.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v114);
													v564 = v563;
													v493 = v564;
													break 'b57;
												}
											}
										}
										'b65: {
											v494 = ceq_r(v464, splat(1u32 as u32));
											v495 = clt_r(v493, v462);
											v496 = and_r(v494, splat(1));
											v498 = and_r(v496, and_r(v495, splat(1)));
											v499 = ceq_r(v464, splat(0u32 as u32));
											v500 = ceq_r(v493, v462);
											v501 = and_r(v499, splat(1));
											v505 = cne_r(orr_r(v498, and_r(v501, and_r(v500, splat(1)))), R([vdupq_n_u32(0); 1]));
											v507 = ceq_r(v464, splat(2u32 as u32));
											v508 = and_r(v444, v507);
											v509 = any(&v508);
											if v509 {
												v569 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v462, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v571 = and_r(v493, splat(0xffff));
												v572 = clt_r(v571, splat(512u32 as u32));
												v573 = v572;
												v574 = and_r(v508, v573);
												v579 = lda_u32(add64(v569, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v571.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v574);
												v585 = bsl_r(v508, and_r(v572, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v579.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v571, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v505);
												v588 = v585;
												break 'b65;
											} else {
												v588 = v505;
												break 'b65;
											}
										}
										v589 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(16 * r))));
										v592 = add_r(v589, sub_r(splat(3u32 as u32), and_r(v588, splat(1))));
										v596 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v592.0[r], v444.0[r])));
										v599 = bsl_r(v444, v596, v419);
										if v445 {
											v601 = v418.wrapping_add(1u32);
											(v417, v418, v419) = (v444, v601, v599);
											continue 'l32;
										} else {
											v422 = v599;
											break 'b40;
										}
									} else {
										v422 = v419;
										break 'b40;
									}
								} else {
									v422 = v419;
									break 'b40;
								}
							}
							'b49: {
								v423 = v422;
								v425 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v423.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v426 = and_r(v406, v425);
								v427 = f32::from_bits(2143289344u32 as u32);
								v428 = bsl_r(v426, splat(v427.to_bits()), v400);
								v429 = bsl_r(v426, splat(v427.to_bits()), v401);
								v430 = orr_r(v399, v426);
								v431 = bic_r(v406, v430);
								v432 = any(&v431);
								if v432 {
									v606 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v423, splat((1i64 as i32) as u32)));
									v607 = fla((cx.fp as u64).wrapping_add(19968), 4);
									v609 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v398.0[r], v431.0[r])));
									{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<1> = v609; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v431.0[r], v.0[r], o)); } }
									v611 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(16 * r))));
									v612 = mul_r(splat(2u32 as u32), v606);
									v616 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v612.0[r], v431.0[r])));
									v617 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v611.0[r], v616.0[r], v429.0[r])));
									v618 = bsl_r(v431, v617, v429);
									v619 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(16 * r))));
									v620 = add_r(v612, splat(1u32 as u32));
									v624 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v620.0[r], v431.0[r])));
									v625 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v619.0[r], v624.0[r], v428.0[r])));
									v626 = bsl_r(v431, v625, v428);
									(v629, v630) = (v626, v618);
									break 'b49;
								} else {
									(v629, v630) = (v428, v429);
									break 'b49;
								}
							}
							if v432 {
								v632 = add_r(v398, splat(v66 as u32));
								(v397, v398, v399, v400, v401) = (v431, v632, v430, v629, v630);
								continue 'l21;
							} else {
								(v126, v127) = (v630, v629);
								break 'b14;
							}
						}
					} else {
						(v126, v127) = (v401, v400);
						break 'b14;
					}
				} else {
					(v126, v127) = (v401, v400);
					break 'b14;
				}
			}
		} else {
			(v126, v127) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b22: {
		if ((v66 != 1u32)) {
			v636 = mul_r(splat((2i64 as i32) as u32), v102);
			sta_u32(add64(splat64(v24 as u64), mul64(sx64(v636), splat64(4u64 as u64))), v13, v126);
			sta_u32(add64(splat64(v24 as u64), mul64(sx64(add_r(v636, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v13, v127);
			break 'b22;
		} else {
			break 'b22;
		}
	}
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(80) as *mut u32).write_unaligned(v66);
	(st.add(96) as *mut u32).write_unaligned(v105);
	(st.add(112) as *mut R<1>).write_unaligned(v107);
	(st.add(176) as *mut R<1>).write_unaligned(v108);
	(st.add(240) as *mut R<1>).write_unaligned(v116);
	(st.add(304) as *mut R<1>).write_unaligned(v117);
	(st.add(368) as *mut R<1>).write_unaligned(v119);
	(st.add(432) as *mut bool).write_unaligned(v120);
	(st.add(448) as *mut R<1>).write_unaligned(v126);
	(st.add(512) as *mut R<1>).write_unaligned(v127);
	return 1;
}

/// `markCodesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec7e92a91d675337(cx: Cx, k: R<1>) {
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
		v53 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v47.0[r])));
		v55 = clt_r(v53, splat(v12 as u32));
		v56 = bic_r(v47, v55);
		v57 = bsl_r(v56, splat(v12 as u32), v53);
		{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(1u32 as u32), v57, v47); for r in 0..1 { scatter_u32((0u64.wrapping_add((v4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(529, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if845858eb025a468(cx: Cx, st: *mut u8) -> u32 {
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
	v73 = (st.add(576) as *const u32).read_unaligned();
	v110 = (st.add(592) as *const u32).read_unaligned();
	v112 = (st.add(608) as *const R<1>).read_unaligned();
	v113 = (st.add(672) as *const R<1>).read_unaligned();
	v121 = (st.add(736) as *const R<1>).read_unaligned();
	v126 = (st.add(800) as *const R<1>).read_unaligned();
	v127 = (st.add(864) as *const R<1>).read_unaligned();
	v128 = (st.add(928) as *const bool).read_unaligned();
	v135 = (st.add(944) as *const R<1>).read_unaligned();
	v136 = (st.add(1008) as *const R<1>).read_unaligned();
	if ((v73 == 1u32)) {
		if v128 {
			v538 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v135, v538, v127); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v543 = add_r(v538, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v136, v543, v127); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v535 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v536 = any(&v535);
		if v536 {
			'b11: {
				v550 = fla((cx.fp as u64).wrapping_add(19200), 4);
				{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v535.0[r], v.0[r], o)); } }
				if v536 {
					if ((0u32 < v73)) {
						(v554, v555) = (0u32, splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v558 = mul_r(splat(2u32 as u32), add_r(splat(v554.wrapping_mul(v110) as u32), v112));
							v562 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v558.0[r], v535.0[r])));
							v563 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v555.0[r], v562.0[r])));
							v564 = add_r(v558, splat(1u32 as u32));
							v568 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v564.0[r], v535.0[r])));
							v569 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(16 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v569.0[r], v568.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v535.0[r], v.0[r], o)); } }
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
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v573, v574, v535); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v579 = add_r(v574, splat(1u32 as u32));
			v582 = add64(splat64(v32 as u64), mul64(cat_w(v579, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v583 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(16 * r))));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v583, v579, v535); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

