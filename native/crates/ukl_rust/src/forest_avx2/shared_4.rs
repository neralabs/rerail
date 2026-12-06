//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `bestSplitAndAssignBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73b8cafd1ca97959(cx: Cx, k: R<1>) {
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
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: bool;
	let mut v147: u32;
	let mut v143: u32;
	let mut v145: u32;
	let mut v148: u16;
	let mut v149: u32;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: u16;
	let mut v161: u16;
	let mut v162: u32;
	let mut v166: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v172: u64;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v195: u32;
	let mut v198: u64;
	let mut v199: i32;
	let mut v200: bool;
	let mut v207: R<1>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v220: u64;
	let mut v223: u16;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: u32;
	let mut v239: u32;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v229: i32;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v582: u32;
	let mut v263: R<1>;
	let mut v261: R<1>;
	let mut v255: bool;
	let mut v588: u32;
	let mut v264: f32;
	let mut v265: i16;
	let mut v266: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v532: u32;
	let mut v590: u32;
	let mut v593: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: u32;
	let mut v537: u32;
	let mut v538: u32;
	let mut v542: R<1>;
	let mut v600: u32;
	let mut v598: u32;
	let mut v594: u32;
	let mut v323: u32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v572: u16;
	let mut v601: u32;
	let mut v603: bool;
	let mut v294: u32;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v364: bool;
	let mut v553: R<2>;
	let mut v556: u32;
	let mut v557: R<1>;
	let mut v550: u32;
	let mut v611: bool;
	let mut v606: u32;
	let mut v608: u32;
	let mut v609: bool;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v564: bool;
	let mut v612: bool;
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
	let mut v386: R<1>;
	let mut v624: u64;
	let mut v407: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v459: R<2>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v479: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v635: u32;
	let mut v397: u32;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v429: R<1>;
	let mut v432: R<2>;
	let mut v433: R<1>;
	let mut v436: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v638: i16;
	let mut v639: u32;
	let mut v640: u32;
	let mut v657: u32;
	let mut v658: u32;
	let mut v414: u32;
	let mut v439: u32;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v642: i32;
	let mut v647: R<1>;
	let mut v648: R<2>;
	let mut v650: R<2>;
	let mut v651: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v659: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v942: u64;
	let mut v441: u64;
	let mut v442: R<2>;
	let mut v444: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v888: bool;
	let mut v948: u32;
	let mut v946: u32;
	let mut v449: u32;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v690: R<2>;
	let mut v692: R<1>;
	let mut v693: R<2>;
	let mut v696: R<2>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<2>;
	let mut v708: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<2>;
	let mut v718: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v670: u32;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: u32;
	let mut v675: u32;
	let mut v676: u32;
	let mut v680: R<1>;
	let mut v681: bool;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v763: u32;
	let mut v764: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v770: R<2>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v776: R<1>;
	let mut v777: R<2>;
	let mut v778: R<1>;
	let mut v782: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v902: R<1>;
	let mut v903: R<2>;
	let mut v891: u32;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v959: R<1>;
	let mut v961: R<1>;
	let mut v963: R<1>;
	let mut v965: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v744: bool;
	let mut v795: R<2>;
	let mut v790: u32;
	let mut v791: u32;
	let mut v792: bool;
	let mut v911: R<1>;
	let mut v916: bool;
	let mut v747: R<1>;
	let mut v749: R<1>;
	let mut v750: R<2>;
	let mut v751: R<1>;
	let mut v752: R<2>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v760: R<1>;
	let mut v804: bool;
	let mut v876: i16;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: bool;
	let mut v807: R<2>;
	let mut v924: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v931: R<1>;
	let mut v819: R<2>;
	let mut v824: bool;
	let mut v832: R<1>;
	let mut v835: R<2>;
	let mut v836: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: u32;
	let mut v841: R<1>;
	let mut v844: R<1>;
	let mut v849: R<2>;
	let mut v850: R<1>;
	let mut v853: R<2>;
	let mut v858: R<2>;
	let mut v860: R<1>;
	let mut v863: R<2>;
	let mut v864: R<1>;
	let mut v868: R<1>;
	'b5: {
		v10 = k;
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
					v130 = and_r(v10, v129);
					v131 = any(&v130);
					if v131 {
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
			v134 = (v119 == 0u32);
			if v134 {
				v147 = 1u32;
				break 'b21;
			} else {
				v143 = (((v116.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v143 as u16)) as u32);
				v147 = v145;
				break 'b21;
			}
		}
		v148 = (v147 as u16);
		v149 = (v148 as u32);
		if ((v149 == 0u32)) {
			v154 = ceq_r(v109, splat(0u32 as u32));
			v155 = and_r(v10, v154);
			v156 = any(&v155);
			if v156 {
				(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v159 = (((v115.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v161 = (((v115.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v162 = v107.wrapping_mul(v72);
				v166 = v16.wrapping_add((((v162.wrapping_mul(v68) as u64)).wrapping_mul(32u64)));
				v167 = (v162 as u64);
				v169 = v18.wrapping_add(v167.wrapping_mul(4u64));
				v171 = v23.wrapping_add(v167.wrapping_mul(8u64));
				v172 = v24.wrapping_add(v167);
				v176 = v25.wrapping_add((((v107.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v177 = v167.wrapping_mul(2u64);
				v178 = v26.wrapping_add(v177);
				v179 = v27.wrapping_add(v177);
				v180 = v109;
				v182 = ceq_r(v180, splat(0u32 as u32));
				v183 = and_r(v10, v182);
				v184 = any(&v183);
				if v184 {
					'b31: {
						if v134 {
							(((v116.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v207 = { let b = bits(&v183); let x = (v149 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					(((v41.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words1(v207)[last(&v183)] as u32));
					v210 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v183, 8);
					{ let i = words1(iota(0)); stj_u32(v183, v207, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v213 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v183, splat(v149 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v220 = v22.wrapping_add((((v64.wrapping_add(v107).wrapping_mul(v66).wrapping_add(v119) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v183) & 7] as *const u8, (v220 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v195 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v198 = v19.wrapping_add((((v195 as u64)).wrapping_mul(40u64)));
				v199 = (v148 as i32);
				v200 = ((0i64 as i32) < v199);
				if v200 {
					(v223, v224, v225, v226, v227, v228) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v229 = (v223 as i32);
							v232 = and_r(add_r(splat(v229 as u32), v109), splat(0xffff));
							v233 = v232;
							v235 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v233.0[r]), vreinterpretq_s32_u32(splat(v199 as u32).0[r]))));
							v236 = and_r(v10, v235);
							v237 = any(&v236);
							if v237 {
								'b45: {
									if v134 {
										v263 = splat(1u32 as u32);
										break 'b45;
									} else {
										v261 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v169 as u64))) as *const u32, v232.0[r], v236.0[r])));
										v263 = v261;
										break 'b45;
									}
								}
								'b61: {
									v264 = f32::from_bits(2139095040u32 as u32);
									v265 = ((-1i64 as i32) as i16);
									v266 = fla((fp as u64).wrapping_add(31232), 12);
									zrob((fp as u64).wrapping_add(31232), &v236, 12);
									zro(at((fp as u64).wrapping_add(31232), iota(0), 12), &v236, 8);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v270 = fla((fp as u64).wrapping_add(31236), 12);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31236)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v272 = fla((fp as u64).wrapping_add(31240), 12);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31240)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v274 = fla((fp as u64).wrapping_add(31744), 12);
									zrob((fp as u64).wrapping_add(31744), &v236, 12);
									zro(at((fp as u64).wrapping_add(31744), iota(0), 12), &v236, 8);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31744)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v278 = fla((fp as u64).wrapping_add(31748), 12);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31748)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v280 = fla((fp as u64).wrapping_add(31752), 12);
									{ let i = words1(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31752)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v283 = cne_r(v263, splat(0u32 as u32));
									v284 = and_r(v236, v283);
									v285 = any(&v284);
									if v285 {
										'b69: {
											if v285 {
												v323 = (v159 as u32);
												if ((0u32 < v323)) {
													(v294, v295, v296) = (0u32, splat(v264.to_bits()), splat((-1i64 as i32) as u32));
													'l79: loop {
														v301 = add64(splat64(v166 as u64), mul64(sx64(mul_r(v233, splat(((v159 as i32)) as u32))), splat64(32u64 as u64)));
														v304 = add64(v301, splat64((((v294 as u64)).wrapping_mul(32u64)) as u64));
														v306 = lda_i16(add64(v304, splat64(6u64 as u64)), v284);
														v309 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v306.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v310 = and_r(v284, v309);
														v311 = bic_r(v284, v310);
														v312 = lda_u32(v304, v311);
														v314 = ({ let w0 = words1(v312); let w1 = words1(v295); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v315 = and_r(v311, v314);
														v316 = bsl_r(v315, v312, v295);
														v318 = bsl_r(v315, splat(((v294 as i32)) as u32), v296);
														if v285 {
															v329 = v294.wrapping_add(1u32);
															if v285 {
																if ((v329 < v323)) {
																	(v294, v295, v296) = (v329, v316, v318);
																	continue 'l79;
																} else {
																	(v320, v321) = (v318, v316);
																	break 'b69;
																}
															} else {
																(v320, v321) = (v318, v316);
																break 'b69;
															}
														} else {
															(v320, v321) = (v318, v316);
															break 'b69;
														}
													}
												} else {
													(v320, v321) = (splat((-1i64 as i32) as u32), splat(v264.to_bits()));
													break 'b69;
												}
											} else {
												(v320, v321) = (splat((-1i64 as i32) as u32), splat(v264.to_bits()));
												break 'b69;
											}
										}
										if v285 {
											v338 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v320.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v339 = and_r(v284, v338);
											v340 = any(&v339);
											if v340 {
												v347 = add64(splat64(v166 as u64), mul64(sx64(mul_r(v233, splat(((v159 as i32)) as u32))), splat64(32u64 as u64)));
												v351 = add64(v347, mul64(cat_w(v320, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
												v353 = lda_i16(add64(v351, splat64(4u64 as u64)), v339);
												v354 = bsl_r(v339, v353, splat(v265 as i32 as u32));
												v356 = lda_i16(add64(v351, splat64(6u64 as u64)), v339);
												v357 = bsl_r(v339, v356, splat(v265 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(31232), iota(0), 12), l64(add64(v351, splat64(8u64 as u64))), &v339, 12);
												cpy(at((fp as u64).wrapping_add(31744), iota(0), 12), l64(add64(v351, splat64(20u64 as u64))), &v339, 12);
												(v289, v290, v291, v292) = (v320, v354, v321, v357);
												break 'b61;
											} else {
												(v289, v290, v291, v292) = (v320, splat(v265 as i32 as u32), v321, splat(v265 as i32 as u32));
												break 'b61;
											}
										} else {
											(v289, v290, v291, v292) = (v320, splat(v265 as i32 as u32), v321, splat(v265 as i32 as u32));
											break 'b61;
										}
									} else {
										(v289, v290, v291, v292) = (splat((-1i64 as i32) as u32), splat(v265 as i32 as u32), splat(v264.to_bits()), splat(v265 as i32 as u32));
										break 'b61;
									}
								}
								if v237 {
									'b92: {
										v364 = (v76 != 0u32);
										if v364 {
											v368 = bsl_r(v236, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v289.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v364 { u32::MAX } else { 0 }));
											v371 = v368;
											break 'b92;
										} else {
											v371 = splat(if v364 { u32::MAX } else { 0 });
											break 'b92;
										}
									}
									'b109: {
										v372 = v371;
										v373 = and_r(v236, v372);
										v377 = lda_u32(add64(splat64(v14 as u64), mul64(sx64(v290), splat64(4u64 as u64))), v373);
										v380 = and_r(v371, ceq_r(v377, splat(2u32 as u32)));
										v381 = and_r(v236, v380);
										v382 = any(&v381);
										if v382 {
											'b113: {
												if v382 {
													if ((0u32 < v70)) {
														(v388, v389, v390, v391) = (v381, 0u32, splat(0u32 as u32), v40);
														'l118: loop {
															v397 = (((base_on(&v388, (v13.wrapping_add((((v107.wrapping_mul(v70).wrapping_add(v389) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v400 = ceq_r(splat(v397 as u32), v289);
															v401 = and_r(v388, v400);
															v402 = bsl_r(v401, splat(v389 as u32), v390);
															v403 = orr_r(v391, v401);
															v404 = bic_r(v388, v403);
															v405 = any(&v404);
															if v405 {
																v414 = v389.wrapping_add(1u32);
																if v405 {
																	if ((v414 < v70)) {
																		(v388, v389, v390, v391) = (v404, v414, v402, v403);
																		continue 'l118;
																	} else {
																		v407 = v402;
																		break 'b113;
																	}
																} else {
																	v407 = v402;
																	break 'b113;
																}
															} else {
																v407 = v402;
																break 'b113;
															}
														}
													} else {
														v407 = splat(0u32 as u32);
														break 'b113;
													}
												} else {
													v407 = splat(0u32 as u32);
													break 'b113;
												}
											}
											if v382 {
												v423 = { let b = bits(&v381); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v424 = bsl_r(v381, v423, splat(4294967295u32 as u32));
												v429 = mul_r(add_r(mul_r(add_r(splat(v162 as u32), v232), splat(v70 as u32)), v407), splat(16u32 as u32));
												v432 = add64(splat64(v17 as u64), mul64(cat_w(v429, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v433 = mul_r(v424, splat(16u32 as u32));
												v436 = add64(splat64(v20 as u64), mul64(cat_w(v433, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												if v382 {
													v439 = 0u32;
													'l138: loop {
														v441 = ((v439 as u64)).wrapping_mul(4u64);
														v442 = add64(v436, splat64(v441 as u64));
														v444 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64)).wrapping_add((v441 as u64))) as *const u32, v429.0[r], v381.0[r])));
														{ let i = words1(v433); stj_u32(v381, v444, |j| ((0u64.wrapping_add((v20 as u64)).wrapping_add((v441 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v382 {
															v449 = v439.wrapping_add(1u32);
															if v382 {
																if ((v449 < 16u32)) {
																	v439 = v449;
																	continue 'l138;
																} else {
																	v386 = v424;
																	break 'b109;
																}
															} else {
																v386 = v424;
																break 'b109;
															}
														} else {
															v386 = v424;
															break 'b109;
														}
													}
												} else {
													v386 = v424;
													break 'b109;
												}
											} else {
												v386 = splat(4294967295u32 as u32);
												break 'b109;
											}
										} else {
											v386 = splat(4294967295u32 as u32);
											break 'b109;
										}
									}
									if v237 {
										v459 = add64(splat64(v198 as u64), mul64(cat_w(v232, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										{ let i = words1(v232); stj_u32(v236, v291, |j| ((0u64.wrapping_add((v198 as u64))).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v232); stj_u16(v236, v290, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v232); stj_u16(v236, v292, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										cpy(at(0u64.wrapping_add((v198 as u64)).wrapping_add(8u64), v232, 40), at((fp as u64).wrapping_add(31232), iota(0), 12), &v236, 12);
										cpy(at(0u64.wrapping_add((v198 as u64)).wrapping_add(20u64), v232, 40), at((fp as u64).wrapping_add(31744), iota(0), 12), &v236, 12);
										{ let i = words1(v232); stj_u32(v236, v263, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v232); stj_u32(v236, v386, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										v473 = fla((fp as u64).wrapping_add(34048), 4);
										zrob((fp as u64).wrapping_add(34048), &v236, 4);
										{ let i = words1(iota(0)); stj_u16(v236, splat(v265 as i32 as u32), |j| (((fp as u64).wrapping_add(34048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v476 = fla((fp as u64).wrapping_add(34050), 4);
										{ let i = words1(iota(0)); stj_u16(v236, splat(v265 as i32 as u32), |j| (((fp as u64).wrapping_add(34050)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v479 = add_r(splat(v195 as u32), v232);
										cpy(at(0u64.wrapping_add((v21 as u64)), v479, 4), at((fp as u64).wrapping_add(34048), iota(0), 4), &v236, 4);
										v485 = ceq_r(v290, splat((-1i64 as i32) as u32));
										v486 = v485;
										v487 = bic_r(v236, v486);
										v488 = ld_u32(((fp as u64).wrapping_add(31232)) as *const u8, iota(0), 12);
										v489 = ceq_r(v488, splat((0i64 as i32) as u32));
										v490 = v489;
										v491 = bic_r(v487, v490);
										v492 = ld_u32(((fp as u64).wrapping_add(31236)) as *const u8, iota(0), 12);
										v494 = orr_r(v489, ceq_r(v492, splat((0i64 as i32) as u32)));
										v495 = v494;
										v496 = and_r(v487, v495);
										v497 = ld_u32(((fp as u64).wrapping_add(31744)) as *const u8, iota(0), 12);
										v498 = ceq_r(v497, splat((0i64 as i32) as u32));
										v499 = v498;
										v500 = bic_r(v496, v499);
										v501 = ld_u32(((fp as u64).wrapping_add(31748)) as *const u8, iota(0), 12);
										v505 = orr_r(v485, and_r(v494, orr_r(v498, ceq_r(v501, splat((0i64 as i32) as u32)))));
										v506 = bsl_r(v236, v505, splat(if false { u32::MAX } else { 0 }));
										if ((v229 == (0i64 as i32))) {
											v510 = bsl_r(v236, v263, v224);
											v511 = bsl_r(v236, v505, v225);
											v513 = ceq_r(v506, R([vdupq_n_u32(0); 1]));
											v514 = and_r(v236, v513);
											v515 = any(&v514);
											if v515 {
												v518 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v519 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v520 = { let w0 = words1(v518); let w1 = words1(v519); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v522 = bsl_r(v514, v520, v226);
												v523 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v524 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v526 = bsl_r(v514, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v523.0[r]), vreinterpretq_s32_u32(v524.0[r])))), v227);
												(v250, v251, v252, v253, v254) = (v506, v510, v511, v522, v526);
												break 'b42;
											} else {
												(v250, v251, v252, v253, v254) = (v506, v510, v511, v226, v227);
												break 'b42;
											}
										} else {
											(v250, v251, v252, v253, v254) = (v506, v224, v225, v226, v227);
											break 'b42;
										}
									} else {
										(v250, v251, v252, v253, v254) = (splat(if false { u32::MAX } else { 0 }), v224, v225, v226, v227);
										break 'b42;
									}
								} else {
									(v250, v251, v252, v253, v254) = (splat(if false { u32::MAX } else { 0 }), v224, v225, v226, v227);
									break 'b42;
								}
							} else {
								(v250, v251, v252, v253, v254) = (splat(if false { u32::MAX } else { 0 }), v224, v225, v226, v227);
								break 'b42;
							}
						}
						'b55: {
							v255 = any(&v10);
							if v255 {
								if ((v74 != 0u32)) {
									'b74: {
										v534 = v250;
										v535 = and_r(v10, v534);
										v536 = bits(&v535) as u32;
										v537 = (v536.count_ones() as u32);
										v538 = bits(&v535) as u32;
										v542 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v538 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v180.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										if v237 {
											'b84: {
												v545 = and_r(v236, v534);
												v546 = bic_r(v236, v534);
												v547 = any(&v545);
												if v547 {
													v553 = add64(splat64(v172 as u64), cat_w(v232, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v232); stj_u8(v545, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v556 = v228.wrapping_add(0u32);
													v557 = add_r(splat(v556 as u32), v542);
													{ let i = words1(v557); stj_u16(v545, v232, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													break 'b84;
												} else {
													break 'b84;
												}
											}
											v564 = any(&v546);
											if v564 {
												{ let i = words1(v232); stj_u8(v546, splat(0u8 as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b74;
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									}
									v550 = v228.wrapping_add(v537);
									v532 = v550;
									break 'b55;
								} else {
									v532 = v228;
									break 'b55;
								}
							} else {
								v532 = v228;
								break 'b55;
							}
						}
						if v255 {
							v572 = (v229.wrapping_add((8i64 as i32)) as u16);
							if v255 {
								if ((((v572 as i32)) < v199)) {
									(v223, v224, v225, v226, v227, v228) = (v572, v251, v252, v253, v254, v532);
									continue 'l34;
								} else {
									(v239, v240, v241, v242, v243) = (v532, v252, v251, v253, v254);
									break 'b35;
								}
							} else {
								(v239, v240, v241, v242, v243) = (v532, v252, v251, v253, v254);
								break 'b35;
							}
						} else {
							(v239, v240, v241, v242, v243) = (v532, v252, v251, v253, v254);
							break 'b35;
						}
					}
				} else {
					(v239, v240, v241, v242, v243) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v74 == 0u32)) {
				return;
			} else {
				'b48: {
					v582 = v149.wrapping_sub(v239);
					if ((v582 == 0u32)) {
						v588 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v582 > v239)) {
								v590 = v582.wrapping_sub(v239);
								v593 = v590;
								break 'b58;
							} else {
								v593 = 0u32;
								break 'b58;
							}
						}
						v594 = v149.wrapping_add(v593);
						v588 = v594;
						break 'b48;
					}
				}
				'b66: {
					if v134 {
						v600 = 0u32;
						break 'b66;
					} else {
						v598 = (((v116.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v600 = v598;
						break 'b66;
					}
				}
				'b87: {
					v601 = v600.wrapping_add(v149);
					v603 = (v588 > ((v161 as u32)));
					if v603 {
						v611 = v603;
						break 'b87;
					} else {
						v606 = v601.wrapping_add(v588);
						v608 = (((v115.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v609 = (v606 > v608);
						v611 = v609;
						break 'b87;
					}
				}
				v612 = v611;
				if v612 {
					if v184 {
						(((v116.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b110: {
						if v184 {
							v624 = v176.wrapping_add(0u64);
							(((v176.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v624 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b110;
						} else {
							break 'b110;
						}
					}
					'b125: {
						if ((v582 > 0u32)) {
							'b133: {
								if v200 {
									(v638, v639, v640) = ((0i64 as i16), 0u32, 0u32);
									'l132: loop {
										'b150: {
											v642 = (((v638 as u16)) as i32);
											v647 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v642 as u32), v109), splat(0xffff)).0[r])))))), splat(0xffff));
											v648 = cat_w(v647, R([vdupq_n_u32(0); 1]));
											v650 = add64(splat64(v171 as u64), mul64(v648, splat64(8u64 as u64)));
											v651 = v647;
											v653 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v651.0[r]), vreinterpretq_s32_u32(splat(v199 as u32).0[r]))));
											v654 = and_r(v10, v653);
											v655 = any(&v654);
											if v655 {
												if ((v642 == (0i64 as i32))) {
													'b169: {
														v683 = bsl_r(v654, v240, splat(if true { u32::MAX } else { 0 }));
														v684 = v683;
														v685 = and_r(v654, v684);
														v686 = bic_r(v654, v684);
														v687 = any(&v685);
														if v687 {
															{ let i = words1(v647); stj_u32(v685, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v647); stj_u32(v685, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b169;
														} else {
															break 'b169;
														}
													}
													v735 = bsl_r(v686, v241, splat((0i64 as i32) as u32));
													v736 = bsl_r(v686, v242, splat(0u32 as u32));
													v737 = bsl_r(v686, v243, splat(if false { u32::MAX } else { 0 }));
													(v666, v667, v668, v669) = (v736, v683, v737, v735);
													break 'b150;
												} else {
													'b170: {
														v690 = add64(splat64(v198 as u64), mul64(v648, splat64(40u64 as u64)));
														v692 = ld_i16((0u64.wrapping_add((v198 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v654, v647), 40);
														v693 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), at(0u64.wrapping_add((v198 as u64)).wrapping_add(8u64), v647, 40), &v654, 12);
														v696 = fla((fp as u64).wrapping_add(33536), 12);
														cpy(at((fp as u64).wrapping_add(33536), iota(0), 12), at(0u64.wrapping_add((v198 as u64)).wrapping_add(20u64), v647, 40), &v654, 12);
														v700 = ceq_r(v692, splat((-1i64 as i32) as u32));
														v701 = v700;
														v702 = bic_r(v654, v701);
														v703 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v704 = ceq_r(v703, splat((0i64 as i32) as u32));
														v705 = v704;
														v706 = bic_r(v702, v705);
														v707 = fla((fp as u64).wrapping_add(33028), 12);
														v708 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v710 = orr_r(v704, ceq_r(v708, splat((0i64 as i32) as u32)));
														v711 = v710;
														v712 = and_r(v702, v711);
														v713 = ld_u32(((fp as u64).wrapping_add(33536)) as *const u8, iota(0), 12);
														v714 = ceq_r(v713, splat((0i64 as i32) as u32));
														v715 = v714;
														v716 = bic_r(v712, v715);
														v717 = fla((fp as u64).wrapping_add(33540), 12);
														v718 = ld_u32(((fp as u64).wrapping_add(33540)) as *const u8, iota(0), 12);
														v723 = bsl_r(v654, orr_r(v700, and_r(v710, orr_r(v714, ceq_r(v718, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v724 = v723;
														v725 = and_r(v654, v724);
														v726 = bic_r(v654, v724);
														v727 = any(&v725);
														if v727 {
															{ let i = words1(v647); stj_u32(v725, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v647); stj_u32(v725, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b170;
														} else {
															break 'b170;
														}
													}
													v744 = any(&v726);
													if v744 {
														v747 = ld_u32((0u64.wrapping_add((v198 as u64)).wrapping_add(32u64)) as *const u8, ix_on(v726, v647), 40);
														v749 = bsl_r(v726, v747, splat((0i64 as i32) as u32));
														v750 = fla((fp as u64).wrapping_add(33032), 12);
														v751 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v752 = fla((fp as u64).wrapping_add(33544), 12);
														v753 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v754 = { let w0 = words1(v751); let w1 = words1(v753); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v756 = bsl_r(v726, v754, splat(0u32 as u32));
														v757 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v758 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v760 = bsl_r(v726, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v757.0[r]), vreinterpretq_s32_u32(v758.0[r])))), splat(if false { u32::MAX } else { 0 }));
														(v666, v667, v668, v669) = (v756, v723, v760, v749);
														break 'b150;
													} else {
														(v666, v667, v668, v669) = (splat(0u32 as u32), v723, splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
														break 'b150;
													}
												}
											} else {
												(v666, v667, v668, v669) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
												break 'b150;
											}
										}
										'b173: {
											v670 = { let v = words1(v666); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v672 = ceq_r(v667, R([vdupq_n_u32(0); 1]));
											v673 = and_r(v10, v672);
											v674 = bits(&v673) as u32;
											v675 = (v674.count_ones() as u32);
											v676 = bits(&v673) as u32;
											v680 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v676 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v180.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v681 = any(&v673);
											if v681 {
												'b179: {
													v763 = v639.wrapping_add(0u32);
													v764 = add_r(splat(v763 as u32), v680);
													v766 = clt_r(v764, splat(v239 as u32));
													v767 = and_r(v673, v766);
													v768 = bic_r(v673, v766);
													v770 = mul64(cat_w(v764, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
													v772 = ld_u16(base_on(&v767, 0u64.wrapping_add((v31 as u64))), ix_on(v767, v764), 2);
													v773 = v772;
													v776 = bsl_r(v768, add_r(splat(v149 as u32), sub_r(v764, splat(v239 as u32))), v773);
													v777 = add64(splat64(v178 as u64), v770);
													v778 = and_r(v776, splat(0xffff));
													{ let i = words1(v764); stj_u16(v673, v778, |j| ((0u64.wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words1(v764); stj_u16(v673, v647, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v782 = add_r(splat(1u32 as u32), v764);
													v784 = clt_r(v782, splat(255u32 as u32));
													v785 = and_r(v673, v784);
													v786 = bic_r(v673, v784);
													v787 = any(&v785);
													if v787 {
														v795 = add64(splat64(v172 as u64), cat_w(v776, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v776); stj_u8(v785, and_r(v782, splat(0xff)), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words1(v782); stj_u16(v785, v778, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b179;
													} else {
														break 'b179;
													}
												}
												'b190: {
													v804 = any(&v786);
													if v804 {
														v807 = add64(splat64(v172 as u64), cat_w(v776, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v776); stj_u8(v786, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												'b197: {
													v813 = ceq_r(v668, R([vdupq_n_u32(0); 1]));
													v814 = and_r(v673, v813);
													v815 = bic_r(v673, v813);
													v816 = any(&v814);
													if v816 {
														{ let i = words1(v647); stj_u32(v814, v651, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v819 = add64(v650, splat64(4u64 as u64));
														{ let i = words1(v647); stj_u32(v814, v776, |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b197;
													} else {
														break 'b197;
													}
												}
												'b200: {
													v824 = any(&v815);
													if v824 {
														{ let i = words1(v647); stj_u32(v815, v776, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words1(v647); stj_u32(v815, v651, |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b200;
													} else {
														break 'b200;
													}
												}
												v832 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v673, v647), 8);
												v835 = add64(splat64(v169 as u64), mul64(sx64(v832), splat64(4u64 as u64)));
												v836 = v669;
												v838 = ceq_r(v836, splat(0u32 as u32));
												v839 = bic_r(v673, v838);
												v840 = ((-1i64 as i32) as u32);
												v841 = R(core::array::from_fn::<_, 1, _>(|r| vclzq_u32(v836.0[r])));
												v844 = bsl_r(v839, sub_r(splat(31u32 as u32), v841), splat(v840 as u32));
												sta_u32(v835, v673, add_r(v836, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v844.0[r], vdupq_n_u32(31))))))));
												v849 = add64(v650, splat64(4u64 as u64));
												v850 = ld_u32((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v673, v647), 8);
												v853 = add64(splat64(v169 as u64), mul64(sx64(v850), splat64(4u64 as u64)));
												sta_u32(v853, v673, add_r(v836, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v844.0[r], vdupq_n_u32(31))))))));
												v858 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v673, 4);
												v860 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v673, v647), 8);
												{ let i = words1(iota(0)); stj_u16(v673, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v860.0[r])))))), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v863 = fla((fp as u64).wrapping_add(35586), 4);
												v864 = ld_u32((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v673, v647), 8);
												{ let i = words1(iota(0)); stj_u16(v673, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v864.0[r])))))), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v868 = add_r(splat(v195 as u32), v647);
												cpy(at(0u64.wrapping_add((v21 as u64)), v868, 4), at((fp as u64).wrapping_add(35584), iota(0), 4), &v673, 4);
												break 'b173;
											} else {
												break 'b173;
											}
										}
										v790 = v640.wrapping_add(v670);
										v791 = v639.wrapping_add(v675);
										v792 = any(&v10);
										if v792 {
											v876 = (((v642.wrapping_add((8i64 as i32)) as u16)) as i16);
											if v792 {
												if ((((((v876 as u16)) as i32)) < v199)) {
													(v638, v639, v640) = (v876, v791, v790);
													continue 'l132;
												} else {
													(v657, v658) = (v791, v790);
													break 'b133;
												}
											} else {
												(v657, v658) = (v791, v790);
												break 'b133;
											}
										} else {
											(v657, v658) = (v791, v790);
											break 'b133;
										}
									}
								} else {
									(v657, v658) = (0u32, 0u32);
									break 'b133;
								}
							}
							v659 = add_r(splat(v657 as u32), v180);
							(v886, v887) = (v10, v659);
							'l141: loop {
								'b164: {
									v888 = any(&v886);
									if v888 {
										v894 = clt_r(v887, splat(v239 as u32));
										v895 = and_r(v886, v894);
										v896 = any(&v895);
										if v896 {
											v902 = ld_u16((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v895, v887), 2);
											v903 = cat_w(v902, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v902); stj_u8(v895, splat(0u8 as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words1(v902); stj_u32(v895, splat(0u32 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v896 {
												v911 = add_r(v887, splat(8u32 as u32));
												(v886, v887) = (v895, v911);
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
								v891 = 255u32.min(v588.checked_div(2u32).unwrap_or(0));
								(v914, v915) = (v10, v659);
								'l176: loop {
									v916 = any(&v914);
									if v916 {
										v919 = clt_r(v915, splat(v891 as u32));
										v920 = and_r(v914, v919);
										v921 = any(&v920);
										if v921 {
											v924 = add_r(v915, splat(1u32 as u32));
											{ let i = words1(v924); stj_u16(v920, splat(0u16 as u32), |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v921 {
												v931 = add_r(v915, splat(8u32 as u32));
												(v914, v915) = (v920, v931);
												continue 'l176;
											} else {
												v635 = v658;
												break 'b125;
											}
										} else {
											v635 = v658;
											break 'b125;
										}
									} else {
										v635 = v658;
										break 'b125;
									}
								}
							}
						} else {
							v635 = 0u32;
							break 'b125;
						}
					}
					if v184 {
						'b153: {
							(((v116.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v149);
							(((v116.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v588);
							(((v116.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v635);
							(((v116.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v195);
							v942 = v116.wrapping_add(12u64);
							if v134 {
								v948 = 0u32;
								break 'b153;
							} else {
								v946 = (((v942 as u64)) as *const u32).read_unaligned();
								v948 = v946;
								break 'b153;
							}
						}
						(((v942 as u64)) as *mut u32).write_unaligned(v948.wrapping_add(v149));
						(((v116 as u64)) as *mut u32).write_unaligned(v119.wrapping_add(1u32));
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v582);
						if ((v588 > 0u32)) {
							{ let b = bits(&v183); let xs = words1(splat(1u32 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r | x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v183); let xs = words1(splat(v588 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v183); let xs = words1(splat(v149 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v183); let xs = words1(splat(v582 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `countFlatTreesBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76db17447ca8360f(cx: Cx, k: R<1>) {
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
	let mut v129: u32;
	let mut v130: bool;
	let mut v133: bool;
	let mut v125: bool;
	let mut v458: u64;
	let mut v136: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: bool;
	let mut v151: u64;
	let mut v152: i16;
	let mut v157: u64;
	let mut v158: i16;
	let mut v191: u64;
	let mut v193: u32;
	let mut v200: u32;
	let mut v201: u32;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v163: u64;
	let mut v164: i32;
	let mut v165: u64;
	let mut v166: i32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v211: u8;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u8;
	let mut v215: u32;
	let mut v171: u64;
	let mut v172: i32;
	let mut v173: u64;
	let mut v174: i32;
	let mut v225: u64;
	let mut v229: i16;
	let mut v233: u32;
	let mut v179: u64;
	let mut v180: i32;
	let mut v181: u64;
	let mut v182: i32;
	let mut v218: bool;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v247: u32;
	let mut v351: u64;
	let mut v352: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v223: bool;
	let mut v252: u32;
	let mut v255: u32;
	let mut v356: u64;
	let mut v357: i16;
	let mut v372: bool;
	let mut v373: u32;
	let mut v244: bool;
	let mut v258: u64;
	let mut v259: u32;
	let mut v364: u64;
	let mut v365: i16;
	let mut v366: u32;
	let mut v368: u32;
	let mut v262: i16;
	let mut v277: bool;
	let mut v278: u32;
	let mut v375: u32;
	let mut v376: i16;
	let mut v378: u32;
	let mut v381: u64;
	let mut v382: u64;
	let mut v384: u64;
	let mut v385: u32;
	let mut v427: u64;
	let mut v431: u64;
	let mut v436: u32;
	let mut v438: u32;
	let mut v269: u64;
	let mut v270: i16;
	let mut v271: u32;
	let mut v273: u32;
	let mut v390: u64;
	let mut v391: i16;
	let mut v280: u32;
	let mut v281: i16;
	let mut v283: u32;
	let mut v286: u64;
	let mut v287: u64;
	let mut v289: u64;
	let mut v290: u32;
	let mut v332: u64;
	let mut v336: u64;
	let mut v341: u32;
	let mut v343: u32;
	let mut v396: u64;
	let mut v397: i16;
	let mut v295: u64;
	let mut v296: i16;
	let mut v402: u64;
	let mut v403: i32;
	let mut v404: u64;
	let mut v405: i32;
	let mut v301: u64;
	let mut v302: i16;
	let mut v410: u64;
	let mut v411: i32;
	let mut v412: u64;
	let mut v413: i32;
	let mut v307: u64;
	let mut v308: i32;
	let mut v309: u64;
	let mut v310: i32;
	let mut v418: u64;
	let mut v419: i32;
	let mut v420: u64;
	let mut v421: i32;
	let mut v315: u64;
	let mut v316: i32;
	let mut v317: u64;
	let mut v318: i32;
	let mut v323: u64;
	let mut v324: i32;
	let mut v325: u64;
	let mut v326: i32;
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
						v129 = (((v120.wrapping_add(0u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v130 = (v129 > 0u32);
						v133 = v130;
						break 'b25;
					} else {
						v133 = v122;
						break 'b25;
					}
				}
				'b32: {
					if v133 {
						v136 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v139 = v11.wrapping_add((((v136 as u64)).wrapping_mul(40u64)));
						v140 = (fp as u64).wrapping_add(18432);
						core::ptr::copy((v139 as u64) as *const u8, (v140 as u64) as *mut u8, 40);
						v142 = (fp as u64).wrapping_add(18464);
						v143 = (((v142 as u64)) as *const u32).read_unaligned();
						if ((v143 == 0u32)) {
							v147 = false;
							break 'b32;
						} else {
							v151 = (fp as u64).wrapping_add(18436);
							v152 = (((v151 as u64)) as *const i16).read_unaligned();
							if ((((v152 as i32)) < (0i64 as i32))) {
								v147 = false;
								break 'b32;
							} else {
								v157 = (fp as u64).wrapping_add(18438);
								v158 = (((v157 as u64)) as *const i16).read_unaligned();
								if ((((v158 as i32)) < (0i64 as i32))) {
									v147 = false;
									break 'b32;
								} else {
									v163 = (fp as u64).wrapping_add(18448);
									v164 = (((v163 as u64)) as *const i32).read_unaligned();
									v165 = (fp as u64).wrapping_add(18460);
									v166 = (((v165 as u64)) as *const i32).read_unaligned();
									if ((v164.wrapping_add(v166) == (0i64 as i32))) {
										v147 = false;
										break 'b32;
									} else {
										v171 = (fp as u64).wrapping_add(18440);
										v172 = (((v171 as u64)) as *const i32).read_unaligned();
										v173 = (fp as u64).wrapping_add(18452);
										v174 = (((v173 as u64)) as *const i32).read_unaligned();
										if ((v172.wrapping_add(v174) == (0i64 as i32))) {
											v147 = false;
											break 'b32;
										} else {
											v179 = (fp as u64).wrapping_add(18444);
											v180 = (((v179 as u64)) as *const i32).read_unaligned();
											v181 = (fp as u64).wrapping_add(18456);
											v182 = (((v181 as u64)) as *const i32).read_unaligned();
											if ((v180.wrapping_add(v182) == (0i64 as i32))) {
												v147 = false;
												break 'b32;
											} else {
												v147 = true;
												break 'b32;
											}
										}
									}
								}
							}
						}
					} else {
						v147 = v133;
						break 'b32;
					}
				}
				if ((!v147)) {
					(((v85 as u64)) as *mut u32).write_unaligned(1u32);
					(((v93 as u64)) as *mut u32).write_unaligned(2147483648u32);
					break 'b24;
				} else {
					v191 = v20.wrapping_add(0u64);
					v193 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					(((v191 as u64)) as *mut u32).write_unaligned(v193);
					(((v21.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(((v22.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(v200, v201, v202, v203, v204) = (1u32, 0u32, 0u32, 0u32, 0u32);
					'l39: loop {
						'b52: {
							'b57: {
								v205 = v200.wrapping_sub(1u32);
								v206 = (v205 as u64);
								v209 = (((v20.wrapping_add(v206.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
								v211 = (((v21.wrapping_add(v206) as u64)) as *const u8).read_unaligned();
								v212 = (v211 as u32);
								v213 = v22.wrapping_add(v206);
								v214 = (((v213 as u64)) as *const u8).read_unaligned();
								v215 = (v214 as u32);
								if ((v215 == 0u32)) {
									v225 = (v209 as u64);
									v229 = (((v11.wrapping_add(v225.wrapping_mul(40u64)).wrapping_add(4u64) as u64)) as *const i16).read_unaligned();
									v233 = (((v8.wrapping_add((((v229 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v233 & 65535u32)) == 65535u32)) {
										(v218, v219, v220, v221, v222) = (false, v201, v203, v202, v204);
										break 'b52;
									} else {
										'b60: {
											v247 = v201.wrapping_add(1u32);
											if ((((v233.wrapping_shr(24u32 as u32) & 255u32)) == 2u32)) {
												v252 = v202.wrapping_add(1u32);
												v255 = v252;
												break 'b60;
											} else {
												v255 = v202;
												break 'b60;
											}
										}
										'b78: {
											(((v213 as u64)) as *mut u8).write_unaligned(1u8);
											v258 = v12.wrapping_add(v225.wrapping_mul(4u64));
											v259 = v212.wrapping_add(1u32);
											if ((v259 < v121)) {
												v262 = (((v258 as u64)) as *const i16).read_unaligned();
												if ((((v262 as i32)) >= (0i64 as i32))) {
													v269 = v120.wrapping_add((((v259 as u64)).wrapping_mul(8u64)));
													v270 = (((v258 as u64)) as *const i16).read_unaligned();
													v271 = (v270 as u32);
													v273 = (((v269.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v271 < v273)) {
														v280 = (((v269 as u64)) as *const u32).read_unaligned();
														v281 = (((v258 as u64)) as *const i16).read_unaligned();
														v283 = v280.wrapping_add(((v281 as u32)));
														v286 = v11.wrapping_add((((v283 as u64)).wrapping_mul(40u64)));
														v287 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v286 as u64) as *const u8, (v287 as u64) as *mut u8, 40);
														v289 = (fp as u64).wrapping_add(18464);
														v290 = (((v289 as u64)) as *const u32).read_unaligned();
														if ((v290 == 0u32)) {
															(v277, v278) = (false, v283);
															break 'b78;
														} else {
															v295 = (fp as u64).wrapping_add(18436);
															v296 = (((v295 as u64)) as *const i16).read_unaligned();
															if ((((v296 as i32)) < (0i64 as i32))) {
																(v277, v278) = (false, v283);
																break 'b78;
															} else {
																v301 = (fp as u64).wrapping_add(18438);
																v302 = (((v301 as u64)) as *const i16).read_unaligned();
																if ((((v302 as i32)) < (0i64 as i32))) {
																	(v277, v278) = (false, v283);
																	break 'b78;
																} else {
																	v307 = (fp as u64).wrapping_add(18448);
																	v308 = (((v307 as u64)) as *const i32).read_unaligned();
																	v309 = (fp as u64).wrapping_add(18460);
																	v310 = (((v309 as u64)) as *const i32).read_unaligned();
																	if ((v308.wrapping_add(v310) == (0i64 as i32))) {
																		(v277, v278) = (false, v283);
																		break 'b78;
																	} else {
																		v315 = (fp as u64).wrapping_add(18440);
																		v316 = (((v315 as u64)) as *const i32).read_unaligned();
																		v317 = (fp as u64).wrapping_add(18452);
																		v318 = (((v317 as u64)) as *const i32).read_unaligned();
																		if ((v316.wrapping_add(v318) == (0i64 as i32))) {
																			(v277, v278) = (false, v283);
																			break 'b78;
																		} else {
																			v323 = (fp as u64).wrapping_add(18444);
																			v324 = (((v323 as u64)) as *const i32).read_unaligned();
																			v325 = (fp as u64).wrapping_add(18456);
																			v326 = (((v325 as u64)) as *const i32).read_unaligned();
																			if ((v324.wrapping_add(v326) == (0i64 as i32))) {
																				(v277, v278) = (false, v283);
																				break 'b78;
																			} else {
																				(v277, v278) = (true, v283);
																				break 'b78;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v277, v278) = (false, 0u32);
														break 'b78;
													}
												} else {
													(v277, v278) = (false, 0u32);
													break 'b78;
												}
											} else {
												(v277, v278) = (false, 0u32);
												break 'b78;
											}
										}
										if v277 {
											v332 = (v200 as u64);
											(((v20.wrapping_add(v332.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v278);
											v336 = v21.wrapping_add(v332);
											(((v336 as u64)) as *mut u8).write_unaligned(((v259 as u8)));
											(((v22.wrapping_add(v332) as u64)) as *mut u8).write_unaligned(0u8);
											v341 = v200.wrapping_add(1u32);
											(v239, v240, v241, v242, v243) = (v341, v247, v255, v203, v204);
											break 'b57;
										} else {
											v343 = v203.wrapping_add(1u32);
											if ((v259 > v204)) {
												(v239, v240, v241, v242, v243) = (v200, v247, v255, v343, v259);
												break 'b57;
											} else {
												(v239, v240, v241, v242, v243) = (v200, v247, v255, v343, v204);
												break 'b57;
											}
										}
									}
								} else {
									if ((v215 == 1u32)) {
										'b63: {
											(((v213 as u64)) as *mut u8).write_unaligned(2u8);
											v351 = v12.wrapping_add((((v209 as u64)).wrapping_mul(4u64)));
											v352 = v212.wrapping_add(1u32);
											if ((v352 < v121)) {
												v356 = v351.wrapping_add(2u64);
												v357 = (((v356 as u64)) as *const i16).read_unaligned();
												if ((((v357 as i32)) >= (0i64 as i32))) {
													v364 = v120.wrapping_add((((v352 as u64)).wrapping_mul(8u64)));
													v365 = (((v356 as u64)) as *const i16).read_unaligned();
													v366 = (v365 as u32);
													v368 = (((v364.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v366 < v368)) {
														v375 = (((v364 as u64)) as *const u32).read_unaligned();
														v376 = (((v356 as u64)) as *const i16).read_unaligned();
														v378 = v375.wrapping_add(((v376 as u32)));
														v381 = v11.wrapping_add((((v378 as u64)).wrapping_mul(40u64)));
														v382 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v381 as u64) as *const u8, (v382 as u64) as *mut u8, 40);
														v384 = (fp as u64).wrapping_add(18464);
														v385 = (((v384 as u64)) as *const u32).read_unaligned();
														if ((v385 == 0u32)) {
															(v372, v373) = (false, v378);
															break 'b63;
														} else {
															v390 = (fp as u64).wrapping_add(18436);
															v391 = (((v390 as u64)) as *const i16).read_unaligned();
															if ((((v391 as i32)) < (0i64 as i32))) {
																(v372, v373) = (false, v378);
																break 'b63;
															} else {
																v396 = (fp as u64).wrapping_add(18438);
																v397 = (((v396 as u64)) as *const i16).read_unaligned();
																if ((((v397 as i32)) < (0i64 as i32))) {
																	(v372, v373) = (false, v378);
																	break 'b63;
																} else {
																	v402 = (fp as u64).wrapping_add(18448);
																	v403 = (((v402 as u64)) as *const i32).read_unaligned();
																	v404 = (fp as u64).wrapping_add(18460);
																	v405 = (((v404 as u64)) as *const i32).read_unaligned();
																	if ((v403.wrapping_add(v405) == (0i64 as i32))) {
																		(v372, v373) = (false, v378);
																		break 'b63;
																	} else {
																		v410 = (fp as u64).wrapping_add(18440);
																		v411 = (((v410 as u64)) as *const i32).read_unaligned();
																		v412 = (fp as u64).wrapping_add(18452);
																		v413 = (((v412 as u64)) as *const i32).read_unaligned();
																		if ((v411.wrapping_add(v413) == (0i64 as i32))) {
																			(v372, v373) = (false, v378);
																			break 'b63;
																		} else {
																			v418 = (fp as u64).wrapping_add(18444);
																			v419 = (((v418 as u64)) as *const i32).read_unaligned();
																			v420 = (fp as u64).wrapping_add(18456);
																			v421 = (((v420 as u64)) as *const i32).read_unaligned();
																			if ((v419.wrapping_add(v421) == (0i64 as i32))) {
																				(v372, v373) = (false, v378);
																				break 'b63;
																			} else {
																				(v372, v373) = (true, v378);
																				break 'b63;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v372, v373) = (false, 0u32);
														break 'b63;
													}
												} else {
													(v372, v373) = (false, 0u32);
													break 'b63;
												}
											} else {
												(v372, v373) = (false, 0u32);
												break 'b63;
											}
										}
										if v372 {
											v427 = (v200 as u64);
											(((v20.wrapping_add(v427.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v373);
											v431 = v21.wrapping_add(v427);
											(((v431 as u64)) as *mut u8).write_unaligned(((v352 as u8)));
											(((v22.wrapping_add(v427) as u64)) as *mut u8).write_unaligned(0u8);
											v436 = v200.wrapping_add(1u32);
											(v239, v240, v241, v242, v243) = (v436, v201, v202, v203, v204);
											break 'b57;
										} else {
											v438 = v203.wrapping_add(1u32);
											if ((v352 > v204)) {
												(v239, v240, v241, v242, v243) = (v200, v201, v202, v438, v352);
												break 'b57;
											} else {
												(v239, v240, v241, v242, v243) = (v200, v201, v202, v438, v204);
												break 'b57;
											}
										}
									} else {
										(v239, v240, v241, v242, v243) = (v205, v201, v202, v203, v204);
										break 'b57;
									}
								}
							}
							v244 = any(&v6);
							if v244 {
								if ((v239 > 0u32)) {
									(v200, v201, v202, v203, v204) = (v239, v240, v241, v242, v243);
									continue 'l39;
								} else {
									(v218, v219, v220, v221, v222) = (true, v240, v242, v241, v243);
									break 'b52;
								}
							} else {
								(v218, v219, v220, v221, v222) = (true, v240, v242, v241, v243);
								break 'b52;
							}
						}
						v223 = any(&v6);
						if v223 {
							if v218 {
								(((v81 as u64)) as *mut u32).write_unaligned(v219);
								(((v85 as u64)) as *mut u32).write_unaligned(v220);
								(((v89 as u64)) as *mut u32).write_unaligned(v221);
								(((v93 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v222)));
								break 'b24;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
				}
			} else {
				break 'b24;
			}
		}
		v125 = any(&v6);
		if v125 {
			v458 = v13.wrapping_add(v75.wrapping_mul(32u64));
			core::ptr::copy((v78 as u64) as *const u8, (v458 as u64) as *mut u8, 32);
			return;
		} else {
			return;
		}
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7af86701e37faa4e(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	'b5: {
		v1 = k;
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
					v107 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = clt_r(v89, splat(v107 as u32));
					v110 = and_r(v88, v109);
					v111 = any(&v110);
					if v111 {
						v116 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
						v118 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v110, v89), 12);
						v120 = bsl_r(v110, add_r(v90, v118), v90);
						v122 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v110, v89), 12);
						v124 = bsl_r(v110, add_r(v91, v122), v91);
						v126 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v110, v89), 12);
						v128 = bsl_r(v110, add_r(v92, v126), v92);
						if v111 {
							v131 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v110, v131, v120, v124, v128);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v120, v124, v128);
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
				v100 = and_r(v1, v99);
				v101 = any(&v100);
				if v101 {
					{ let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words1(v95); let ys = [0; 8]; let b = bits(&v100); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v139 = cne_r(v96, splat((0i64 as i32) as u32));
				v140 = and_r(v1, v139);
				v141 = any(&v140);
				if v141 {
					{ let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words1(v96); let ys = [0; 8]; let b = bits(&v140); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v148 = cne_r(v97, splat((0i64 as i32) as u32));
				v149 = and_r(v1, v148);
				v150 = any(&v149);
				if v150 {
					{ let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words1(v97); let ys = [0; 8]; let b = bits(&v149); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(16) as *mut R<1>).write_unaligned(v1);
			(st.add(48) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `rowBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b8b5421f38572cf(cx: Cx, k: R<1>) {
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
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v124: u32;
	'b5: {
		v5 = k;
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
	v60 = and_r(v5, v59);
	v61 = bic_r(v5, v60);
	v62 = any(&v61);
	if v62 {
		'b16: {
			v64 = bsl_r(v61, { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v66 = mul_r(bsl_r(v61, { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(8u32 as u32));
			v69 = add64(splat64(v7 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v71 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u32, v66.0[r], v61.0[r])));
			v73 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u32, v66.0[r], v61.0[r])));
			v75 = clt_r(v64, v73);
			v76 = and_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v80 = mul_r(splat(32u32 as u32), v64);
				v81 = bsl_r(v76, { let w0 = words1(v80); let w1 = words1(v71); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
				if v77 {
					(v86, v87, v88, v89) = (v76, 0u32, v19, splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v90 = add_r(v81, splat(v87 as u32));
							v91 = cge_r(v90, splat(v21 as u32));
							v92 = mul_r(v90, v71);
							v96 = orr_r(v91, cge_r(v92, add_r(v80, splat(32u32 as u32))));
							v97 = and_r(v86, v96);
							v98 = orr_r(v88, v97);
							v99 = bic_r(v86, v98);
							v100 = bic_r(v99, v60);
							v101 = any(&v100);
							if v101 {
								v105 = v92;
								v107 = sub_r(v105, v80);
								v108 = i88b69938d9c99912(cx, fp.wrapping_add(11264), v100, v69, v90);
								v110 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v107.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v111 = bic_r(v100, v110);
								v113 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v108.0[r], vreinterpretq_s32_u32(vandq_u32(v107.0[r], vdupq_n_u32(31))))));
								v119 = bsl_r(v100, orr_r(v89, bsl_r(v111, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v108.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v107).0[r], vdupq_n_u32(31))))))), v113)), v89);
								v122 = v119;
								break 'b22;
							} else {
								v122 = v89;
								break 'b22;
							}
						}
						if v101 {
							v124 = v87.wrapping_add(1u32);
							if v101 {
								if ((v124 < 34u32)) {
									(v86, v87, v88, v89) = (v100, v124, v98, v122);
									continue 'l17;
								} else {
									v84 = v122;
									break 'b16;
								}
							} else {
								v84 = v122;
								break 'b16;
							}
						} else {
							v84 = v122;
							break 'b16;
						}
					}
				} else {
					v84 = splat(0u32 as u32);
					break 'b16;
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b16;
			}
		}
		if v62 {
			{ let v: R<1> = v84; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v12 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v61.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `rootWeightsBatchKernel`'s region 1 (Split(153, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80070ea90afd97e5(cx: Cx, st: *mut u8) -> u32 {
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
	v79 = (st.add(64) as *const u64).read_unaligned();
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

/// `markCodesKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i878c89d523df78b6(cx: Cx) {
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
		v52 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(8 * r), v46.0[r])));
		v54 = clt_r(v52, splat(v12 as u32));
		v55 = bic_r(v46, v54);
		v56 = bsl_r(v55, splat(v12 as u32), v52);
		{ let i = words1(v56); stj_u32(v46, splat(1u32 as u32), |j| ((0u64.wrapping_add((v4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

/// `rowBucketOf`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88b69938d9c99912(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a5: R<1>) -> R<1> {
	let a1: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v10: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: i64;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v140: R<1>;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v137: R<1>;
	let mut v144: bool;
	let mut v138: R<1>;
	let mut v150: bool;
	let mut v146: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v148: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: u32;
	'b3: {
		v10 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v27 = lda_u32(add64(a0, splat64(0u64 as u64)), v10);
		v29 = ceq_r(v27, splat(2u32 as u32));
		v30 = and_r(v10, v29);
		v31 = any(&v30);
		if v31 {
			v34 = lda_u32(add64(a0, splat64(8u64 as u64)), v30);
			v35 = add_r(v34, a5);
			v39 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v35.0[r], v30.0[r])));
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
					v69 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v65.0[r], v57.0[r])));
					v71 = lda_u32(add64(a0, splat64(16u64 as u64)), v57);
					v72 = add64(a0, splat64(12u64 as u64));
					v73 = lda_u32(v72, v57);
					v75 = clt_r(v69, v73);
					v76 = bic_r(v57, v75);
					v77 = lda_u32(v72, v76);
					v79 = add_r(v71, bsl_r(v76, v77, v69));
					v83 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a4 as u64))) as *const u32, v79.0[r], v57.0[r])));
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
						v130 = add64(splat64(a3 as u64), mul64(cat_w(v127, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
						v132 = lda_u32(add64(a0, splat64(12u64 as u64)), v120);
						v134 = lda_u32(add64(a0, splat64(20u64 as u64)), v120);
						(v140, v141, v142, v143) = (v120, 0u32, splat(0u32 as u32), v132);
						'l14: loop {
							'b20: {
								v144 = any(&v140);
								if v144 {
									'b21: {
										v150 = (v141 < 32u32);
										if v150 {
											v154 = bsl_r(v140, clt_r(v142, v143), splat(if v150 { u32::MAX } else { 0 }));
											v157 = v154;
											break 'b21;
										} else {
											v157 = splat(if v150 { u32::MAX } else { 0 });
											break 'b21;
										}
									}
									v158 = v157;
									v159 = and_r(v140, v158);
									v160 = any(&v159);
									if v160 {
										v163 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v142, v143).0[r], vdupq_n_s32(-1))));
										v167 = lda_u64(add64(v130, mul64(cat_w(v163, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v159);
										v169 = lt64s(v167, v116);
										v170 = and_r(v159, v169);
										v171 = bic_r(v159, v169);
										v173 = bsl_r(v170, add_r(v163, splat(1u32 as u32)), v142);
										v174 = bsl_r(v171, v163, v143);
										if v160 {
											v177 = v141.wrapping_add(1u32);
											(v140, v141, v142, v143) = (v159, v177, v173, v174);
											continue 'l14;
										} else {
											v146 = v173;
											break 'b20;
										}
									} else {
										v146 = v142;
										break 'b20;
									}
								} else {
									v146 = v142;
									break 'b20;
								}
							}
							v148 = bsl_r(v120, add_r(v134, v146), v122);
							v137 = v148;
							break 'b15;
						}
					} else {
						v137 = v122;
						break 'b15;
					}
				}
				v138 = bsl_r(v90, v137, v89);
				v61 = v138;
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

/// `predictValuesForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cc5c24180309212(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ib222dbec1cb2a631(cx, k, st),
		1 => ie84a899e7b617eb1(cx, k, st),
		_ => 4294967295,
	}
}

/// `decompressRowsKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8debcf47ce8a6d0e(cx: Cx) {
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
	let mut v96: u64;
	let mut v102: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v106: u32;
	let mut v111: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v115: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v122: u64;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: i64;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v172: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v189: R<2>;
	let mut v187: R<2>;
	let mut v191: R<1>;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v216: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v244: R<1>;
	let mut v250: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v237: R<1>;
	let mut v239: f32;
	let mut v251: R<1>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v261: R<2>;
	let mut v265: R<1>;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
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
		if ((v93 >= 64u32)) {
			v96 = ((-1i64 as i32) as u64);
			v102 = v96;
			break 'b15;
		} else {
			v100 = 1u64.wrapping_shl(((v93 as u64)) as u32).wrapping_sub(1u64);
			v102 = v100;
			break 'b15;
		}
	}
	'b18: {
		v103 = (v38 as u32);
		if ((v103 >= 32u32)) {
			v106 = ((-1i64 as i32) as u32);
			v111 = v106;
			break 'b18;
		} else {
			v109 = 1u32.wrapping_shl(v103 as u32).wrapping_sub(1u32);
			v111 = v109;
			break 'b18;
		}
	}
	'b21: {
		v112 = (v36 as u32);
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v120 = v115;
			break 'b21;
		} else {
			v118 = 1u32.wrapping_shl(v112 as u32).wrapping_sub(1u32);
			v120 = v118;
			break 'b21;
		}
	}
	v122 = 1u64.wrapping_shl(((v91 as u64)) as u32);
	(v124, v125, v126, v127, v128, v129, v130, v131) = (v7, v77, splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }), splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }));
	'l22: loop {
		v132 = any(&v124);
		if v132 {
			v135 = clt_r(v125, splat(v40 as u32));
			v136 = and_r(v124, v135);
			v137 = any(&v136);
			if v137 {
				'b29: {
					v140 = (v93 as i64);
					v142 = mul64(splat64(v140 as u64), cat_w(v125, R([vdupq_n_u32(0); 1])));
					v144 = lo::<1, 2>(sar64(v142, ((6i64 as i64) as u32) % 64));
					v148 = lo::<1, 2>(sub64(v142, cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v144.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1]))));
					v150 = cge_r(v144, splat(v34 as u32));
					v151 = and_r(v136, v150);
					v152 = bic_r(v136, v151);
					v153 = any(&v152);
					if v153 {
						v157 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v148));
						v158 = sub_r(splat(v93 as u32), v157);
						v162 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v152, v144), 8);
						v164 = shrv64(v162, and_r(lo::<1, 2>(cat_w(v148, R([vdupq_n_u32(0); 1]))), splat(63)));
						v166 = cgt_r(v158, splat(0u32 as u32));
						v167 = and_r(v152, v166);
						v168 = add_r(v144, splat(1u32 as u32));
						v172 = ld_u64(base_on(&v167, 0u64.wrapping_add((v9 as u64))), ix_on(v167, v168), 8);
						v178 = bsl_w(v152, and_r(bsl_w(v167, orr_r(v164, shlv64(v172, and_r(lo::<1, 2>(cat_w(v157, R([vdupq_n_u32(0); 1]))), splat(63)))), v164), splat64(v102 as u64)), splat64(0u64 as u64));
						v181 = v178;
						break 'b29;
					} else {
						v181 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v103 == 0u32)) {
						v184 = cat_w(v125, R([vdupq_n_u32(0); 1]));
						v189 = v184;
						break 'b32;
					} else {
						v187 = and_r(v181, splat64(((v111 as u64)) as u64));
						v189 = v187;
						break 'b32;
					}
				}
				'b35: {
					v191 = bsl_r(v136, (lo::<1, 2>(v189)), v126);
					v192 = (v38 as u64);
					v193 = shr64(v181, (v192 as u32) % 64);
					v196 = lo::<1, 2>(and_r(v193, splat64(((v120 as u64)) as u64)));
					if ((v42 == (0i64 as i32))) {
						v200 = R(core::array::from_fn::<_, 1, _>(|r| vfmulq_f32_bits(({ let w0 = words1(v196); regs1(core::array::from_fn(|j| (((w0[j] as u32)) as f32).to_bits())) }).0[r], splat(v44.to_bits()).0[r])));
						v204 = v200;
						break 'b35;
					} else {
						if ((v42 == (2i64 as i32))) {
							v230 = v196;
							v204 = v230;
							break 'b35;
						} else {
							if ((v42 == (1i64 as i32))) {
								v237 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v10 as u64))) as *const u32, v196.0[r], v136.0[r])));
								v204 = v237;
								break 'b35;
							} else {
								v239 = f32::from_bits(2139095040u32 as u32);
								v204 = splat(v239.to_bits());
								break 'b35;
							}
						}
					}
				}
				'b42: {
					v205 = bsl_r(v136, v204, v127);
					v208 = bsl_r(v136, ne64(and_r(v181, splat64(v122 as u64)), splat64(0u64 as u64)), v128);
					v209 = fla((fp as u64).wrapping_add(16896), 4);
					{ let v = v191; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v136, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					{ let v = v205; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v136, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					{ let v = and_r(v208, splat(1)); stj_u8(v136, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v216 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v136, 12);
					v219 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r))));
					v221 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r))));
					v223 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
					v224 = bsl_r(v136, v219, v129);
					v225 = bsl_r(v136, v221, v130);
					v226 = bsl_r(v136, v223, v131);
					if ((v46 != 0u32)) {
						v244 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v11 as u64))) as *const u32, v224.0[r], v136.0[r])));
						v250 = v244;
						break 'b42;
					} else {
						v246 = v226;
						v247 = bic_r(v136, v246);
						v248 = bsl_r(v247, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(1065353216u32).to_bits()));
						v250 = v248;
						break 'b42;
					}
				}
				v251 = mul_r(splat(2u32 as u32), v125);
				v254 = add64(splat64(v12 as u64), mul64(cat_w(v251, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v256 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(({ let w0 = words1(v225); regs1(core::array::from_fn(|j| (-(f32::from_bits(w0[j] as u32))).to_bits())) }).0[r], v250.0[r], v225.0[r])));
				{ let i = words1(v251); stj_u32(v136, v256, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v258 = add_r(v251, splat(1u32 as u32));
				v261 = add64(splat64(v12 as u64), mul64(cat_w(v258, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v258); stj_u32(v136, R(core::array::from_fn::<_, 1, _>(|r| vfmulq_f32_bits(v225.0[r], v250.0[r]))), |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if v137 {
					v265 = add_r(v125, splat(v88 as u32));
					(v124, v125, v126, v127, v128, v129, v130, v131) = (v136, v265, v191, v205, v208, v224, v225, v226);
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

/// `numericBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fd27455c1910955(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<1>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v71: R<1>;
	let mut v78: bool;
	let mut v84: bool;
	let mut v80: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v82: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: u32;
	'b5: {
		v2 = k;
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (((v3 as u64)) as *const u32).read_unaligned();
		v16 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v21 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v25 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v21 >= v25)) {
				return;
			} else {
				v30 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v35 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v30 >= v35)) {
					return;
				} else {
					v39 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v44 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 >= v44)) {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v51 = cge_r(v49, splat(v14 as u32));
	v52 = and_r(v2, v51);
	v53 = bic_r(v2, v52);
	v54 = any(&v53);
	if v54 {
		'b15: {
			v56 = cat_w(v49, R([vdupq_n_u32(0); 1]));
			v59 = ld_u64((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v53, v49), 8);
			v61 = add64(splat64(v6 as u64), mul64(v56, splat64(4u64 as u64)));
			v64 = eq64(v59, splat64(((9223372036854775808u64 as i64)) as u64));
			v65 = bic_r(v53, v64);
			v66 = any(&v65);
			if v66 {
				(v74, v75, v76, v77) = (v65, 0u32, splat(0u32 as u32), splat(v16 as u32));
				'l14: loop {
					'b20: {
						v78 = any(&v74);
						if v78 {
							'b21: {
								v84 = (v75 < 32u32);
								if v84 {
									v88 = bsl_r(v74, clt_r(v76, v77), splat(if v84 { u32::MAX } else { 0 }));
									v91 = v88;
									break 'b21;
								} else {
									v91 = splat(if v84 { u32::MAX } else { 0 });
									break 'b21;
								}
							}
							v92 = v91;
							v93 = and_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v97 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v76, v77).0[r], vdupq_n_s32(-1))));
								v101 = ld_u64((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v93, v97), 8);
								v103 = lt64s(v101, v59);
								v104 = and_r(v93, v103);
								v105 = bic_r(v93, v103);
								v107 = bsl_r(v104, add_r(v97, splat(1u32 as u32)), v76);
								v108 = bsl_r(v105, v97, v77);
								if v94 {
									v111 = v75.wrapping_add(1u32);
									(v74, v75, v76, v77) = (v93, v111, v107, v108);
									continue 'l14;
								} else {
									v80 = v107;
									break 'b20;
								}
							} else {
								v80 = v76;
								break 'b20;
							}
						} else {
							v80 = v76;
							break 'b20;
						}
					}
					v82 = bsl_r(v65, add_r(splat(v18 as u32), v80), splat(0u32 as u32));
					v71 = v82;
					break 'b15;
				}
			} else {
				v71 = splat(0u32 as u32);
				break 'b15;
			}
		}
		{ let v: R<1> = v71; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v53.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `scanFlatTreesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92514372c288a109(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v35: u32;
	let mut v40: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v81: u32;
	'b5: {
		v0 = k;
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
	v48 = and_r(v0, v47);
	v49 = bic_r(v0, v48);
	v50 = any(&v49);
	if v50 {
		if v50 {
			if ((0u32 < v14)) {
				(v54, v55, v56, v57) = (0u32, 0u32, 0u32, 0u32);
				'l16: loop {
					v60 = v2.wrapping_add((((v54 as u64)).wrapping_mul(32u64)));
					(((v60 as u64)) as *mut u32).write_unaligned(v55);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v56);
					(((v60.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v57);
					v67 = (((v60.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v68 = v55.wrapping_add(v67);
					v70 = (((v60.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v71 = v56.wrapping_add(v70);
					v73 = (((v60.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v74 = v57.wrapping_add(v73);
					if v50 {
						v81 = v54.wrapping_add(1u32);
						if v50 {
							if ((v81 < v14)) {
								(v54, v55, v56, v57) = (v81, v68, v71, v74);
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

/// `rootWeightsBatchKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i948f534b5d15e225(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i7af86701e37faa4e(cx, k, st),
		1 => i55d6da6d24e78a23(cx, k, st),
		_ => 4294967295,
	}
}

