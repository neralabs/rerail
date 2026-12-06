//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `bestSplitAndAssignBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id740bb28388101e4(cx: Cx, k: R<2>) {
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
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: bool;
	let mut v147: u32;
	let mut v143: u32;
	let mut v145: u32;
	let mut v148: u16;
	let mut v149: u32;
	let mut v154: R<2>;
	let mut v155: R<2>;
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
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v195: u32;
	let mut v198: u64;
	let mut v199: i32;
	let mut v200: bool;
	let mut v207: R<2>;
	let mut v210: R<4>;
	let mut v213: R<4>;
	let mut v220: u64;
	let mut v223: u16;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v239: u32;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v229: i32;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v582: u32;
	let mut v263: R<2>;
	let mut v261: R<2>;
	let mut v255: bool;
	let mut v588: u32;
	let mut v264: f32;
	let mut v265: i16;
	let mut v266: R<4>;
	let mut v270: R<4>;
	let mut v272: R<4>;
	let mut v274: R<4>;
	let mut v278: R<4>;
	let mut v280: R<4>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v532: u32;
	let mut v590: u32;
	let mut v593: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: u32;
	let mut v537: u32;
	let mut v538: u32;
	let mut v542: R<2>;
	let mut v600: u32;
	let mut v598: u32;
	let mut v594: u32;
	let mut v323: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: bool;
	let mut v572: u16;
	let mut v601: u32;
	let mut v603: bool;
	let mut v294: u32;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v364: bool;
	let mut v553: R<4>;
	let mut v556: u32;
	let mut v557: R<2>;
	let mut v550: u32;
	let mut v611: bool;
	let mut v606: u32;
	let mut v608: u32;
	let mut v609: bool;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v564: bool;
	let mut v612: bool;
	let mut v329: u32;
	let mut v347: R<4>;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v386: R<2>;
	let mut v624: u64;
	let mut v407: R<2>;
	let mut v388: R<2>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v459: R<4>;
	let mut v473: R<4>;
	let mut v476: R<4>;
	let mut v479: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v635: u32;
	let mut v397: u32;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v429: R<2>;
	let mut v432: R<4>;
	let mut v433: R<2>;
	let mut v436: R<4>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v638: i16;
	let mut v639: u32;
	let mut v640: u32;
	let mut v657: u32;
	let mut v658: u32;
	let mut v414: u32;
	let mut v439: u32;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v642: i32;
	let mut v647: R<2>;
	let mut v648: R<4>;
	let mut v650: R<4>;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: bool;
	let mut v659: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v942: u64;
	let mut v441: u64;
	let mut v442: R<4>;
	let mut v444: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v888: bool;
	let mut v948: u32;
	let mut v946: u32;
	let mut v449: u32;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v690: R<4>;
	let mut v692: R<2>;
	let mut v693: R<4>;
	let mut v696: R<4>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<4>;
	let mut v708: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<4>;
	let mut v718: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: bool;
	let mut v670: u32;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: u32;
	let mut v675: u32;
	let mut v676: u32;
	let mut v680: R<2>;
	let mut v681: bool;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v763: u32;
	let mut v764: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v770: R<4>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v776: R<2>;
	let mut v777: R<4>;
	let mut v778: R<2>;
	let mut v782: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v902: R<2>;
	let mut v903: R<4>;
	let mut v891: u32;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v959: R<2>;
	let mut v961: R<2>;
	let mut v963: R<2>;
	let mut v965: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v744: bool;
	let mut v795: R<4>;
	let mut v790: u32;
	let mut v791: u32;
	let mut v792: bool;
	let mut v911: R<2>;
	let mut v916: bool;
	let mut v747: R<2>;
	let mut v749: R<2>;
	let mut v750: R<4>;
	let mut v751: R<2>;
	let mut v752: R<4>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v760: R<2>;
	let mut v804: bool;
	let mut v876: i16;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: bool;
	let mut v807: R<4>;
	let mut v924: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: bool;
	let mut v931: R<2>;
	let mut v819: R<4>;
	let mut v824: bool;
	let mut v832: R<2>;
	let mut v835: R<4>;
	let mut v836: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: u32;
	let mut v841: R<2>;
	let mut v844: R<2>;
	let mut v849: R<4>;
	let mut v850: R<2>;
	let mut v853: R<4>;
	let mut v858: R<4>;
	let mut v860: R<2>;
	let mut v863: R<4>;
	let mut v864: R<2>;
	let mut v868: R<2>;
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
					v207 = { let b = bits(&v183); let x = (v149 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
					(((v41.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words2(v207)[last(&v183)] as u32));
					v210 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v183, 8);
					{ let i = words2(iota(0)); stj_u32(v183, v207, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v213 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words2(iota(0)); stj_u32(v183, splat(v149 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
							v235 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v233.0[r]), vreinterpretq_s32_u32(splat(v199 as u32).0[r])); r += 1; } R(_o) });
							v236 = and_r(v10, v235);
							v237 = any(&v236);
							if v237 {
								'b45: {
									if v134 {
										v263 = splat(1u32 as u32);
										break 'b45;
									} else {
										v261 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v169 as u64))) as *const u32, v232.0[r], v236.0[r]); r += 1; } R(_o) };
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
									{ let i = words2(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v270 = fla((fp as u64).wrapping_add(31236), 12);
									{ let i = words2(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31236)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v272 = fla((fp as u64).wrapping_add(31240), 12);
									{ let i = words2(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31240)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v274 = fla((fp as u64).wrapping_add(31744), 12);
									zrob((fp as u64).wrapping_add(31744), &v236, 12);
									zro(at((fp as u64).wrapping_add(31744), iota(0), 12), &v236, 8);
									{ let i = words2(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31744)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v278 = fla((fp as u64).wrapping_add(31748), 12);
									{ let i = words2(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31748)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v280 = fla((fp as u64).wrapping_add(31752), 12);
									{ let i = words2(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31752)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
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
														v309 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v306.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
														v310 = and_r(v284, v309);
														v311 = bic_r(v284, v310);
														v312 = lda_u32(v304, v311);
														v314 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfcmpltq_f32_bits(v312.0[r], v295.0[r]); r += 1; } R(_o) });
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
											v338 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v320.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v339 = and_r(v284, v338);
											v340 = any(&v339);
											if v340 {
												v347 = add64(splat64(v166 as u64), mul64(sx64(mul_r(v233, splat(((v159 as i32)) as u32))), splat64(32u64 as u64)));
												v351 = add64(v347, mul64(cat_w(v320, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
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
											v368 = bsl_r(v236, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v289.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v364 { u32::MAX } else { 0 }));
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
												v423 = { let b = bits(&v381); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
												v424 = bsl_r(v381, v423, splat(4294967295u32 as u32));
												v429 = mul_r(add_r(mul_r(add_r(splat(v162 as u32), v232), splat(v70 as u32)), v407), splat(16u32 as u32));
												v432 = add64(splat64(v17 as u64), mul64(cat_w(v429, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v433 = mul_r(v424, splat(16u32 as u32));
												v436 = add64(splat64(v20 as u64), mul64(cat_w(v433, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												if v382 {
													v439 = 0u32;
													'l138: loop {
														v441 = ((v439 as u64)).wrapping_mul(4u64);
														v442 = add64(v436, splat64(v441 as u64));
														v444 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v17 as u64)).wrapping_add((v441 as u64))) as *const u32, v429.0[r], v381.0[r]); r += 1; } R(_o) };
														{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v444, v433, v381); for r in 0..2 { scatter_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((v441 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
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
										v459 = add64(splat64(v198 as u64), mul64(cat_w(v232, R([vdupq_n_u32(0); 2])), splat64(40u64 as u64)));
										{ let i = words2(v232); stj_u32(v236, v291, |j| ((0u64.wrapping_add((v198 as u64))).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words2(v232); stj_u16(v236, v290, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words2(v232); stj_u16(v236, v292, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										cpy(at(0u64.wrapping_add((v198 as u64)).wrapping_add(8u64), v232, 40), at((fp as u64).wrapping_add(31232), iota(0), 12), &v236, 12);
										cpy(at(0u64.wrapping_add((v198 as u64)).wrapping_add(20u64), v232, 40), at((fp as u64).wrapping_add(31744), iota(0), 12), &v236, 12);
										{ let i = words2(v232); stj_u32(v236, v263, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words2(v232); stj_u32(v236, v386, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										v473 = fla((fp as u64).wrapping_add(34048), 4);
										zrob((fp as u64).wrapping_add(34048), &v236, 4);
										{ let i = words2(iota(0)); stj_u16(v236, splat(v265 as i32 as u32), |j| (((fp as u64).wrapping_add(34048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v476 = fla((fp as u64).wrapping_add(34050), 4);
										{ let i = words2(iota(0)); stj_u16(v236, splat(v265 as i32 as u32), |j| (((fp as u64).wrapping_add(34050)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
											v513 = ceq_r(v506, R([vdupq_n_u32(0); 2]));
											v514 = and_r(v236, v513);
											v515 = any(&v514);
											if v515 {
												v518 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v519 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v520 = { let (_a, _b) = (v518, v519); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
												v522 = bsl_r(v514, v520, v226);
												v523 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v524 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v526 = bsl_r(v514, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v523.0[r]), vreinterpretq_s32_u32(v524.0[r])); r += 1; } R(_o) }), v227);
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
										v542 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(and_r(splat(v538 as u32), sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v180.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))).0[r]); r += 1; } R(_o) };
										if v237 {
											'b84: {
												v545 = and_r(v236, v534);
												v546 = bic_r(v236, v534);
												v547 = any(&v545);
												if v547 {
													v553 = add64(splat64(v172 as u64), cat_w(v232, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v232); stj_u8(v545, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v556 = v228.wrapping_add(0u32);
													v557 = add_r(splat(v556 as u32), v542);
													{ let i = words2(v557); stj_u16(v545, v232, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													break 'b84;
												} else {
													break 'b84;
												}
											}
											v564 = any(&v546);
											if v564 {
												{ let i = words2(v232); stj_u8(v546, splat(0u8 as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v647 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v642 as u32), v109), splat(0xffff)).0[r])))); r += 1; } R(_o) }), splat(0xffff));
											v648 = cat_w(v647, R([vdupq_n_u32(0); 2]));
											v650 = add64(splat64(v171 as u64), mul64(v648, splat64(8u64 as u64)));
											v651 = v647;
											v653 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v651.0[r]), vreinterpretq_s32_u32(splat(v199 as u32).0[r])); r += 1; } R(_o) });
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
															{ let i = words2(v647); stj_u32(v685, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words2(v647); stj_u32(v685, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
															{ let i = words2(v647); stj_u32(v725, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words2(v647); stj_u32(v725, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
														v754 = { let (_a, _b) = (v751, v753); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
														v756 = bsl_r(v726, v754, splat(0u32 as u32));
														v757 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v758 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v760 = bsl_r(v726, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v757.0[r]), vreinterpretq_s32_u32(v758.0[r])); r += 1; } R(_o) }), splat(if false { u32::MAX } else { 0 }));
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
											v670 = { let v = words2(v666); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v672 = ceq_r(v667, R([vdupq_n_u32(0); 2]));
											v673 = and_r(v10, v672);
											v674 = bits(&v673) as u32;
											v675 = (v674.count_ones() as u32);
											v676 = bits(&v673) as u32;
											v680 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(and_r(splat(v676 as u32), sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v180.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))).0[r]); r += 1; } R(_o) };
											v681 = any(&v673);
											if v681 {
												'b179: {
													v763 = v639.wrapping_add(0u32);
													v764 = add_r(splat(v763 as u32), v680);
													v766 = clt_r(v764, splat(v239 as u32));
													v767 = and_r(v673, v766);
													v768 = bic_r(v673, v766);
													v770 = mul64(cat_w(v764, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64));
													v772 = ld_u16(base_on(&v767, 0u64.wrapping_add((v31 as u64))), ix_on(v767, v764), 2);
													v773 = v772;
													v776 = bsl_r(v768, add_r(splat(v149 as u32), sub_r(v764, splat(v239 as u32))), v773);
													v777 = add64(splat64(v178 as u64), v770);
													v778 = and_r(v776, splat(0xffff));
													{ let i = words2(v764); stj_u16(v673, v778, |j| ((0u64.wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words2(v764); stj_u16(v673, v647, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v782 = add_r(splat(1u32 as u32), v764);
													v784 = clt_r(v782, splat(255u32 as u32));
													v785 = and_r(v673, v784);
													v786 = bic_r(v673, v784);
													v787 = any(&v785);
													if v787 {
														v795 = add64(splat64(v172 as u64), cat_w(v776, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v776); stj_u8(v785, and_r(v782, splat(0xff)), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words2(v782); stj_u16(v785, v778, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b179;
													} else {
														break 'b179;
													}
												}
												'b190: {
													v804 = any(&v786);
													if v804 {
														v807 = add64(splat64(v172 as u64), cat_w(v776, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v776); stj_u8(v786, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												'b197: {
													v813 = ceq_r(v668, R([vdupq_n_u32(0); 2]));
													v814 = and_r(v673, v813);
													v815 = bic_r(v673, v813);
													v816 = any(&v814);
													if v816 {
														{ let i = words2(v647); stj_u32(v814, v651, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v819 = add64(v650, splat64(4u64 as u64));
														{ let i = words2(v647); stj_u32(v814, v776, |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b197;
													} else {
														break 'b197;
													}
												}
												'b200: {
													v824 = any(&v815);
													if v824 {
														{ let i = words2(v647); stj_u32(v815, v776, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words2(v647); stj_u32(v815, v651, |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
												v841 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vclzq_u32(v836.0[r]); r += 1; } R(_o) };
												v844 = bsl_r(v839, sub_r(splat(31u32 as u32), v841), splat(v840 as u32));
												sta_u32(v835, v673, add_r(v836, (({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v844.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }))));
												v849 = add64(v650, splat64(4u64 as u64));
												v850 = ld_u32((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v673, v647), 8);
												v853 = add64(splat64(v169 as u64), mul64(sx64(v850), splat64(4u64 as u64)));
												sta_u32(v853, v673, add_r(v836, (({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v844.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }))));
												v858 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v673, 4);
												v860 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v673, v647), 8);
												{ let i = words2(iota(0)); stj_u16(v673, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v860.0[r])))); r += 1; } R(_o) }), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v863 = fla((fp as u64).wrapping_add(35586), 4);
												v864 = ld_u32((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v673, v647), 8);
												{ let i = words2(iota(0)); stj_u16(v673, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v864.0[r])))); r += 1; } R(_o) }), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
											v903 = cat_w(v902, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v902); stj_u8(v895, splat(0u8 as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let (v, ix, km): (R<2>, R<2>, R<2>) = (splat(0u32 as u32), v902, v895); for r in 0..2 { scatter_u32((0u64.wrapping_add((v169 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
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
											{ let i = words2(v924); stj_u16(v920, splat(0u16 as u32), |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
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
							{ let b = bits(&v183); let xs = words2(splat(1u32 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r | x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v183); let xs = words2(splat(v588 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v183); let xs = words2(splat(v149 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v183); let xs = words2(splat(v582 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `markCodesKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn idd521b1949756b13(cx: Cx, k: R<2>) {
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
		v53 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(4 * r), v47.0[r]); r += 1; } R(_o) };
		v55 = clt_r(v53, splat(v12 as u32));
		v56 = bic_r(v47, v55);
		v57 = bsl_r(v56, splat(v12 as u32), v53);
		{ let (v, ix, km): (R<2>, R<2>, R<2>) = (splat(1u32 as u32), v57, v47); for r in 0..2 { scatter_u32((0u64.wrapping_add((v4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `decompressRowsKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ie60983d3d8cdc6de(cx: Cx) {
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
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: i64;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v172: R<4>;
	let mut v178: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v189: R<4>;
	let mut v187: R<4>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v244: R<2>;
	let mut v250: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v237: R<2>;
	let mut v239: f32;
	let mut v251: R<2>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v261: R<4>;
	let mut v265: R<2>;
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
					v142 = mul64(splat64(v140 as u64), cat_w(v125, R([vdupq_n_u32(0); 2])));
					v144 = lo::<2, 4>(sar64(v142, ((6i64 as i64) as u32) % 64));
					v148 = lo::<2, 4>(sub64(v142, cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v144.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2]))));
					v150 = cge_r(v144, splat(v34 as u32));
					v151 = and_r(v136, v150);
					v152 = bic_r(v136, v151);
					v153 = any(&v152);
					if v153 {
						v157 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v148));
						v158 = sub_r(splat(v93 as u32), v157);
						v162 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v152, v144), 8);
						v164 = shrv64(v162, and_r(lo::<2, 4>(cat_w(v148, R([vdupq_n_u32(0); 2]))), splat(63)));
						v166 = cgt_r(v158, splat(0u32 as u32));
						v167 = and_r(v152, v166);
						v168 = add_r(v144, splat(1u32 as u32));
						v172 = ld_u64(base_on(&v167, 0u64.wrapping_add((v9 as u64))), ix_on(v167, v168), 8);
						v178 = bsl_w(v152, and_r(bsl_w(v167, orr_r(v164, shlv64(v172, and_r(lo::<2, 4>(cat_w(v157, R([vdupq_n_u32(0); 2]))), splat(63)))), v164), splat64(v102 as u64)), splat64(0u64 as u64));
						v181 = v178;
						break 'b29;
					} else {
						v181 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v103 == 0u32)) {
						v184 = cat_w(v125, R([vdupq_n_u32(0); 2]));
						v189 = v184;
						break 'b32;
					} else {
						v187 = and_r(v181, splat64(((v111 as u64)) as u64));
						v189 = v187;
						break 'b32;
					}
				}
				'b35: {
					v191 = bsl_r(v136, (lo::<2, 4>(v189)), v126);
					v192 = (v38 as u64);
					v193 = shr64(v181, (v192 as u32) % 64);
					v196 = lo::<2, 4>(and_r(v193, splat64(((v120 as u64)) as u64)));
					if ((v42 == (0i64 as i32))) {
						v200 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmulq_f32_bits(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcvtq_f32_u32_bits(v196.0[r]); r += 1; } R(_o) }).0[r], splat(v44.to_bits()).0[r]); r += 1; } R(_o) };
						v204 = v200;
						break 'b35;
					} else {
						if ((v42 == (2i64 as i32))) {
							v230 = v196;
							v204 = v230;
							break 'b35;
						} else {
							if ((v42 == (1i64 as i32))) {
								v237 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v10 as u64))) as *const u32, v196.0[r], v136.0[r]); r += 1; } R(_o) };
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
					{ let v = v191; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v136, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = v205; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v136, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = and_r(v208, splat(1)); stj_u8(v136, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v216 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v136, 12);
					v219 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v221 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v223 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
					v224 = bsl_r(v136, v219, v129);
					v225 = bsl_r(v136, v221, v130);
					v226 = bsl_r(v136, v223, v131);
					if ((v46 != 0u32)) {
						v244 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v11 as u64))) as *const u32, v224.0[r], v136.0[r]); r += 1; } R(_o) };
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
				v254 = add64(splat64(v12 as u64), mul64(cat_w(v251, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v256 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(eor_r(v225, splat(0x8000_0000u32)).0[r], v250.0[r], v225.0[r]); r += 1; } R(_o) };
				{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v256, v251, v136); for r in 0..2 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v258 = add_r(v251, splat(1u32 as u32));
				v261 = add64(splat64(v12 as u64), mul64(cat_w(v258, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let (v, ix, km): (R<2>, R<2>, R<2>) = (({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmulq_f32_bits(v225.0[r], v250.0[r]); r += 1; } R(_o) }), v258, v136); for r in 0..2 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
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

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ie8857ad9d19b6736(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v20: R<2>;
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
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v41: R<2>;
	let mut v64: bool;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v103: u32;
	let mut v104: R<2>;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v93: u32;
	let mut v98: u32;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v332: bool;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v341: R<4>;
	let mut v343: R<2>;
	let mut v507: bool;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v735: R<2>;
	let mut v740: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: u32;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v516: R<4>;
	let mut v518: R<2>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: f32;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v370: R<2>;
	let mut v372: R<4>;
	let mut v374: R<4>;
	let mut v375: u64;
	let mut v377: R<4>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v479: R<4>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: u32;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v412: R<2>;
	let mut v493: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: f32;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v425: R<4>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v435: R<2>;
	let mut v441: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v420: R<2>;
	let mut v444: u32;
	let mut v545: R<2>;
	let mut v547: R<4>;
	let mut v549: R<4>;
	let mut v550: u64;
	let mut v552: R<4>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v712: R<2>;
	let mut v714: R<2>;
	let mut v718: R<4>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v563: R<2>;
	let mut v567: R<2>;
	let mut v572: R<2>;
	let mut v577: R<2>;
	let mut v582: R<2>;
	let mut v586: R<2>;
	let mut v633: R<2>;
	let mut v588: R<2>;
	let mut v592: R<2>;
	let mut v597: R<2>;
	let mut v602: R<2>;
	let mut v607: R<2>;
	let mut v612: R<2>;
	let mut v617: R<2>;
	let mut v622: R<2>;
	let mut v627: R<2>;
	let mut v631: R<2>;
	let mut v732: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v639: R<2>;
	let mut v640: bool;
	let mut v683: u32;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v651: R<2>;
	let mut v664: R<4>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v674: R<2>;
	let mut v680: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v659: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	'b5: {
		v20 = R([vdupq_n_u32(u32::MAX); 2]);
		v21 = (*cx.argv.add(0) as u64);
		v22 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v41 = R([vdupq_n_u32(0); 2]);
		v64 = false;
		v66 = (((v21 as u64)) as *const u32).read_unaligned();
		v68 = (((v21.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v21.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v75 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v79 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v75 >= v79)) {
				return;
			} else {
				v84 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v89 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v84 >= v89)) {
					return;
				} else {
					v93 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v98 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v93 >= v98)) {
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
	v103 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v104 = iota(cx.lid0);
	v105 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v106 = and_r(v104, splat(0xffff));
	v109 = v103.wrapping_mul(((((v105 as u16)) as u32)));
	v111 = add_r(splat(v109 as u32), v106);
	v113 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v114 = v66.checked_div(v68).unwrap_or(0);
	v115 = { let w0 = words2(v111); let w1 = words2(splat(v114 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
	v117 = sub_r(v111, mul_r(v115, splat(v114 as u32)));
	v118 = cge_r(v111, splat(v66 as u32));
	v121 = orr_r(v118, cge_r(v117, splat(v113 as u32)));
	v122 = bic_r(v20, v121);
	v123 = any(&v122);
	if v123 {
		'b14: {
			v126 = add_r(mul_r(v117, splat(v68 as u32)), v115);
			v127 = (v70 <= 8u32);
			if ((0u32 < v70)) {
				v132 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(0u64), v117);
				v135 = v132;
				break 'b14;
			} else {
				v135 = splat(0u32 as u32);
				break 'b14;
			}
		}
		'b17: {
			if ((1u32 < v70)) {
				v139 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(32u64), v117);
				v142 = v139;
				break 'b17;
			} else {
				v142 = splat(0u32 as u32);
				break 'b17;
			}
		}
		'b20: {
			if ((2u32 < v70)) {
				v146 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(64u64), v117);
				v149 = v146;
				break 'b20;
			} else {
				v149 = splat(0u32 as u32);
				break 'b20;
			}
		}
		'b23: {
			if ((3u32 < v70)) {
				v153 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(96u64), v117);
				v156 = v153;
				break 'b23;
			} else {
				v156 = splat(0u32 as u32);
				break 'b23;
			}
		}
		'b26: {
			if ((4u32 < v70)) {
				v160 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(128u64), v117);
				v163 = v160;
				break 'b26;
			} else {
				v163 = splat(0u32 as u32);
				break 'b26;
			}
		}
		'b29: {
			if ((5u32 < v70)) {
				v167 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(160u64), v117);
				v170 = v167;
				break 'b29;
			} else {
				v170 = splat(0u32 as u32);
				break 'b29;
			}
		}
		'b32: {
			if ((6u32 < v70)) {
				v174 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(192u64), v117);
				v177 = v174;
				break 'b32;
			} else {
				v177 = splat(0u32 as u32);
				break 'b32;
			}
		}
		'b35: {
			if ((7u32 < v70)) {
				v181 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v122, v22.wrapping_add(224u64), v117);
				v184 = v181;
				break 'b35;
			} else {
				v184 = splat(0u32 as u32);
				break 'b35;
			}
		}
		'b38: {
			if v127 {
				v194 = bsl_r(v122, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v135, v142), v149), v156), v163), v170), v177), v184), splat(256u32 as u32)), splat(if v127 { u32::MAX } else { 0 }));
				v197 = v194;
				break 'b38;
			} else {
				v197 = splat(if v127 { u32::MAX } else { 0 });
				break 'b38;
			}
		}
		'b43: {
			v198 = v197;
			v199 = and_r(v122, v198);
			v200 = bic_r(v122, v198);
			v202 = orr_r(v135, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v142.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v204 = orr_r(v202, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v149.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v207 = bsl_r(v199, orr_r(v204, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v156.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v209 = orr_r(v163, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v170.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v211 = orr_r(v209, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v214 = bsl_r(v199, orr_r(v211, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v184.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v215 = any(&v200);
			if v215 {
				v219 = bsl_r(v200, orr_r(v135, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v142.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v222 = bsl_r(v200, orr_r(v149, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v156.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v225 = bsl_r(v200, orr_r(v163, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v170.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v228 = bsl_r(v200, orr_r(v177, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v184.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				if ((!v127)) {
					'b48: {
						if ((8u32 < v70)) {
							v255 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(256u64), v117);
							v258 = v255;
							break 'b48;
						} else {
							v258 = splat(0u32 as u32);
							break 'b48;
						}
					}
					'b57: {
						if ((9u32 < v70)) {
							v262 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(288u64), v117);
							v265 = v262;
							break 'b57;
						} else {
							v265 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b70: {
						if ((10u32 < v70)) {
							v269 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(320u64), v117);
							v272 = v269;
							break 'b70;
						} else {
							v272 = splat(0u32 as u32);
							break 'b70;
						}
					}
					'b83: {
						if ((11u32 < v70)) {
							v276 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(352u64), v117);
							v279 = v276;
							break 'b83;
						} else {
							v279 = splat(0u32 as u32);
							break 'b83;
						}
					}
					'b102: {
						if ((12u32 < v70)) {
							v283 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(384u64), v117);
							v286 = v283;
							break 'b102;
						} else {
							v286 = splat(0u32 as u32);
							break 'b102;
						}
					}
					'b122: {
						if ((13u32 < v70)) {
							v290 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(416u64), v117);
							v293 = v290;
							break 'b122;
						} else {
							v293 = splat(0u32 as u32);
							break 'b122;
						}
					}
					'b134: {
						if ((14u32 < v70)) {
							v297 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(448u64), v117);
							v300 = v297;
							break 'b134;
						} else {
							v300 = splat(0u32 as u32);
							break 'b134;
						}
					}
					'b142: {
						if ((15u32 < v70)) {
							v304 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v200, v22.wrapping_add(480u64), v117);
							v307 = v304;
							break 'b142;
						} else {
							v307 = splat(0u32 as u32);
							break 'b142;
						}
					}
					v310 = bsl_r(v200, orr_r(v258, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v265.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v313 = bsl_r(v200, orr_r(v272, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v279.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v316 = bsl_r(v200, orr_r(v286, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v293.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v319 = bsl_r(v200, orr_r(v300, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v307.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					(v232, v233, v234, v235, v236, v237, v238, v239) = (v219, v222, v225, v228, v310, v313, v316, v319);
					break 'b43;
				} else {
					(v232, v233, v234, v235, v236, v237, v238, v239) = (v219, v222, v225, v228, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b43;
				}
			} else {
				(v232, v233, v234, v235, v236, v237, v238, v239) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b43;
			}
		}
		'b50: {
			v243 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v115.0[r], v122.0[r]); r += 1; } R(_o) };
			v244 = add_r(v115, splat(1u32 as u32));
			v248 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v244.0[r], v122.0[r]); r += 1; } R(_o) };
			v249 = any(&v199);
			if v249 {
				(v326, v327, v328, v329, v330, v331) = (v199, v243, v41, splat(if v64 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l49: loop {
					v332 = any(&v326);
					if v332 {
						v335 = clt_r(v327, v248);
						v336 = and_r(v326, v335);
						v337 = any(&v336);
						if v337 {
							'b73: {
								v341 = mul64(cat_w(v327, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v343 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v327.0[r], v336.0[r]); r += 1; } R(_o) };
								if v337 {
									if ((0u32 < v72)) {
										(v346, v347, v348, v349, v350) = (v336, v343, v41, v329, 0u32);
										'l78: loop {
											'b96: {
												v352 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v347.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v353 = and_r(v346, v352);
												v354 = orr_r(v348, v353);
												v355 = bic_r(v346, v354);
												v356 = bic_r(v355, v121);
												v357 = any(&v356);
												if v357 {
													'b105: {
														v370 = mul_r(v347, splat(2u32 as u32));
														v372 = mul64(cat_w(v370, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v374 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v356, v370), 8);
														v375 = v27.wrapping_add(8u64);
														v377 = ld_u64((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v356, v370), 8);
														v378 = lo::<2, 4>(v374);
														v380 = lo::<2, 4>(shr64(v374, (32u64 as u32) % 64));
														v381 = and_r(v378, splat(65535u32 as u32));
														v382 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v378.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v384 = clt_r(v381, splat(4u32 as u32));
														v385 = bic_r(v356, v384);
														v386 = bsl_r(v385, v214, v207);
														v390 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v386.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v381, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v392 = ceq_r(v382, splat(1u32 as u32));
														v393 = and_r(v356, v392);
														v394 = bic_r(v356, v392);
														v396 = bsl_r(v393, clt_r(v390, v380), v349);
														v397 = any(&v394);
														if v397 {
															v404 = ceq_r(v382, splat(0u32 as u32));
															v405 = and_r(v394, v404);
															v406 = bic_r(v394, v404);
															v408 = bsl_r(v405, ceq_r(v390, v380), v396);
															v409 = any(&v406);
															if v409 {
																v425 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v380, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v427 = and_r(v390, splat(0xffff));
																v428 = clt_r(v427, splat(512u32 as u32));
																v429 = v428;
																v430 = and_r(v406, v429);
																v435 = lda_u32(add64(v425, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v427.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v430);
																v441 = bsl_r(v406, and_r(v428, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v435.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v427, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v408);
																v412 = v441;
																break 'b105;
															} else {
																v412 = v408;
																break 'b105;
															}
														} else {
															v412 = v396;
															break 'b105;
														}
													}
													v413 = v412;
													v414 = bic_r(v356, v413);
													v415 = lo::<2, 4>(v377);
													v420 = bsl_r(v356, bsl_r(v414, (lo::<2, 4>(shr64(v377, (32u64 as u32) % 64))), v415), v347);
													(v400, v401) = (v420, v412);
													break 'b96;
												} else {
													(v400, v401) = (v347, v349);
													break 'b96;
												}
											}
											if v357 {
												v444 = v350.wrapping_add(1u32);
												if v357 {
													if ((v444 < v72)) {
														(v346, v347, v348, v349, v350) = (v356, v400, v354, v401, v444);
														continue 'l78;
													} else {
														(v359, v360) = (v400, v401);
														break 'b73;
													}
												} else {
													(v359, v360) = (v400, v401);
													break 'b73;
												}
											} else {
												(v359, v360) = (v400, v401);
												break 'b73;
											}
										}
									} else {
										(v359, v360) = (v343, v329);
										break 'b73;
									}
								} else {
									(v359, v360) = (v343, v329);
									break 'b73;
								}
							}
							'b88: {
								v361 = bic_r(v336, v121);
								v362 = any(&v361);
								if v362 {
									v453 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v359.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v454 = and_r(v361, v453);
									v455 = f32::from_bits(2143289344u32 as u32);
									v456 = bsl_r(v454, splat(v455.to_bits()), v330);
									v457 = bsl_r(v454, splat(v455.to_bits()), v331);
									v458 = orr_r(v328, v454);
									v459 = bic_r(v361, v458);
									v460 = bic_r(v459, v121);
									v461 = any(&v460);
									if v461 {
										v473 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v359, splat((1i64 as i32) as u32)));
										v475 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v327.0[r], v460.0[r]); r += 1; } R(_o) };
										v479 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v460, v473), 8);
										v482 = ((lo::<2, 4>(v479)));
										v483 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v475.0[r], v482.0[r], v457.0[r]); r += 1; } R(_o) };
										v484 = bsl_r(v460, v483, v457);
										v488 = ((lo::<2, 4>(shr64(v479, (32u64 as u32) % 64))));
										v489 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v475.0[r], v488.0[r], v456.0[r]); r += 1; } R(_o) };
										v490 = bsl_r(v460, v489, v456);
										(v464, v465, v466) = (v458, v490, v484);
										break 'b88;
									} else {
										(v464, v465, v466) = (v458, v456, v457);
										break 'b88;
									}
								} else {
									(v464, v465, v466) = (v328, v330, v331);
									break 'b88;
								}
							}
							v467 = bic_r(v336, v464);
							v468 = bic_r(v467, v121);
							v469 = any(&v468);
							if v469 {
								v493 = add_r(v327, splat(1u32 as u32));
								(v326, v327, v328, v329, v330, v331) = (v468, v493, v464, v360, v465, v466);
								continue 'l49;
							} else {
								(v323, v324) = (v465, v466);
								break 'b50;
							}
						} else {
							(v323, v324) = (v330, v331);
							break 'b50;
						}
					} else {
						(v323, v324) = (v330, v331);
						break 'b50;
					}
				}
			} else {
				(v323, v324) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b50;
			}
		}
		'b61: {
			if v215 {
				(v501, v502, v503, v504, v505, v506) = (v200, v243, v41, splat(if v64 { u32::MAX } else { 0 }), v323, v324);
				'l60: loop {
					v507 = any(&v501);
					if v507 {
						v510 = clt_r(v502, v248);
						v511 = and_r(v501, v510);
						v512 = any(&v511);
						if v512 {
							'b91: {
								v516 = mul64(cat_w(v502, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v518 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v502.0[r], v511.0[r]); r += 1; } R(_o) };
								if v512 {
									if ((0u32 < v72)) {
										(v521, v522, v523, v524, v525) = (v511, v518, v41, v504, 0u32);
										'l99: loop {
											'b119: {
												v527 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v522.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v528 = and_r(v521, v527);
												v529 = orr_r(v523, v528);
												v530 = bic_r(v521, v529);
												v531 = bic_r(v530, v121);
												v532 = any(&v531);
												if v532 {
													'b125: {
														v545 = mul_r(v522, splat(2u32 as u32));
														v547 = mul64(cat_w(v545, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v549 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v531, v545), 8);
														v550 = v27.wrapping_add(8u64);
														v552 = ld_u64((0u64.wrapping_add((v550 as u64))) as *const u8, ix_on(v531, v545), 8);
														v553 = lo::<2, 4>(v549);
														v555 = lo::<2, 4>(shr64(v549, (32u64 as u32) % 64));
														v556 = and_r(v553, splat(65535u32 as u32));
														v557 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v553.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v127 {
															v563 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v556.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v567 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v563, splat(0u32 as u32)), splat(1))), v232);
															v572 = orr_r(v567, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v563, splat(1u32 as u32)), splat(1))), v233));
															v577 = orr_r(v572, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v563, splat(2u32 as u32)), splat(1))), v234));
															v582 = orr_r(v577, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v563, splat(3u32 as u32)), splat(1))), v235));
															v586 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v582.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v556, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v633 = v586;
															break 'b125;
														} else {
															v588 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v556.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v592 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(0u32 as u32)), splat(1))), v232);
															v597 = orr_r(v592, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(1u32 as u32)), splat(1))), v233));
															v602 = orr_r(v597, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(2u32 as u32)), splat(1))), v234));
															v607 = orr_r(v602, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(3u32 as u32)), splat(1))), v235));
															v612 = orr_r(v607, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(4u32 as u32)), splat(1))), v236));
															v617 = orr_r(v612, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(5u32 as u32)), splat(1))), v237));
															v622 = orr_r(v617, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(6u32 as u32)), splat(1))), v238));
															v627 = orr_r(v622, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(7u32 as u32)), splat(1))), v239));
															v631 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v627.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v556, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v633 = v631;
															break 'b125;
														}
													}
													'b137: {
														v635 = ceq_r(v557, splat(1u32 as u32));
														v636 = and_r(v531, v635);
														v637 = bic_r(v531, v635);
														v639 = bsl_r(v636, clt_r(v633, v555), v524);
														v640 = any(&v637);
														if v640 {
															v643 = ceq_r(v557, splat(0u32 as u32));
															v644 = and_r(v637, v643);
															v645 = bic_r(v637, v643);
															v647 = bsl_r(v644, ceq_r(v633, v555), v639);
															v648 = any(&v645);
															if v648 {
																v664 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v555, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v666 = and_r(v633, splat(0xffff));
																v667 = clt_r(v666, splat(512u32 as u32));
																v668 = v667;
																v669 = and_r(v645, v668);
																v674 = lda_u32(add64(v664, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v666.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v669);
																v680 = bsl_r(v645, and_r(v667, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v674.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v666, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v647);
																v651 = v680;
																break 'b137;
															} else {
																v651 = v647;
																break 'b137;
															}
														} else {
															v651 = v639;
															break 'b137;
														}
													}
													v652 = v651;
													v653 = bic_r(v531, v652);
													v654 = lo::<2, 4>(v552);
													v659 = bsl_r(v531, bsl_r(v653, (lo::<2, 4>(shr64(v552, (32u64 as u32) % 64))), v654), v522);
													(v560, v561) = (v659, v651);
													break 'b119;
												} else {
													(v560, v561) = (v522, v524);
													break 'b119;
												}
											}
											if v532 {
												v683 = v525.wrapping_add(1u32);
												if v532 {
													if ((v683 < v72)) {
														(v521, v522, v523, v524, v525) = (v531, v560, v529, v561, v683);
														continue 'l99;
													} else {
														(v534, v535) = (v560, v561);
														break 'b91;
													}
												} else {
													(v534, v535) = (v560, v561);
													break 'b91;
												}
											} else {
												(v534, v535) = (v560, v561);
												break 'b91;
											}
										}
									} else {
										(v534, v535) = (v518, v504);
										break 'b91;
									}
								} else {
									(v534, v535) = (v518, v504);
									break 'b91;
								}
							}
							'b112: {
								v536 = bic_r(v511, v121);
								v537 = any(&v536);
								if v537 {
									v692 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v534.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v693 = and_r(v536, v692);
									v694 = f32::from_bits(2143289344u32 as u32);
									v695 = bsl_r(v693, splat(v694.to_bits()), v505);
									v696 = bsl_r(v693, splat(v694.to_bits()), v506);
									v697 = orr_r(v503, v693);
									v698 = bic_r(v536, v697);
									v699 = bic_r(v698, v121);
									v700 = any(&v699);
									if v700 {
										v712 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v534, splat((1i64 as i32) as u32)));
										v714 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v502.0[r], v699.0[r]); r += 1; } R(_o) };
										v718 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v699, v712), 8);
										v721 = ((lo::<2, 4>(v718)));
										v722 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v714.0[r], v721.0[r], v696.0[r]); r += 1; } R(_o) };
										v723 = bsl_r(v699, v722, v696);
										v727 = ((lo::<2, 4>(shr64(v718, (32u64 as u32) % 64))));
										v728 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v714.0[r], v727.0[r], v695.0[r]); r += 1; } R(_o) };
										v729 = bsl_r(v699, v728, v695);
										(v703, v704, v705) = (v697, v729, v723);
										break 'b112;
									} else {
										(v703, v704, v705) = (v697, v695, v696);
										break 'b112;
									}
								} else {
									(v703, v704, v705) = (v503, v505, v506);
									break 'b112;
								}
							}
							v706 = bic_r(v511, v703);
							v707 = bic_r(v706, v121);
							v708 = any(&v707);
							if v708 {
								v732 = add_r(v502, splat(1u32 as u32));
								(v501, v502, v503, v504, v505, v506) = (v707, v732, v703, v535, v704, v705);
								continue 'l60;
							} else {
								(v498, v499) = (v705, v704);
								break 'b61;
							}
						} else {
							(v498, v499) = (v506, v505);
							break 'b61;
						}
					} else {
						(v498, v499) = (v506, v505);
						break 'b61;
					}
				}
			} else {
				(v498, v499) = (v324, v323);
				break 'b61;
			}
		}
		if v123 {
			v735 = mul_r(splat(2u32 as u32), v126);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v498, v735, v122); for r in 0..2 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v740 = add_r(v735, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v499, v740, v122); for r in 0..2 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `initBatchTreesKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iedf93d35d26ee94d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v76: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: u32;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v266: u32;
	let mut v268: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v97: R<2>;
	let mut v188: u32;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v110: u32;
	let mut v200: u32;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v219: R<4>;
	let mut v217: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v230: R<4>;
	let mut v232: R<4>;
	let mut v234: R<4>;
	let mut v236: R<4>;
	let mut v238: R<4>;
	let mut v240: R<4>;
	let mut v242: R<4>;
	let mut v244: u64;
	let mut v141: R<4>;
	let mut v139: u64;
	let mut v248: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: u64;
	let mut v259: u64;
	let mut v171: u64;
	let mut v182: u64;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v28 = (((v2 as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v38 = (((v2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v40 = (((v2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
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
	v71 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v72 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v72 >= v28)) {
		return;
	} else {
		v76 = fla((fp as u64).wrapping_add(14848), 12);
		zrob((fp as u64).wrapping_add(14848), &v1, 12);
		zro(at((fp as u64).wrapping_add(14848), iota(0), 12), &v1, 8);
		{ let i = words2(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v80 = fla((fp as u64).wrapping_add(14852), 12);
		{ let i = words2(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14852)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v82 = fla((fp as u64).wrapping_add(14856), 12);
		{ let i = words2(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14856)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v84 = (v72 as u64);
		v85 = v84.wrapping_mul(28u64);
		v88 = (((v3.wrapping_add(v85).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v90 = clt_r(v71, splat(v88 as u32));
		v91 = any(&v90);
		v92 = bic_r(v1, v90);
		v93 = any(&v92);
		if v93 {
			'b18: {
				if v91 {
					v97 = add_r(splat(v72.wrapping_mul(v34).wrapping_mul(v32) as u32), v71);
					cpy(at(0u64.wrapping_add((v5 as u64)), v97, 12), at((fp as u64).wrapping_add(14848), iota(0), 12), &v90, 12);
					break 'b18;
				} else {
					break 'b18;
				}
			}
			'b24: {
				v106 = clt_r(v71, splat(v34.wrapping_mul(v36) as u32));
				v107 = any(&v106);
				if v107 {
					v110 = v72.wrapping_mul(v34).wrapping_mul(v36);
					{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v106.0[r]); } }
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b30: {
				v119 = clt_r(v71, splat(v38 as u32));
				v120 = any(&v119);
				if v120 {
					v122 = v72.wrapping_mul(v38);
					{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v122 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v119.0[r]); } }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			v131 = ceq_r(v71, splat(0u32 as u32));
			v132 = any(&v131);
			if v132 {
				'b40: {
					if ((v40 != 0u32)) {
						v141 = v76;
						break 'b40;
					} else {
						v139 = v4.wrapping_add(v84.wrapping_mul(12u64));
						v141 = splat64(v139 as u64);
						break 'b40;
					}
				}
				v145 = v6.wrapping_add((((v72.wrapping_mul(v34) as u64)).wrapping_mul(12u64)));
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 7] as *const u8, (v145 as u64) as *mut u8, 12); }
				v148 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 7] as *const u8, (v148 as u64) as *mut u8, 12); }
				(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				v153 = fla((fp as u64).wrapping_add(16128), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v155 = fla((fp as u64).wrapping_add(16132), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v157 = fla((fp as u64).wrapping_add(16136), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v159 = fla((fp as u64).wrapping_add(16140), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v161 = fla((fp as u64).wrapping_add(16144), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v163 = fla((fp as u64).wrapping_add(16148), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v165 = fla((fp as u64).wrapping_add(16152), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v167 = v10.wrapping_add(v85);
				{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v131) & 7] as *const u8, (v167 as u64) as *mut u8, 28); }
				if ((v72 == 0u32)) {
					v171 = v12.wrapping_add(0u64);
					(((v171 as u64)) as *mut u32).write_unaligned(1u32);
					(((v171.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
					(((v171.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
					(((v171.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(1u32);
					if ((v30 == 0u32)) {
						v182 = v13.wrapping_add(0u64);
						(((v182 as u64)) as *mut u32).write_unaligned(0u32);
						(((v182.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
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
		} else {
			'b19: {
				v266 = v72.wrapping_mul(v34);
				v268 = add_r(splat(v266.wrapping_mul(v32) as u32), v71);
				cpy(at(0u64.wrapping_add((v5 as u64)), v268, 12), at((fp as u64).wrapping_add(14848), iota(0), 12), &v1, 12);
				v275 = clt_r(v71, splat(v34.wrapping_mul(v36) as u32));
				v276 = any(&v275);
				if v276 {
					v188 = v266.wrapping_mul(v36);
					{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v188 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v275.0[r]); } }
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b25: {
				v197 = clt_r(v71, splat(v38 as u32));
				v198 = any(&v197);
				if v198 {
					v200 = v72.wrapping_mul(v38);
					{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v200 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v197.0[r]); } }
					break 'b25;
				} else {
					break 'b25;
				}
			}
			v209 = ceq_r(v71, splat(0u32 as u32));
			v210 = any(&v209);
			if v210 {
				'b35: {
					if ((v40 != 0u32)) {
						v219 = v76;
						break 'b35;
					} else {
						v217 = v4.wrapping_add(v84.wrapping_mul(12u64));
						v219 = splat64(v217 as u64);
						break 'b35;
					}
				}
				v222 = v6.wrapping_add((((v266 as u64)).wrapping_mul(12u64)));
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 7] as *const u8, (v222 as u64) as *mut u8, 12); }
				v225 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 7] as *const u8, (v225 as u64) as *mut u8, 12); }
				(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = fla((fp as u64).wrapping_add(16128), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v232 = fla((fp as u64).wrapping_add(16132), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v234 = fla((fp as u64).wrapping_add(16136), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v236 = fla((fp as u64).wrapping_add(16140), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v238 = fla((fp as u64).wrapping_add(16144), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v240 = fla((fp as u64).wrapping_add(16148), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v242 = fla((fp as u64).wrapping_add(16152), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v244 = v10.wrapping_add(v85);
				{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v209) & 7] as *const u8, (v244 as u64) as *mut u8, 28); }
				if ((v72 == 0u32)) {
					v248 = v12.wrapping_add(0u64);
					(((v248 as u64)) as *mut u32).write_unaligned(1u32);
					(((v248.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
					(((v248.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
					(((v248.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(1u32);
					if ((v30 == 0u32)) {
						v259 = v13.wrapping_add(0u64);
						(((v259 as u64)) as *mut u32).write_unaligned(0u32);
						(((v259.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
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
	}
}

