//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `bestSplitAndAssignBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63ef9644b0c63e8f(cx: Cx) {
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
					v203 = { let b = bits(&v179); let x = (v147 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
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
							v231 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v229.0[r]), vreinterpretq_s32_u32(splat(v195 as u32).0[r])) }]);
							v232 = any(&v231);
							if v232 {
								'b45: {
									if v132 {
										v258 = splat(1u32 as u32);
										break 'b45;
									} else {
										v256 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v166 as u64))) as *const u32, v228.0[r], v231.0[r]) }]);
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
														v304 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v301.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
														v305 = and_r(v279, v304);
														v306 = bic_r(v279, v305);
														v307 = lda_u32(v299, v306);
														v309 = R([{ let r = 0usize; vfcmpltq_f32_bits(v307.0[r], v290.0[r]) }]);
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
											v333 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v315.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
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
											v363 = bsl_r(v231, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v284.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v359 { u32::MAX } else { 0 }));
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
												v418 = { let b = bits(&v376); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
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
														v439 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v15 as u64)).wrapping_add((v436 as u64))) as *const u32, v424.0[r], v376.0[r]) }]);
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
												v515 = { let (_a, _b) = (v513, v514); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
												v517 = bsl_r(v509, v515, v222);
												v518 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v519 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v521 = bsl_r(v509, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v518.0[r]), vreinterpretq_s32_u32(v519.0[r])) }]), v223);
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
									v537 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v533 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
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
											v634 = and_r(R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v629 as u32), v108), splat(0xffff)).0[r])))) }]), splat(0xffff));
											v635 = cat_w(v634, R([vdupq_n_u32(0); 1]));
											v637 = add64(splat64(v168 as u64), mul64(v635, splat64(8u64 as u64)));
											v638 = v634;
											v640 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v638.0[r]), vreinterpretq_s32_u32(splat(v195 as u32).0[r])) }]);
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
														v739 = { let (_a, _b) = (v736, v738); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
														v741 = bsl_r(v711, v739, splat(0u32 as u32));
														v742 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v743 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v745 = bsl_r(v711, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v742.0[r]), vreinterpretq_s32_u32(v743.0[r])) }]), splat(if false { u32::MAX } else { 0 }));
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
											v665 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v661 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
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
												v831 = R([{ let r = 0usize; vclzq_u32(v826.0[r]) }]);
												v834 = bsl_r(v829, sub_r(splat(31u32 as u32), v831), splat(v830 as u32));
												sta_u32(v825, v658, add_r(v826, R([{ let r = 0usize; vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v834.0[r], vdupq_n_u32(31)))) }])));
												v839 = add64(v637, splat64(4u64 as u64));
												v840 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v658, v634), 8);
												v843 = add64(splat64(v166 as u64), mul64(sx64(v840), splat64(4u64 as u64)));
												sta_u32(v843, v658, add_r(v826, R([{ let r = 0usize; vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v834.0[r], vdupq_n_u32(31)))) }])));
												v848 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v658, 4);
												v850 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v658, v634), 8);
												{ let i = words1(iota(0)); stj_u16(v658, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v850.0[r])))) }]), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v853 = fla((fp as u64).wrapping_add(35586), 4);
												v854 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v658, v634), 8);
												{ let i = words1(iota(0)); stj_u16(v658, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v854.0[r])))) }]), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
							{ let b = bits(&v179); let xs = words1(splat(1u32 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r | x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words1(splat(v575 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words1(splat(v147 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words1(splat(v569 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `initBatchTreesKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i692d7952f73660ea(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: u32;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v266: u32;
	let mut v268: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v97: R<1>;
	let mut v188: u32;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v110: u32;
	let mut v200: u32;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v219: R<2>;
	let mut v217: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v244: u64;
	let mut v141: R<2>;
	let mut v139: u64;
	let mut v248: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: u64;
	let mut v259: u64;
	let mut v171: u64;
	let mut v182: u64;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
		{ let i = words1(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v80 = fla((fp as u64).wrapping_add(14852), 12);
		{ let i = words1(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14852)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v82 = fla((fp as u64).wrapping_add(14856), 12);
		{ let i = words1(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14856)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v106.0[r]); } }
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v122 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v119.0[r]); } }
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
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 15] as *const u8, (v145 as u64) as *mut u8, 12); }
				v148 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 15] as *const u8, (v148 as u64) as *mut u8, 12); }
				(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				v153 = fla((fp as u64).wrapping_add(16128), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v155 = fla((fp as u64).wrapping_add(16132), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v157 = fla((fp as u64).wrapping_add(16136), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v159 = fla((fp as u64).wrapping_add(16140), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v161 = fla((fp as u64).wrapping_add(16144), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v163 = fla((fp as u64).wrapping_add(16148), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v165 = fla((fp as u64).wrapping_add(16152), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v167 = v10.wrapping_add(v85);
				{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v131) & 15] as *const u8, (v167 as u64) as *mut u8, 28); }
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v188 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v275.0[r]); } }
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v200 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v197.0[r]); } }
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
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 15] as *const u8, (v222 as u64) as *mut u8, 12); }
				v225 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 15] as *const u8, (v225 as u64) as *mut u8, 12); }
				(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = fla((fp as u64).wrapping_add(16128), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v232 = fla((fp as u64).wrapping_add(16132), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v234 = fla((fp as u64).wrapping_add(16136), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v236 = fla((fp as u64).wrapping_add(16140), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v238 = fla((fp as u64).wrapping_add(16144), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v240 = fla((fp as u64).wrapping_add(16148), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v242 = fla((fp as u64).wrapping_add(16152), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v244 = v10.wrapping_add(v85);
				{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v209) & 15] as *const u8, (v244 as u64) as *mut u8, 28); }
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

/// `initBatchTreesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69ea3f49676c432e(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v143: R<2>;
	let mut v141: u64;
	let mut v147: u64;
	let mut v150: u64;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v169: u64;
	let mut v173: u64;
	let mut v184: u64;
	'b5: {
		v1 = k;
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
		'b14: {
			v76 = fla((fp as u64).wrapping_add(14848), 12);
			zrob((fp as u64).wrapping_add(14848), &v1, 12);
			zro(at((fp as u64).wrapping_add(14848), iota(0), 12), &v1, 8);
			{ let i = words1(iota(0)); stj_u32(v1, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v80 = fla((fp as u64).wrapping_add(14852), 12);
			{ let i = words1(iota(0)); stj_u32(v1, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14852)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v82 = fla((fp as u64).wrapping_add(14856), 12);
			{ let i = words1(iota(0)); stj_u32(v1, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14856)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v84 = (v72 as u64);
			v85 = v84.wrapping_mul(28u64);
			v88 = (((v3.wrapping_add(v85).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v90 = clt_r(v71, splat(v88 as u32));
			v91 = and_r(v1, v90);
			v92 = any(&v91);
			if v92 {
				v96 = add_r(splat(v72.wrapping_mul(v34).wrapping_mul(v32) as u32), v71);
				cpy(at(0u64.wrapping_add((v5 as u64)), v96, 12), at((fp as u64).wrapping_add(14848), iota(0), 12), &v91, 12);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b17: {
			v105 = clt_r(v71, splat(v34.wrapping_mul(v36) as u32));
			v106 = and_r(v1, v105);
			v107 = any(&v106);
			if v107 {
				v110 = v72.wrapping_mul(v34).wrapping_mul(v36);
				{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v106.0[r]); } }
				break 'b17;
			} else {
				break 'b17;
			}
		}
		'b20: {
			v119 = clt_r(v71, splat(v38 as u32));
			v120 = and_r(v1, v119);
			v121 = any(&v120);
			if v121 {
				v123 = v72.wrapping_mul(v38);
				{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v123 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v120.0[r]); } }
				break 'b20;
			} else {
				break 'b20;
			}
		}
		v132 = ceq_r(v71, splat(0u32 as u32));
		v133 = and_r(v1, v132);
		v134 = any(&v133);
		if v134 {
			'b25: {
				if ((v40 != 0u32)) {
					v143 = v76;
					break 'b25;
				} else {
					v141 = v4.wrapping_add(v84.wrapping_mul(12u64));
					v143 = splat64(v141 as u64);
					break 'b25;
				}
			}
			v147 = v6.wrapping_add((((v72.wrapping_mul(v34) as u64)).wrapping_mul(12u64)));
			{ let f = l64(v143); core::ptr::copy(f[first(&v133) & 15] as *const u8, (v147 as u64) as *mut u8, 12); }
			v150 = v11.wrapping_add(v84.wrapping_mul(12u64));
			{ let f = l64(v143); core::ptr::copy(f[first(&v133) & 15] as *const u8, (v150 as u64) as *mut u8, 12); }
			(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
			v155 = fla((fp as u64).wrapping_add(16128), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v157 = fla((fp as u64).wrapping_add(16132), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v159 = fla((fp as u64).wrapping_add(16136), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v161 = fla((fp as u64).wrapping_add(16140), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v163 = fla((fp as u64).wrapping_add(16144), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v165 = fla((fp as u64).wrapping_add(16148), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v167 = fla((fp as u64).wrapping_add(16152), 28);
			{ let i = words1(iota(0)); stj_u32(v133, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
			v169 = v10.wrapping_add(v85);
			{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v133) & 15] as *const u8, (v169 as u64) as *mut u8, 28); }
			if ((v72 == 0u32)) {
				v173 = v12.wrapping_add(0u64);
				(((v173 as u64)) as *mut u32).write_unaligned(1u32);
				(((v173.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
				(((v173.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
				(((v173.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(1u32);
				if ((v30 == 0u32)) {
					v184 = v13.wrapping_add(0u64);
					(((v184 as u64)) as *mut u32).write_unaligned(0u32);
					(((v184.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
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

/// `categoricalBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70daf85ed4a3a966(cx: Cx, k: R<1>) {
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
		v54 = R([{ let r = 0usize; load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v48.0[r]) }]);
		v55 = add64(splat64(v5 as u64), v52);
		v57 = clt_r(v54, splat(v13 as u32));
		v58 = bic_r(v48, v57);
		v59 = bsl_r(v58, splat(v13 as u32), v54);
		v63 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v59.0[r], v48.0[r]) }]);
		{ let v: R<1> = v63; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v48.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `predictForestKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74c030b60a35450b(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => id6ebf52de9220e83(cx, st),
		1 => i7e23ac4c21b4ce5f(cx, st),
		_ => 4294967295,
	}
}

/// `predictForestKernel`'s region 1 (Split(635, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e23ac4c21b4ce5f(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v644: R<1>;
	let mut v649: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v658: u32;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v678: R<1>;
	let mut v683: R<1>;
	let mut v663: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v694: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v66 = (st.add(576) as *const u32).read_unaligned();
	v105 = (st.add(592) as *const u32).read_unaligned();
	v107 = (st.add(608) as *const R<1>).read_unaligned();
	v108 = (st.add(672) as *const R<1>).read_unaligned();
	v116 = (st.add(736) as *const R<1>).read_unaligned();
	v117 = (st.add(800) as *const R<1>).read_unaligned();
	v118 = (st.add(864) as *const R<1>).read_unaligned();
	v119 = (st.add(928) as *const bool).read_unaligned();
	v125 = (st.add(944) as *const R<1>).read_unaligned();
	v126 = (st.add(1008) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v119 {
			v644 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v125, v644, v118); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v649 = add_r(v644, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v126, v649, v118); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v641 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v642 = any(&v641);
		if v642 {
			'b11: {
				if v642 {
					if ((0u32 < v66)) {
						(v658, v659, v660) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v663 = mul_r(splat(2u32 as u32), add_r(splat(v658.wrapping_mul(v105) as u32), v107));
							v667 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v663.0[r], v641.0[r]) }]);
							v668 = R([{ let r = 0usize; vfaddq_f32_bits(v659.0[r], v667.0[r]) }]);
							v669 = add_r(v663, splat(1u32 as u32));
							v673 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v669.0[r], v641.0[r]) }]);
							v674 = R([{ let r = 0usize; vfaddq_f32_bits(v660.0[r], v673.0[r]) }]);
							if v642 {
								v694 = v658.wrapping_add(1u32);
								if v642 {
									if ((v694 < v66)) {
										(v658, v659, v660) = (v694, v668, v674);
										continue 'l12;
									} else {
										(v676, v677) = (v668, v674);
										break 'b11;
									}
								} else {
									(v676, v677) = (v668, v674);
									break 'b11;
								}
							} else {
								(v676, v677) = (v668, v674);
								break 'b11;
							}
						}
					} else {
						(v676, v677) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v676, v677) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v678 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v676, v678, v641); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v683 = add_r(v678, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v677, v683, v641); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c817c18cb6238f1(cx: Cx, st: *mut u8) -> u32 {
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
					{ let mut b = bits(&v99); if b != 0 { let a = [(v79.wrapping_add(0u64) as u64); 16]; let xs = words1(v95);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v138 = cne_r(v96, splat((0i64 as i32) as u32));
				v139 = any(&v138);
				if v139 {
					{ let mut b = bits(&v138); if b != 0 { let a = [(v79.wrapping_add(4u64) as u64); 16]; let xs = words1(v96);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v146 = cne_r(v97, splat((0i64 as i32) as u32));
				v147 = any(&v146);
				if v147 {
					{ let mut b = bits(&v146); if b != 0 { let a = [(v79.wrapping_add(8u64) as u64); 16]; let xs = words1(v97);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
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

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia19d9d89c66de37a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u16, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u16;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: i32;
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
		v13 = mul_r(splat(((a1 as u32)) as u32), a2);
		v14 = R([{ let r = 0usize; vshlq_u32(v13.0[r], vdupq_n_s32(-5)) }]);
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = (a1 as i32);
		v22 = { let (_a, _b) = (splat(v17 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(splat(v17 as u32), v23), splat(0xffff));
		v29 = ceq_r(v26, splat((0i64 as i32) as u32));
		v30 = and_r(v1, v29);
		v31 = bic_r(v1, v29);
		v32 = any(&v30);
		if v32 {
			v37 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v30.0[r]) }]);
			v38 = v23;
			v40 = R([{ let r = 0usize; vshlq_u32(v37.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))) }]);
			v42 = cge_r(v38, splat(32u32 as u32));
			v43 = bic_r(v30, v42);
			v48 = and_r(and_r(v40, bsl_r(v43, sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v38.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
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
			v57 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v31.0[r]) }]);
			v58 = v23;
			v60 = R([{ let r = 0usize; vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))) }]);
			v62 = cge_r(v58, splat(32u32 as u32));
			v63 = bic_r(v31, v62);
			v69 = and_r(and_r(v60, bsl_r(v63, sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v70 = add_r(v14, splat(1u32 as u32));
			v74 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v70.0[r], v31.0[r]) }]);
			v75 = v26;
			v76 = R([{ let r = 0usize; vshlq_u32(v74.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))) }]);
			v78 = cge_r(v75, splat(32u32 as u32));
			v79 = bic_r(v31, v78);
			v87 = bsl_r(v31, and_r(orr_r(v69, R([{ let r = 0usize; vshlq_u32(and_r(v76, bsl_r(v79, sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v75.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))) }])), splat(0xffff)), v51);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v51;
			break 'b6;
		}
	}
	return v90;
}

