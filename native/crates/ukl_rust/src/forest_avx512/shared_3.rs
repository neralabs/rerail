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
pub(super) unsafe fn i2de449d9f8c8ed90(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u32;
	let mut v38: R<1>;
	let mut v39: u64;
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
	let mut v194: u64;
	let mut v195: i32;
	let mut v196: bool;
	let mut v203: R<1>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v216: u64;
	let mut v219: u16;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: u32;
	let mut v234: u32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v225: i32;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v569: u32;
	let mut v258: R<1>;
	let mut v256: R<1>;
	let mut v575: u32;
	let mut v259: f32;
	let mut v260: i16;
	let mut v261: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v530: R<1>;
	let mut v531: u32;
	let mut v532: u32;
	let mut v533: u32;
	let mut v537: R<1>;
	let mut v524: u32;
	let mut v577: u32;
	let mut v580: u32;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v526: u16;
	let mut v587: u32;
	let mut v585: u32;
	let mut v581: u32;
	let mut v318: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v548: R<2>;
	let mut v551: u32;
	let mut v552: R<1>;
	let mut v545: u32;
	let mut v588: u32;
	let mut v590: bool;
	let mut v289: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v359: bool;
	let mut v559: bool;
	let mut v598: bool;
	let mut v593: u32;
	let mut v595: u32;
	let mut v596: bool;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v599: bool;
	let mut v324: u32;
	let mut v342: R<2>;
	let mut v346: R<2>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v381: R<1>;
	let mut v611: u64;
	let mut v402: R<1>;
	let mut v383: R<1>;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v454: R<2>;
	let mut v468: R<2>;
	let mut v471: R<2>;
	let mut v474: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v622: u32;
	let mut v392: u32;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v424: R<1>;
	let mut v427: R<2>;
	let mut v428: R<1>;
	let mut v431: R<2>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v625: i16;
	let mut v626: u32;
	let mut v627: u32;
	let mut v643: u32;
	let mut v644: u32;
	let mut v409: u32;
	let mut v434: u32;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v629: i32;
	let mut v634: R<1>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v638: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v645: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v922: u64;
	let mut v436: u64;
	let mut v437: R<2>;
	let mut v439: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v868: bool;
	let mut v928: u32;
	let mut v926: u32;
	let mut v444: u32;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v675: R<2>;
	let mut v677: R<1>;
	let mut v678: R<2>;
	let mut v681: R<2>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<2>;
	let mut v693: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<2>;
	let mut v703: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v656: u32;
	let mut v658: R<1>;
	let mut v659: u32;
	let mut v660: u32;
	let mut v661: u32;
	let mut v665: R<1>;
	let mut v666: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v748: u32;
	let mut v749: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v755: R<2>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v761: R<1>;
	let mut v762: R<2>;
	let mut v763: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v882: R<1>;
	let mut v883: R<2>;
	let mut v871: u32;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v939: R<1>;
	let mut v941: R<1>;
	let mut v943: R<1>;
	let mut v945: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v729: bool;
	let mut v785: R<2>;
	let mut v775: u32;
	let mut v776: u32;
	let mut v779: i16;
	let mut v891: R<1>;
	let mut v896: bool;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v735: R<2>;
	let mut v736: R<1>;
	let mut v737: R<2>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v745: R<1>;
	let mut v794: bool;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: bool;
	let mut v797: R<2>;
	let mut v904: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v911: R<1>;
	let mut v809: R<2>;
	let mut v814: bool;
	let mut v822: R<1>;
	let mut v825: R<2>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: u32;
	let mut v831: R<1>;
	let mut v834: R<1>;
	let mut v839: R<2>;
	let mut v840: R<1>;
	let mut v843: R<2>;
	let mut v848: R<2>;
	let mut v850: R<1>;
	let mut v853: R<2>;
	let mut v854: R<1>;
	let mut v858: R<1>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as u64);
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u32).read_unaligned();
		v38 = R([vdupq_n_u32(0); 1]);
		v39 = (cx.tg as u64).wrapping_add(32);
		v61 = (((v9 as u64)) as *const u32).read_unaligned();
		v63 = (((v9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v9.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v9.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v9.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v9.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v75 = (((v9.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v30 != 0)) {
			v78 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v82 = (((v30.wrapping_add((((v31 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v78 >= v82)) {
				return;
			} else {
				v87 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v92 = (((v30.wrapping_add((((v31.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v87 >= v92)) {
					return;
				} else {
					v96 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v101 = (((v30.wrapping_add((((v31.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
			v114 = v10.wrapping_add(v113);
			v115 = v13.wrapping_add(v113);
			v116 = (((v115 as u64)) as *const u32).read_unaligned();
			v118 = (((v116 as u16)) as u32);
			if ((v118 != 0u32)) {
				v122 = (((v115.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v122 != 0u32)) {
					v128 = ceq_r(v108, splat(0u32 as u32));
					v129 = any(&v128);
					if v129 {
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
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
				(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v156 = (((v114.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v158 = (((v114.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v159 = v106.wrapping_mul(v71);
				v163 = v14.wrapping_add((((v159.wrapping_mul(v67) as u64)).wrapping_mul(32u64)));
				v164 = (v159 as u64);
				v166 = v16.wrapping_add(v164.wrapping_mul(4u64));
				v168 = v21.wrapping_add(v164.wrapping_mul(8u64));
				v169 = v22.wrapping_add(v164);
				v173 = v23.wrapping_add((((v106.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v174 = v164.wrapping_mul(2u64);
				v175 = v24.wrapping_add(v174);
				v176 = v25.wrapping_add(v174);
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
					v203 = { let b = bits(&v179); let x = (v147 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					(((v39.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words1(v203)[last(&v179)] as u32));
					v206 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v179, 8);
					{ let i = words1(iota(0)); stj_u32(v179, v203, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v209 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v179, splat(v147 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v216 = v20.wrapping_add((((v63.wrapping_add(v106).wrapping_mul(v65).wrapping_add(v118) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v179) & 15] as *const u8, (v216 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v191 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v194 = v17.wrapping_add((((v191 as u64)).wrapping_mul(40u64)));
				v195 = (v146 as i32);
				v196 = ((0i64 as i32) < v195);
				if v196 {
					(v219, v220, v221, v222, v223, v224) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v225 = (v219 as i32);
							v228 = and_r(add_r(splat(v225 as u32), v108), splat(0xffff));
							v229 = v228;
							v231 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v229.0[r]), vreinterpretq_s32_u32(splat(v195 as u32).0[r]))));
							v232 = any(&v231);
							if v232 {
								'b45: {
									if v132 {
										v258 = splat(1u32 as u32);
										break 'b45;
									} else {
										v256 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v166 as u64))) as *const u32, v228.0[r], v231.0[r])));
										v258 = v256;
										break 'b45;
									}
								}
								'b61: {
									v259 = f32::from_bits(2139095040u32 as u32);
									v260 = ((-1i64 as i32) as i16);
									v261 = fla((fp as u64).wrapping_add(31232), 12);
									zrob((fp as u64).wrapping_add(31232), &v231, 12);
									zro(at((fp as u64).wrapping_add(31232), iota(0), 12), &v231, 8);
									{ let i = words1(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v265 = fla((fp as u64).wrapping_add(31236), 12);
									{ let i = words1(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31236)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v267 = fla((fp as u64).wrapping_add(31240), 12);
									{ let i = words1(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31240)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v269 = fla((fp as u64).wrapping_add(31744), 12);
									zrob((fp as u64).wrapping_add(31744), &v231, 12);
									zro(at((fp as u64).wrapping_add(31744), iota(0), 12), &v231, 8);
									{ let i = words1(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31744)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v273 = fla((fp as u64).wrapping_add(31748), 12);
									{ let i = words1(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31748)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v275 = fla((fp as u64).wrapping_add(31752), 12);
									{ let i = words1(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31752)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v278 = cne_r(v258, splat(0u32 as u32));
									v279 = and_r(v231, v278);
									v280 = any(&v279);
									if v280 {
										'b70: {
											if v280 {
												v318 = (v156 as u32);
												if ((0u32 < v318)) {
													(v289, v290, v291) = (0u32, splat(v259.to_bits()), splat((-1i64 as i32) as u32));
													'l76: loop {
														v296 = add64(splat64(v163 as u64), mul64(sx64(mul_r(v229, splat(((v156 as i32)) as u32))), splat64(32u64 as u64)));
														v299 = add64(v296, splat64((((v289 as u64)).wrapping_mul(32u64)) as u64));
														v301 = lda_i16(add64(v299, splat64(6u64 as u64)), v279);
														v304 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v301.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v305 = and_r(v279, v304);
														v306 = bic_r(v279, v305);
														v307 = lda_u32(v299, v306);
														v309 = ({ let w0 = words1(v307); let w1 = words1(v290); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v310 = and_r(v306, v309);
														v311 = bsl_r(v310, v307, v290);
														v313 = bsl_r(v310, splat(((v289 as i32)) as u32), v291);
														if v280 {
															v324 = v289.wrapping_add(1u32);
															if v280 {
																if ((v324 < v318)) {
																	(v289, v290, v291) = (v324, v311, v313);
																	continue 'l76;
																} else {
																	(v315, v316) = (v313, v311);
																	break 'b70;
																}
															} else {
																(v315, v316) = (v313, v311);
																break 'b70;
															}
														} else {
															(v315, v316) = (v313, v311);
															break 'b70;
														}
													}
												} else {
													(v315, v316) = (splat((-1i64 as i32) as u32), splat(v259.to_bits()));
													break 'b70;
												}
											} else {
												(v315, v316) = (splat((-1i64 as i32) as u32), splat(v259.to_bits()));
												break 'b70;
											}
										}
										if v280 {
											v333 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v315.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v334 = and_r(v279, v333);
											v335 = any(&v334);
											if v335 {
												v342 = add64(splat64(v163 as u64), mul64(sx64(mul_r(v229, splat(((v156 as i32)) as u32))), splat64(32u64 as u64)));
												v346 = add64(v342, mul64(cat_w(v315, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
												v348 = lda_i16(add64(v346, splat64(4u64 as u64)), v334);
												v349 = bsl_r(v334, v348, splat(v260 as i32 as u32));
												v351 = lda_i16(add64(v346, splat64(6u64 as u64)), v334);
												v352 = bsl_r(v334, v351, splat(v260 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(31232), iota(0), 12), l64(add64(v346, splat64(8u64 as u64))), &v334, 12);
												cpy(at((fp as u64).wrapping_add(31744), iota(0), 12), l64(add64(v346, splat64(20u64 as u64))), &v334, 12);
												(v284, v285, v286, v287) = (v315, v349, v316, v352);
												break 'b61;
											} else {
												(v284, v285, v286, v287) = (v315, splat(v260 as i32 as u32), v316, splat(v260 as i32 as u32));
												break 'b61;
											}
										} else {
											(v284, v285, v286, v287) = (v315, splat(v260 as i32 as u32), v316, splat(v260 as i32 as u32));
											break 'b61;
										}
									} else {
										(v284, v285, v286, v287) = (splat((-1i64 as i32) as u32), splat(v260 as i32 as u32), splat(v259.to_bits()), splat(v260 as i32 as u32));
										break 'b61;
									}
								}
								if v232 {
									'b88: {
										v359 = (v75 != 0u32);
										if v359 {
											v363 = bsl_r(v231, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v284.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v359 { u32::MAX } else { 0 }));
											v366 = v363;
											break 'b88;
										} else {
											v366 = splat(if v359 { u32::MAX } else { 0 });
											break 'b88;
										}
									}
									'b103: {
										v367 = v366;
										v368 = and_r(v231, v367);
										v372 = lda_u32(add64(splat64(v12 as u64), mul64(sx64(v285), splat64(4u64 as u64))), v368);
										v375 = and_r(v366, ceq_r(v372, splat(2u32 as u32)));
										v376 = and_r(v231, v375);
										v377 = any(&v376);
										if v377 {
											'b107: {
												if v377 {
													if ((0u32 < v69)) {
														(v383, v384, v385, v386) = (v376, 0u32, splat(0u32 as u32), v38);
														'l112: loop {
															v392 = (((base_on(&v383, (v11.wrapping_add((((v106.wrapping_mul(v69).wrapping_add(v384) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v395 = ceq_r(splat(v392 as u32), v284);
															v396 = and_r(v383, v395);
															v397 = bsl_r(v396, splat(v384 as u32), v385);
															v398 = orr_r(v386, v396);
															v399 = bic_r(v383, v398);
															v400 = any(&v399);
															if v400 {
																v409 = v384.wrapping_add(1u32);
																if v400 {
																	if ((v409 < v69)) {
																		(v383, v384, v385, v386) = (v399, v409, v397, v398);
																		continue 'l112;
																	} else {
																		v402 = v397;
																		break 'b107;
																	}
																} else {
																	v402 = v397;
																	break 'b107;
																}
															} else {
																v402 = v397;
																break 'b107;
															}
														}
													} else {
														v402 = splat(0u32 as u32);
														break 'b107;
													}
												} else {
													v402 = splat(0u32 as u32);
													break 'b107;
												}
											}
											if v377 {
												v418 = { let b = bits(&v376); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v419 = bsl_r(v376, v418, splat(4294967295u32 as u32));
												v424 = mul_r(add_r(mul_r(add_r(splat(v159 as u32), v228), splat(v69 as u32)), v402), splat(16u32 as u32));
												v427 = add64(splat64(v15 as u64), mul64(cat_w(v424, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v428 = mul_r(v419, splat(16u32 as u32));
												v431 = add64(splat64(v18 as u64), mul64(cat_w(v428, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												if v377 {
													v434 = 0u32;
													'l132: loop {
														v436 = ((v434 as u64)).wrapping_mul(4u64);
														v437 = add64(v431, splat64(v436 as u64));
														v439 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v15 as u64)).wrapping_add((v436 as u64))) as *const u32, v424.0[r], v376.0[r])));
														{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v439, v428, v376); for r in 0..1 { scatter_u32((0u64.wrapping_add((v18 as u64)).wrapping_add((v436 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
														if v377 {
															v444 = v434.wrapping_add(1u32);
															if v377 {
																if ((v444 < 16u32)) {
																	v434 = v444;
																	continue 'l132;
																} else {
																	v381 = v419;
																	break 'b103;
																}
															} else {
																v381 = v419;
																break 'b103;
															}
														} else {
															v381 = v419;
															break 'b103;
														}
													}
												} else {
													v381 = v419;
													break 'b103;
												}
											} else {
												v381 = splat(4294967295u32 as u32);
												break 'b103;
											}
										} else {
											v381 = splat(4294967295u32 as u32);
											break 'b103;
										}
									}
									if v232 {
										v454 = add64(splat64(v194 as u64), mul64(cat_w(v228, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										{ let i = words1(v228); stj_u32(v231, v286, |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v228); stj_u16(v231, v285, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v228); stj_u16(v231, v287, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										cpy(at(0u64.wrapping_add((v194 as u64)).wrapping_add(8u64), v228, 40), at((fp as u64).wrapping_add(31232), iota(0), 12), &v231, 12);
										cpy(at(0u64.wrapping_add((v194 as u64)).wrapping_add(20u64), v228, 40), at((fp as u64).wrapping_add(31744), iota(0), 12), &v231, 12);
										{ let i = words1(v228); stj_u32(v231, v258, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v228); stj_u32(v231, v381, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										v468 = fla((fp as u64).wrapping_add(34048), 4);
										zrob((fp as u64).wrapping_add(34048), &v231, 4);
										{ let i = words1(iota(0)); stj_u16(v231, splat(v260 as i32 as u32), |j| (((fp as u64).wrapping_add(34048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v471 = fla((fp as u64).wrapping_add(34050), 4);
										{ let i = words1(iota(0)); stj_u16(v231, splat(v260 as i32 as u32), |j| (((fp as u64).wrapping_add(34050)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v474 = add_r(splat(v191 as u32), v228);
										cpy(at(0u64.wrapping_add((v19 as u64)), v474, 4), at((fp as u64).wrapping_add(34048), iota(0), 4), &v231, 4);
										v480 = ceq_r(v285, splat((-1i64 as i32) as u32));
										v481 = v480;
										v482 = bic_r(v231, v481);
										v483 = ld_u32(((fp as u64).wrapping_add(31232)) as *const u8, iota(0), 12);
										v484 = ceq_r(v483, splat((0i64 as i32) as u32));
										v485 = v484;
										v486 = bic_r(v482, v485);
										v487 = ld_u32(((fp as u64).wrapping_add(31236)) as *const u8, iota(0), 12);
										v489 = orr_r(v484, ceq_r(v487, splat((0i64 as i32) as u32)));
										v490 = v489;
										v491 = and_r(v482, v490);
										v492 = ld_u32(((fp as u64).wrapping_add(31744)) as *const u8, iota(0), 12);
										v493 = ceq_r(v492, splat((0i64 as i32) as u32));
										v494 = v493;
										v495 = bic_r(v491, v494);
										v496 = ld_u32(((fp as u64).wrapping_add(31748)) as *const u8, iota(0), 12);
										v500 = orr_r(v480, and_r(v489, orr_r(v493, ceq_r(v496, splat((0i64 as i32) as u32)))));
										v501 = bsl_r(v231, v500, splat(if false { u32::MAX } else { 0 }));
										if ((v225 == (0i64 as i32))) {
											v505 = bsl_r(v231, v258, v220);
											v506 = bsl_r(v231, v500, v221);
											v508 = ceq_r(v501, R([vdupq_n_u32(0); 1]));
											v509 = and_r(v231, v508);
											v510 = any(&v509);
											if v510 {
												v513 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v514 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v515 = { let w0 = words1(v513); let w1 = words1(v514); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v517 = bsl_r(v509, v515, v222);
												v518 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v519 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v521 = bsl_r(v509, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v518.0[r]), vreinterpretq_s32_u32(v519.0[r])))), v223);
												(v245, v246, v247, v248, v249) = (v501, v505, v506, v517, v521);
												break 'b42;
											} else {
												(v245, v246, v247, v248, v249) = (v501, v505, v506, v222, v223);
												break 'b42;
											}
										} else {
											(v245, v246, v247, v248, v249) = (v501, v220, v221, v222, v223);
											break 'b42;
										}
									} else {
										(v245, v246, v247, v248, v249) = (splat(if false { u32::MAX } else { 0 }), v220, v221, v222, v223);
										break 'b42;
									}
								} else {
									(v245, v246, v247, v248, v249) = (splat(if false { u32::MAX } else { 0 }), v220, v221, v222, v223);
									break 'b42;
								}
							} else {
								(v245, v246, v247, v248, v249) = (splat(if false { u32::MAX } else { 0 }), v220, v221, v222, v223);
								break 'b42;
							}
						}
						'b55: {
							if ((v73 != 0u32)) {
								'b64: {
									v530 = v245;
									v531 = bits(&v530) as u32;
									v532 = (v531.count_ones() as u32);
									v533 = bits(&v530) as u32;
									v537 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v533 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
									if v232 {
										'b73: {
											v540 = and_r(v231, v530);
											v541 = bic_r(v231, v530);
											v542 = any(&v540);
											if v542 {
												v548 = add64(splat64(v169 as u64), cat_w(v228, R([vdupq_n_u32(0); 1])));
												{ let i = words1(v228); stj_u8(v540, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v551 = v224.wrapping_add(0u32);
												v552 = add_r(splat(v551 as u32), v537);
												{ let i = words1(v552); stj_u16(v540, v228, |j| ((0u64.wrapping_add((v29 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v559 = any(&v541);
										if v559 {
											{ let i = words1(v228); stj_u8(v541, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b64;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								}
								v545 = v224.wrapping_add(v532);
								v524 = v545;
								break 'b55;
							} else {
								v524 = v224;
								break 'b55;
							}
						}
						v526 = (v225.wrapping_add((16i64 as i32)) as u16);
						if ((((v526 as i32)) < v195)) {
							(v219, v220, v221, v222, v223, v224) = (v526, v246, v247, v248, v249, v524);
							continue 'l34;
						} else {
							(v234, v235, v236, v237, v238) = (v524, v247, v246, v248, v249);
							break 'b35;
						}
					}
				} else {
					(v234, v235, v236, v237, v238) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v73 == 0u32)) {
				return;
			} else {
				'b48: {
					v569 = v147.wrapping_sub(v234);
					if ((v569 == 0u32)) {
						v575 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v569 > v234)) {
								v577 = v569.wrapping_sub(v234);
								v580 = v577;
								break 'b58;
							} else {
								v580 = 0u32;
								break 'b58;
							}
						}
						v581 = v147.wrapping_add(v580);
						v575 = v581;
						break 'b48;
					}
				}
				'b67: {
					if v132 {
						v587 = 0u32;
						break 'b67;
					} else {
						v585 = (((v115.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v587 = v585;
						break 'b67;
					}
				}
				'b83: {
					v588 = v587.wrapping_add(v147);
					v590 = (v575 > ((v158 as u32)));
					if v590 {
						v598 = v590;
						break 'b83;
					} else {
						v593 = v588.wrapping_add(v575);
						v595 = (((v114.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v596 = (v593 > v595);
						v598 = v596;
						break 'b83;
					}
				}
				v599 = v598;
				if v599 {
					if v180 {
						(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b104: {
						if v180 {
							v611 = v173.wrapping_add(0u64);
							(((v173.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v611 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b119: {
						if ((v569 > 0u32)) {
							'b127: {
								if v196 {
									(v625, v626, v627) = ((0i64 as i16), 0u32, 0u32);
									'l126: loop {
										'b144: {
											v629 = (((v625 as u16)) as i32);
											v634 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v629 as u32), v108), splat(0xffff)).0[r])))))), splat(0xffff));
											v635 = cat_w(v634, R([vdupq_n_u32(0); 1]));
											v637 = add64(splat64(v168 as u64), mul64(v635, splat64(8u64 as u64)));
											v638 = v634;
											v640 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v638.0[r]), vreinterpretq_s32_u32(splat(v195 as u32).0[r]))));
											v641 = any(&v640);
											if v641 {
												if ((v629 == (0i64 as i32))) {
													'b163: {
														v668 = bsl_r(v640, v235, splat(if true { u32::MAX } else { 0 }));
														v669 = v668;
														v670 = and_r(v640, v669);
														v671 = bic_r(v640, v669);
														v672 = any(&v670);
														if v672 {
															{ let i = words1(v634); stj_u32(v670, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v634); stj_u32(v670, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b163;
														} else {
															break 'b163;
														}
													}
													v720 = bsl_r(v671, v236, splat((0i64 as i32) as u32));
													v721 = bsl_r(v671, v237, splat(0u32 as u32));
													v722 = bsl_r(v671, v238, splat(if false { u32::MAX } else { 0 }));
													(v652, v653, v654, v655) = (v721, v668, v722, v720);
													break 'b144;
												} else {
													'b164: {
														v675 = add64(splat64(v194 as u64), mul64(v635, splat64(40u64 as u64)));
														v677 = ld_i16((0u64.wrapping_add((v194 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v640, v634), 40);
														v678 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), at(0u64.wrapping_add((v194 as u64)).wrapping_add(8u64), v634, 40), &v640, 12);
														v681 = fla((fp as u64).wrapping_add(33536), 12);
														cpy(at((fp as u64).wrapping_add(33536), iota(0), 12), at(0u64.wrapping_add((v194 as u64)).wrapping_add(20u64), v634, 40), &v640, 12);
														v685 = ceq_r(v677, splat((-1i64 as i32) as u32));
														v686 = v685;
														v687 = bic_r(v640, v686);
														v688 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v689 = ceq_r(v688, splat((0i64 as i32) as u32));
														v690 = v689;
														v691 = bic_r(v687, v690);
														v692 = fla((fp as u64).wrapping_add(33028), 12);
														v693 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v695 = orr_r(v689, ceq_r(v693, splat((0i64 as i32) as u32)));
														v696 = v695;
														v697 = and_r(v687, v696);
														v698 = ld_u32(((fp as u64).wrapping_add(33536)) as *const u8, iota(0), 12);
														v699 = ceq_r(v698, splat((0i64 as i32) as u32));
														v700 = v699;
														v701 = bic_r(v697, v700);
														v702 = fla((fp as u64).wrapping_add(33540), 12);
														v703 = ld_u32(((fp as u64).wrapping_add(33540)) as *const u8, iota(0), 12);
														v708 = bsl_r(v640, orr_r(v685, and_r(v695, orr_r(v699, ceq_r(v703, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v709 = v708;
														v710 = and_r(v640, v709);
														v711 = bic_r(v640, v709);
														v712 = any(&v710);
														if v712 {
															{ let i = words1(v634); stj_u32(v710, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v634); stj_u32(v710, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b164;
														} else {
															break 'b164;
														}
													}
													v729 = any(&v711);
													if v729 {
														v732 = ld_u32((0u64.wrapping_add((v194 as u64)).wrapping_add(32u64)) as *const u8, ix_on(v711, v634), 40);
														v734 = bsl_r(v711, v732, splat((0i64 as i32) as u32));
														v735 = fla((fp as u64).wrapping_add(33032), 12);
														v736 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v737 = fla((fp as u64).wrapping_add(33544), 12);
														v738 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v739 = { let w0 = words1(v736); let w1 = words1(v738); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v741 = bsl_r(v711, v739, splat(0u32 as u32));
														v742 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v743 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v745 = bsl_r(v711, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v742.0[r]), vreinterpretq_s32_u32(v743.0[r])))), splat(if false { u32::MAX } else { 0 }));
														(v652, v653, v654, v655) = (v741, v708, v745, v734);
														break 'b144;
													} else {
														(v652, v653, v654, v655) = (splat(0u32 as u32), v708, splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
														break 'b144;
													}
												}
											} else {
												(v652, v653, v654, v655) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
												break 'b144;
											}
										}
										'b167: {
											v656 = { let mut _a = v652.0[0]; for _r in 1..1 { _a = vaddq_u32(_a, v652.0[_r]); } vaddvq_u32(_a) };
											v658 = ceq_r(v653, R([vdupq_n_u32(0); 1]));
											v659 = bits(&v658) as u32;
											v660 = (v659.count_ones() as u32);
											v661 = bits(&v658) as u32;
											v665 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v661 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v666 = any(&v658);
											if v666 {
												'b173: {
													v748 = v626.wrapping_add(0u32);
													v749 = add_r(splat(v748 as u32), v665);
													v751 = clt_r(v749, splat(v234 as u32));
													v752 = and_r(v658, v751);
													v753 = bic_r(v658, v751);
													v755 = mul64(cat_w(v749, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
													v757 = ld_u16(base_on(&v752, 0u64.wrapping_add((v29 as u64))), ix_on(v752, v749), 2);
													v758 = v757;
													v761 = bsl_r(v753, add_r(splat(v147 as u32), sub_r(v749, splat(v234 as u32))), v758);
													v762 = add64(splat64(v175 as u64), v755);
													v763 = and_r(v761, splat(0xffff));
													{ let i = words1(v749); stj_u16(v658, v763, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words1(v749); stj_u16(v658, v634, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v767 = add_r(splat(1u32 as u32), v749);
													v769 = clt_r(v767, splat(255u32 as u32));
													v770 = and_r(v658, v769);
													v771 = bic_r(v658, v769);
													v772 = any(&v770);
													if v772 {
														v785 = add64(splat64(v169 as u64), cat_w(v761, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v761); stj_u8(v770, and_r(v767, splat(0xff)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words1(v767); stj_u16(v770, v763, |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b173;
													} else {
														break 'b173;
													}
												}
												'b182: {
													v794 = any(&v771);
													if v794 {
														v797 = add64(splat64(v169 as u64), cat_w(v761, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v761); stj_u8(v771, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b182;
													} else {
														break 'b182;
													}
												}
												'b187: {
													v803 = ceq_r(v654, R([vdupq_n_u32(0); 1]));
													v804 = and_r(v658, v803);
													v805 = bic_r(v658, v803);
													v806 = any(&v804);
													if v806 {
														{ let i = words1(v634); stj_u32(v804, v638, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v809 = add64(v637, splat64(4u64 as u64));
														{ let i = words1(v634); stj_u32(v804, v761, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b187;
													} else {
														break 'b187;
													}
												}
												'b190: {
													v814 = any(&v805);
													if v814 {
														{ let i = words1(v634); stj_u32(v805, v761, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words1(v634); stj_u32(v805, v638, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												v822 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v658, v634), 8);
												v825 = add64(splat64(v166 as u64), mul64(sx64(v822), splat64(4u64 as u64)));
												v826 = v655;
												v828 = ceq_r(v826, splat(0u32 as u32));
												v829 = bic_r(v658, v828);
												v830 = ((-1i64 as i32) as u32);
												v831 = R(core::array::from_fn::<_, 1, _>(|r| vclzq_u32(v826.0[r])));
												v834 = bsl_r(v829, sub_r(splat(31u32 as u32), v831), splat(v830 as u32));
												sta_u32(v825, v658, add_r(v826, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v834.0[r], vdupq_n_u32(31))))))));
												v839 = add64(v637, splat64(4u64 as u64));
												v840 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v658, v634), 8);
												v843 = add64(splat64(v166 as u64), mul64(sx64(v840), splat64(4u64 as u64)));
												sta_u32(v843, v658, add_r(v826, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v834.0[r], vdupq_n_u32(31))))))));
												v848 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v658, 4);
												v850 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v658, v634), 8);
												{ let i = words1(iota(0)); stj_u16(v658, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v850.0[r])))))), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v853 = fla((fp as u64).wrapping_add(35586), 4);
												v854 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v658, v634), 8);
												{ let i = words1(iota(0)); stj_u16(v658, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v854.0[r])))))), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v858 = add_r(splat(v191 as u32), v634);
												cpy(at(0u64.wrapping_add((v19 as u64)), v858, 4), at((fp as u64).wrapping_add(35584), iota(0), 4), &v658, 4);
												break 'b167;
											} else {
												break 'b167;
											}
										}
										v775 = v627.wrapping_add(v656);
										v776 = v626.wrapping_add(v660);
										v779 = (((v629.wrapping_add((16i64 as i32)) as u16)) as i16);
										if ((((((v779 as u16)) as i32)) < v195)) {
											(v625, v626, v627) = (v779, v776, v775);
											continue 'l126;
										} else {
											(v643, v644) = (v776, v775);
											break 'b127;
										}
									}
								} else {
									(v643, v644) = (0u32, 0u32);
									break 'b127;
								}
							}
							v645 = add_r(splat(v643 as u32), v177);
							(v866, v867) = (v8, v645);
							'l135: loop {
								'b158: {
									v868 = any(&v866);
									if v868 {
										v874 = clt_r(v867, splat(v234 as u32));
										v875 = and_r(v866, v874);
										v876 = any(&v875);
										if v876 {
											v882 = ld_u16((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v875, v867), 2);
											v883 = cat_w(v882, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v882); stj_u8(v875, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(0u32 as u32), v882, v875); for r in 0..1 { scatter_u32((0u64.wrapping_add((v166 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
											if v876 {
												v891 = add_r(v867, splat(16u32 as u32));
												(v866, v867) = (v875, v891);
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
								v871 = 255u32.min(v575.checked_div(2u32).unwrap_or(0));
								(v894, v895) = (v8, v645);
								'l170: loop {
									v896 = any(&v894);
									if v896 {
										v899 = clt_r(v895, splat(v871 as u32));
										v900 = and_r(v894, v899);
										v901 = any(&v900);
										if v901 {
											v904 = add_r(v895, splat(1u32 as u32));
											{ let i = words1(v904); stj_u16(v900, splat(0u16 as u32), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v901 {
												v911 = add_r(v895, splat(16u32 as u32));
												(v894, v895) = (v900, v911);
												continue 'l170;
											} else {
												v622 = v644;
												break 'b119;
											}
										} else {
											v622 = v644;
											break 'b119;
										}
									} else {
										v622 = v644;
										break 'b119;
									}
								}
							}
						} else {
							v622 = 0u32;
							break 'b119;
						}
					}
					if v180 {
						'b147: {
							(((v115.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v147);
							(((v115.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v575);
							(((v115.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v622);
							(((v115.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v191);
							v922 = v115.wrapping_add(12u64);
							if v132 {
								v928 = 0u32;
								break 'b147;
							} else {
								v926 = (((v922 as u64)) as *const u32).read_unaligned();
								v928 = v926;
								break 'b147;
							}
						}
						(((v922 as u64)) as *mut u32).write_unaligned(v928.wrapping_add(v147));
						(((v115 as u64)) as *mut u32).write_unaligned(v118.wrapping_add(1u32));
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v569);
						if ((v575 > 0u32)) {
							{ let b = bits(&v179); let xs = words1(splat(1u32 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r | x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words1(splat(v575 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words1(splat(v147 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words1(splat(v569 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fece97d5ed5f6e2(cx: Cx, k: R<1>) {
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

/// `categoricalBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3207181bb4819614(cx: Cx) {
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
	let mut v48: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	v47 = bic_r(v1, v46);
	v48 = any(&v47);
	if v48 {
		v51 = mul64(cat_w(v44, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v53 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v47.0[r])));
		v54 = add64(splat64(v5 as u64), v51);
		v56 = clt_r(v53, splat(v13 as u32));
		v57 = bic_r(v47, v56);
		v58 = bsl_r(v57, splat(v13 as u32), v53);
		v62 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v58.0[r], v47.0[r])));
		{ let v: R<1> = v62; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v47.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `categoricalBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i373e26b8023ac1b0(cx: Cx, k: R<1>) {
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
		v54 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v48.0[r])));
		v55 = add64(splat64(v5 as u64), v52);
		v57 = clt_r(v54, splat(v13 as u32));
		v58 = bic_r(v48, v57);
		v59 = bsl_r(v58, splat(v13 as u32), v54);
		v63 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v59.0[r], v48.0[r])));
		{ let v: R<1> = v63; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v48.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a2c879310188ef6(cx: Cx, st: *mut u8) -> u32 {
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
					{ let a = [(v79.wrapping_add(0u64) as u64); 16]; let xs = words1(v95); let ys = [0; 16]; let b = bits(&v99); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v138 = cne_r(v96, splat((0i64 as i32) as u32));
				v139 = any(&v138);
				if v139 {
					{ let a = [(v79.wrapping_add(4u64) as u64); 16]; let xs = words1(v96); let ys = [0; 16]; let b = bits(&v138); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v146 = cne_r(v97, splat((0i64 as i32) as u32));
				v147 = any(&v146);
				if v147 {
					{ let a = [(v79.wrapping_add(8u64) as u64); 16]; let xs = words1(v97); let ys = [0; 16]; let b = bits(&v146); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(96) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `copyContinuationBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3de559991ef2c53f(cx: Cx, k: R<1>) {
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

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i494805a10920140c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v20: R<1>;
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
	let mut v41: R<1>;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v93: u32;
	let mut v98: u32;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v354: R<1>;
	let mut v358: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v374: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v593: u32;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v383: R<2>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v390: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v391: bool;
	let mut v596: u32;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v406: bool;
	let mut v393: R<1>;
	let mut v600: u16;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: u32;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v631: R<1>;
	let mut v636: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: f32;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v623: u32;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v564: R<1>;
	let mut v566: R<1>;
	let mut v570: R<2>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v419: R<1>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: u64;
	let mut v426: R<2>;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v437: R<1>;
	let mut v441: R<1>;
	let mut v446: R<1>;
	let mut v451: R<1>;
	let mut v456: R<1>;
	let mut v460: R<1>;
	let mut v507: R<1>;
	let mut v462: R<1>;
	let mut v466: R<1>;
	let mut v471: R<1>;
	let mut v476: R<1>;
	let mut v481: R<1>;
	let mut v486: R<1>;
	let mut v491: R<1>;
	let mut v496: R<1>;
	let mut v501: R<1>;
	let mut v505: R<1>;
	let mut v590: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v528: R<2>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v538: R<1>;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v559: u32;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	'b5: {
		v20 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v41 = R([vdupq_n_u32(0); 1]);
		v64 = (((v21 as u64)) as *const u32).read_unaligned();
		v66 = (((v21.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v21.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v21.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
	'b12: {
		v103 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v104 = iota(cx.lid0);
		v105 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v106 = and_r(v104, splat(0xffff));
		v109 = ((((v105 as u16)) as u32)).checked_div(v72).unwrap_or(0);
		v110 = v106;
		v111 = { let w0 = words1(v110); let w1 = words1(splat(v109 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v112 = { let w0 = words1(v110); let w1 = words1(splat(v109 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v114 = add_r(splat(v103.wrapping_mul(v109) as u32), v111);
		v116 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v117 = v64.checked_div(v66).unwrap_or(0);
		v118 = { let w0 = words1(v114); let w1 = words1(splat(v117 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v120 = sub_r(v114, mul_r(v118, splat(v117 as u32)));
		v121 = clt_r(v114, splat(v64 as u32));
		v123 = and_r(v121, clt_r(v120, splat(v116 as u32)));
		v124 = (v72 == 1u32);
		if v124 {
			v126 = ceq_r(v123, R([vdupq_n_u32(0); 1]));
			v129 = v126;
			break 'b12;
		} else {
			v129 = splat(if v124 { u32::MAX } else { 0 });
			break 'b12;
		}
	}
	v130 = v129;
	v131 = bic_r(v20, v130);
	v132 = any(&v131);
	if v132 {
		'b19: {
			v135 = add_r(mul_r(v120, splat(v66 as u32)), v118);
			v136 = (v68 <= 8u32);
			v139 = and_r(v123, ceq_r(v112, splat(0u32 as u32)));
			v140 = and_r(v131, v139);
			v141 = any(&v140);
			if v141 {
				'b20: {
					if ((0u32 < v68)) {
						v158 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(0u64), v120);
						v161 = v158;
						break 'b20;
					} else {
						v161 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v165 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(32u64), v120);
						v168 = v165;
						break 'b28;
					} else {
						v168 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					if ((2u32 < v68)) {
						v172 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(64u64), v120);
						v175 = v172;
						break 'b35;
					} else {
						v175 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					if ((3u32 < v68)) {
						v179 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(96u64), v120);
						v182 = v179;
						break 'b46;
					} else {
						v182 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					if ((4u32 < v68)) {
						v186 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(128u64), v120);
						v189 = v186;
						break 'b58;
					} else {
						v189 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v193 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(160u64), v120);
						v196 = v193;
						break 'b71;
					} else {
						v196 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v200 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(192u64), v120);
						v203 = v200;
						break 'b83;
					} else {
						v203 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v207 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(224u64), v120);
						v210 = v207;
						break 'b89;
					} else {
						v210 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v213 = bsl_r(v140, orr_r(v161, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v168.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v216 = bsl_r(v140, orr_r(v175, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v182.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v219 = bsl_r(v140, orr_r(v189, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v196.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v222 = bsl_r(v140, orr_r(v203, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v210.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v136)) {
					'b97: {
						if ((8u32 < v68)) {
							v229 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(256u64), v120);
							v232 = v229;
							break 'b97;
						} else {
							v232 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						if ((9u32 < v68)) {
							v236 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(288u64), v120);
							v239 = v236;
							break 'b100;
						} else {
							v239 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v243 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(320u64), v120);
							v246 = v243;
							break 'b103;
						} else {
							v246 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v250 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(352u64), v120);
							v253 = v250;
							break 'b106;
						} else {
							v253 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v257 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(384u64), v120);
							v260 = v257;
							break 'b109;
						} else {
							v260 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v264 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(416u64), v120);
							v267 = v264;
							break 'b112;
						} else {
							v267 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v271 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(448u64), v120);
							v274 = v271;
							break 'b115;
						} else {
							v274 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v278 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(480u64), v120);
							v281 = v278;
							break 'b118;
						} else {
							v281 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v284 = bsl_r(v140, orr_r(v232, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v239.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v287 = bsl_r(v140, orr_r(v246, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v253.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v290 = bsl_r(v140, orr_r(v260, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v267.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v293 = bsl_r(v140, orr_r(v274, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v281.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					(v147, v148, v149, v150, v151, v152, v153, v154) = (v213, v216, v219, v222, v284, v287, v290, v293);
					break 'b19;
				} else {
					(v147, v148, v149, v150, v151, v152, v153, v154) = (v213, v216, v219, v222, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b19;
				}
			} else {
				(v147, v148, v149, v150, v151, v152, v153, v154) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b27: {
			if ((v72 > 1u32)) {
				v295 = v147;
				v296 = and_r(v111, splat(0xffff));
				v297 = v295;
				v298 = v296;
				v299 = { let v = words1(v297); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v301 = v299;
				v304 = { let v = words1(v148); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v306 = v304;
				v309 = { let v = words1(v149); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v311 = v309;
				v314 = { let v = words1(v150); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v316 = v314;
				if ((!v136)) {
					v334 = { let v = words1(v151); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v336 = v334;
					v339 = { let v = words1(v152); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v341 = v339;
					v344 = { let v = words1(v153); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v346 = v344;
					v349 = { let v = words1(v154); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v351 = v349;
					(v320, v321, v322, v323, v324, v325, v326, v327) = (v301, v306, v311, v316, v336, v341, v346, v351);
					break 'b27;
				} else {
					(v320, v321, v322, v323, v324, v325, v326, v327) = (v301, v306, v311, v316, v151, v152, v153, v154);
					break 'b27;
				}
			} else {
				(v320, v321, v322, v323, v324, v325, v326, v327) = (v147, v148, v149, v150, v151, v152, v153, v154);
				break 'b27;
			}
		}
		'b34: {
			v328 = v123;
			v329 = and_r(v131, v328);
			v330 = any(&v329);
			if v330 {
				v354 = add_r(v118, splat(1u32 as u32));
				v358 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v354.0[r], v329.0[r])));
				v362 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v118.0[r], v329.0[r])));
				v363 = add_r(v362, v112);
				(v369, v370, v371, v372, v373) = (v329, v363, v41, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l33: loop {
					v374 = any(&v369);
					if v374 {
						v377 = clt_r(v370, v358);
						v378 = and_r(v369, v377);
						v379 = any(&v378);
						if v379 {
							v383 = mul64(cat_w(v370, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v385 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v370.0[r], v378.0[r])));
							(v388, v389, v390) = (v378, 0u32, v385);
							'l47: loop {
								'b61: {
									v391 = any(&v388);
									if v391 {
										'b66: {
											v406 = (v389 < v70);
											if v406 {
												v410 = bsl_r(v388, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v390.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v406 { u32::MAX } else { 0 }));
												v413 = v410;
												break 'b66;
											} else {
												v413 = splat(if v406 { u32::MAX } else { 0 });
												break 'b66;
											}
										}
										v414 = v413;
										v415 = and_r(v388, v414);
										v416 = any(&v415);
										if v416 {
											'b84: {
												v419 = mul_r(v390, splat(2u32 as u32));
												v421 = mul64(cat_w(v419, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
												v423 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v415, v419), 8);
												v424 = v27.wrapping_add(8u64);
												v426 = ld_u64((0u64.wrapping_add((v424 as u64))) as *const u8, ix_on(v415, v419), 8);
												v427 = lo::<1, 2>(v423);
												v429 = lo::<1, 2>(shr64(v423, (32u64 as u32) % 64));
												v430 = lo::<1, 2>(v426);
												v432 = lo::<1, 2>(shr64(v426, (32u64 as u32) % 64));
												v433 = and_r(v427, splat(65535u32 as u32));
												v434 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v427.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v136 {
													v437 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v433.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v441 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v437, splat(0u32 as u32)), splat(1))), v320);
													v446 = orr_r(v441, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v437, splat(1u32 as u32)), splat(1))), v321));
													v451 = orr_r(v446, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v437, splat(2u32 as u32)), splat(1))), v322));
													v456 = orr_r(v451, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v437, splat(3u32 as u32)), splat(1))), v323));
													v460 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v456.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v433, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v507 = v460;
													break 'b84;
												} else {
													v462 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v433.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v466 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(0u32 as u32)), splat(1))), v320);
													v471 = orr_r(v466, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(1u32 as u32)), splat(1))), v321));
													v476 = orr_r(v471, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(2u32 as u32)), splat(1))), v322));
													v481 = orr_r(v476, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(3u32 as u32)), splat(1))), v323));
													v486 = orr_r(v481, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(4u32 as u32)), splat(1))), v324));
													v491 = orr_r(v486, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(5u32 as u32)), splat(1))), v325));
													v496 = orr_r(v491, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(6u32 as u32)), splat(1))), v326));
													v501 = orr_r(v496, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(7u32 as u32)), splat(1))), v327));
													v505 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v501.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v433, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v507 = v505;
													break 'b84;
												}
											}
											'b90: {
												v508 = ceq_r(v434, splat(1u32 as u32));
												v509 = clt_r(v507, v429);
												v510 = and_r(v508, splat(1));
												v512 = and_r(v510, and_r(v509, splat(1)));
												v513 = ceq_r(v434, splat(0u32 as u32));
												v514 = ceq_r(v507, v429);
												v515 = and_r(v513, splat(1));
												v519 = cne_r(orr_r(v512, and_r(v515, and_r(v514, splat(1)))), R([vdupq_n_u32(0); 1]));
												v521 = ceq_r(v434, splat(2u32 as u32));
												v522 = and_r(v415, v521);
												v523 = any(&v522);
												if v523 {
													v528 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v429, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v530 = and_r(v507, splat(0xffff));
													v531 = clt_r(v530, splat(512u32 as u32));
													v532 = v531;
													v533 = and_r(v522, v532);
													v538 = lda_u32(add64(v528, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v530.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v533);
													v544 = bsl_r(v522, and_r(v531, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v538.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v530, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v519);
													v547 = v544;
													break 'b90;
												} else {
													v547 = v519;
													break 'b90;
												}
											}
											v549 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v547, splat(1)));
											v550 = and_r(v549, v430);
											v555 = bsl_r(v415, orr_r(v550, and_r(mvn_r(v549), v432)), v390);
											v556 = bic_r(v415, v130);
											v557 = any(&v556);
											if v557 {
												v559 = v389.wrapping_add(1u32);
												(v388, v389, v390) = (v556, v559, v555);
												continue 'l47;
											} else {
												v393 = v555;
												break 'b61;
											}
										} else {
											v393 = v390;
											break 'b61;
										}
									} else {
										v393 = v390;
										break 'b61;
									}
								}
								'b74: {
									v394 = bic_r(v378, v130);
									v396 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v393.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v397 = and_r(v394, v396);
									v398 = f32::from_bits(2143289344u32 as u32);
									v399 = bsl_r(v397, splat(v398.to_bits()), v372);
									v400 = bsl_r(v397, splat(v398.to_bits()), v373);
									v401 = orr_r(v371, v397);
									v402 = bic_r(v394, v401);
									v403 = bic_r(v402, v130);
									v404 = any(&v403);
									if v404 {
										v564 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v393, splat((1i64 as i32) as u32)));
										v566 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v370.0[r], v403.0[r])));
										v570 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v403, v564), 8);
										v573 = ((lo::<1, 2>(v570)));
										v574 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v566.0[r], v573.0[r], v400.0[r])));
										v575 = bsl_r(v403, v574, v400);
										v579 = ((lo::<1, 2>(shr64(v570, (32u64 as u32) % 64))));
										v580 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v566.0[r], v579.0[r], v399.0[r])));
										v581 = bsl_r(v403, v580, v399);
										(v584, v585) = (v581, v575);
										break 'b74;
									} else {
										(v584, v585) = (v399, v400);
										break 'b74;
									}
								}
								v586 = bic_r(v378, v401);
								v587 = bic_r(v586, v130);
								v588 = any(&v587);
								if v588 {
									v590 = add_r(v370, splat(v72 as u32));
									(v369, v370, v371, v372, v373) = (v587, v590, v401, v584, v585);
									continue 'l33;
								} else {
									(v366, v367) = (v585, v584);
									break 'b34;
								}
							}
						} else {
							(v366, v367) = (v373, v372);
							break 'b34;
						}
					} else {
						(v366, v367) = (v373, v372);
						break 'b34;
					}
				}
			} else {
				(v366, v367) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b34;
			}
		}
		if v132 {
			'b50: {
				v593 = v72.wrapping_shr(1u32 as u32);
				if v132 {
					if ((v593 > 0u32)) {
						(v596, v597, v598) = (v593, v366, v367);
						'l55: loop {
							v600 = (v596.wrapping_mul(v109) as u16);
							v601 = v597;
							v602 = v601;
							v603 = (v600 as u32);
							v604 = { let v = words1(v602); let l = words1(splat(v603 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v606 = v604;
							v607 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v597.0[r], v606.0[r])));
							v608 = v598;
							v610 = { let v = words1(v608); let l = words1(splat(v603 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v612 = v610;
							v613 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v598.0[r], v612.0[r])));
							if v132 {
								v623 = v596.wrapping_shr(1u32 as u32);
								if v132 {
									if ((v623 > 0u32)) {
										(v596, v597, v598) = (v623, v607, v613);
										continue 'l55;
									} else {
										(v615, v616) = (v607, v613);
										break 'b50;
									}
								} else {
									(v615, v616) = (v607, v613);
									break 'b50;
								}
							} else {
								(v615, v616) = (v607, v613);
								break 'b50;
							}
						}
					} else {
						(v615, v616) = (v366, v367);
						break 'b50;
					}
				} else {
					(v615, v616) = (v366, v367);
					break 'b50;
				}
			}
			if v141 {
				v631 = mul_r(splat(2u32 as u32), v135);
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v615, v631, v140); for r in 0..1 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v636 = add_r(v631, splat(1u32 as u32));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v616, v636, v140); for r in 0..1 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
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

/// `scanFlatTreesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b5afdfed0d25e5b(cx: Cx, k: R<1>) {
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

/// `rootWeightsBatchKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bbf58b605396b91(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i3a2c879310188ef6(cx, st),
		1 => i1f7069562e62460c(cx, st),
		_ => 4294967295,
	}
}

/// `packBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a075b4103c3cbd0(cx: Cx) {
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
	let mut v54: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v77: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v103: u32;
	'b5: {
		v3 = R([vdupq_n_u32(u32::MAX); 1]);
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
	v53 = bic_r(v3, v52);
	v54 = any(&v53);
	if v54 {
		'b15: {
			v56 = mul_r(splat(32u32 as u32), v50);
			v57 = bsl_r(v53, { let w0 = words1(v56); let w1 = words1(splat(v17 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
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
							v87 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v5 as u64))) as *const u32, v64.0[r], v74.0[r])));
							v89 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v90 = bic_r(v74, v89);
							v92 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v87.0[r], vreinterpretq_s32_u32(vandq_u32(v83.0[r], vdupq_n_u32(31))))));
							v98 = bsl_r(v74, orr_r(v63, bsl_r(v90, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v87.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v83).0[r], vdupq_n_u32(31))))))), v92)), v63);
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
			{ let v: R<1> = v77; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v53.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

