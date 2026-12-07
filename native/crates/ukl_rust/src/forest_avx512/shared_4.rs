//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `bestSplitAndAssignBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c56fe494db95e50(cx: Cx, k: R<1>) {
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
	let mut v197: u64;
	let mut v198: i32;
	let mut v199: bool;
	let mut v206: R<1>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v219: u64;
	let mut v222: u16;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: u32;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v228: i32;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v581: u32;
	let mut v262: R<1>;
	let mut v260: R<1>;
	let mut v254: bool;
	let mut v587: u32;
	let mut v263: f32;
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
	let mut v531: u32;
	let mut v589: u32;
	let mut v592: u32;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: u32;
	let mut v536: u32;
	let mut v537: u32;
	let mut v541: R<1>;
	let mut v599: u32;
	let mut v597: u32;
	let mut v593: u32;
	let mut v322: u32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v571: u16;
	let mut v600: u32;
	let mut v602: bool;
	let mut v293: u32;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v363: bool;
	let mut v552: R<2>;
	let mut v555: u32;
	let mut v556: R<1>;
	let mut v549: u32;
	let mut v610: bool;
	let mut v605: u32;
	let mut v607: u32;
	let mut v608: bool;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v563: bool;
	let mut v611: bool;
	let mut v328: u32;
	let mut v346: R<2>;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v385: R<1>;
	let mut v623: u64;
	let mut v406: R<1>;
	let mut v387: R<1>;
	let mut v388: u32;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v458: R<2>;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v478: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v634: u32;
	let mut v396: u32;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v428: R<1>;
	let mut v431: R<2>;
	let mut v432: R<1>;
	let mut v435: R<2>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v637: i16;
	let mut v638: u32;
	let mut v639: u32;
	let mut v656: u32;
	let mut v657: u32;
	let mut v413: u32;
	let mut v438: u32;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v641: i32;
	let mut v646: R<1>;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v658: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v941: u64;
	let mut v440: u64;
	let mut v441: R<2>;
	let mut v443: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v887: bool;
	let mut v947: u32;
	let mut v945: u32;
	let mut v448: u32;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v689: R<2>;
	let mut v691: R<1>;
	let mut v692: R<2>;
	let mut v695: R<2>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<2>;
	let mut v707: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<2>;
	let mut v717: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v669: u32;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: u32;
	let mut v674: u32;
	let mut v675: u32;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v762: u32;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v769: R<2>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v775: R<1>;
	let mut v776: R<2>;
	let mut v777: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v901: R<1>;
	let mut v902: R<2>;
	let mut v890: u32;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v958: R<1>;
	let mut v960: R<1>;
	let mut v962: R<1>;
	let mut v964: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v743: bool;
	let mut v794: R<2>;
	let mut v789: u32;
	let mut v790: u32;
	let mut v791: bool;
	let mut v910: R<1>;
	let mut v915: bool;
	let mut v746: R<1>;
	let mut v748: R<1>;
	let mut v749: R<2>;
	let mut v750: R<1>;
	let mut v751: R<2>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v803: bool;
	let mut v875: i16;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: bool;
	let mut v806: R<2>;
	let mut v923: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v930: R<1>;
	let mut v818: R<2>;
	let mut v823: bool;
	let mut v831: R<1>;
	let mut v834: R<2>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: u32;
	let mut v840: R<1>;
	let mut v843: R<1>;
	let mut v848: R<2>;
	let mut v849: R<1>;
	let mut v852: R<2>;
	let mut v857: R<2>;
	let mut v859: R<1>;
	let mut v862: R<2>;
	let mut v863: R<1>;
	let mut v867: R<1>;
	'b5: {
		v8 = k;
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
					v129 = and_r(v8, v128);
					v130 = any(&v129);
					if v130 {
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
			v154 = and_r(v8, v153);
			v155 = any(&v154);
			if v155 {
				(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v158 = (((v114.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v160 = (((v114.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v161 = v106.wrapping_mul(v71);
				v165 = v14.wrapping_add((((v161.wrapping_mul(v67) as u64)).wrapping_mul(32u64)));
				v166 = (v161 as u64);
				v168 = v16.wrapping_add(v166.wrapping_mul(4u64));
				v170 = v21.wrapping_add(v166.wrapping_mul(8u64));
				v171 = v22.wrapping_add(v166);
				v175 = v23.wrapping_add((((v106.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v176 = v166.wrapping_mul(2u64);
				v177 = v24.wrapping_add(v176);
				v178 = v25.wrapping_add(v176);
				v179 = v108;
				v181 = ceq_r(v179, splat(0u32 as u32));
				v182 = and_r(v8, v181);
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
					v206 = { let b = bits(&v182); let x = (v148 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
					(((v39.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words1(v206)[last(&v182)] as u32));
					v209 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v182, 8);
					{ let i = words1(iota(0)); stj_u32(v182, v206, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v212 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v182, splat(v148 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v219 = v20.wrapping_add((((v63.wrapping_add(v106).wrapping_mul(v65).wrapping_add(v118) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v182) & 15] as *const u8, (v219 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v194 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v197 = v17.wrapping_add((((v194 as u64)).wrapping_mul(40u64)));
				v198 = (v147 as i32);
				v199 = ((0i64 as i32) < v198);
				if v199 {
					(v222, v223, v224, v225, v226, v227) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v228 = (v222 as i32);
							v231 = and_r(add_r(splat(v228 as u32), v108), splat(0xffff));
							v232 = v231;
							v234 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v232.0[r]), vreinterpretq_s32_u32(splat(v198 as u32).0[r])) }]);
							v235 = and_r(v8, v234);
							v236 = any(&v235);
							if v236 {
								'b45: {
									if v133 {
										v262 = splat(1u32 as u32);
										break 'b45;
									} else {
										v260 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v168 as u64))) as *const u32, v231.0[r], v235.0[r]) }]);
										v262 = v260;
										break 'b45;
									}
								}
								'b61: {
									v263 = f32::from_bits(2139095040u32 as u32);
									v264 = ((-1i64 as i32) as i16);
									v265 = fla((fp as u64).wrapping_add(31232), 12);
									zrob((fp as u64).wrapping_add(31232), &v235, 12);
									zro(at((fp as u64).wrapping_add(31232), iota(0), 12), &v235, 8);
									{ let i = words1(iota(0)); stj_u32(v235, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v269 = fla((fp as u64).wrapping_add(31236), 12);
									{ let i = words1(iota(0)); stj_u32(v235, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31236)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v271 = fla((fp as u64).wrapping_add(31240), 12);
									{ let i = words1(iota(0)); stj_u32(v235, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31240)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v273 = fla((fp as u64).wrapping_add(31744), 12);
									zrob((fp as u64).wrapping_add(31744), &v235, 12);
									zro(at((fp as u64).wrapping_add(31744), iota(0), 12), &v235, 8);
									{ let i = words1(iota(0)); stj_u32(v235, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31744)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v277 = fla((fp as u64).wrapping_add(31748), 12);
									{ let i = words1(iota(0)); stj_u32(v235, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31748)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v279 = fla((fp as u64).wrapping_add(31752), 12);
									{ let i = words1(iota(0)); stj_u32(v235, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31752)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v282 = cne_r(v262, splat(0u32 as u32));
									v283 = and_r(v235, v282);
									v284 = any(&v283);
									if v284 {
										'b69: {
											if v284 {
												v322 = (v158 as u32);
												if ((0u32 < v322)) {
													(v293, v294, v295) = (0u32, splat(v263.to_bits()), splat((-1i64 as i32) as u32));
													'l79: loop {
														v300 = add64(splat64(v165 as u64), mul64(sx64(mul_r(v232, splat(((v158 as i32)) as u32))), splat64(32u64 as u64)));
														v303 = add64(v300, splat64((((v293 as u64)).wrapping_mul(32u64)) as u64));
														v305 = lda_i16(add64(v303, splat64(6u64 as u64)), v283);
														v308 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v305.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
														v309 = and_r(v283, v308);
														v310 = bic_r(v283, v309);
														v311 = lda_u32(v303, v310);
														v313 = R([{ let r = 0usize; vfcmpltq_f32_bits(v311.0[r], v294.0[r]) }]);
														v314 = and_r(v310, v313);
														v315 = bsl_r(v314, v311, v294);
														v317 = bsl_r(v314, splat(((v293 as i32)) as u32), v295);
														if v284 {
															v328 = v293.wrapping_add(1u32);
															if v284 {
																if ((v328 < v322)) {
																	(v293, v294, v295) = (v328, v315, v317);
																	continue 'l79;
																} else {
																	(v319, v320) = (v317, v315);
																	break 'b69;
																}
															} else {
																(v319, v320) = (v317, v315);
																break 'b69;
															}
														} else {
															(v319, v320) = (v317, v315);
															break 'b69;
														}
													}
												} else {
													(v319, v320) = (splat((-1i64 as i32) as u32), splat(v263.to_bits()));
													break 'b69;
												}
											} else {
												(v319, v320) = (splat((-1i64 as i32) as u32), splat(v263.to_bits()));
												break 'b69;
											}
										}
										if v284 {
											v337 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v319.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v338 = and_r(v283, v337);
											v339 = any(&v338);
											if v339 {
												v346 = add64(splat64(v165 as u64), mul64(sx64(mul_r(v232, splat(((v158 as i32)) as u32))), splat64(32u64 as u64)));
												v350 = add64(v346, mul64(cat_w(v319, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
												v352 = lda_i16(add64(v350, splat64(4u64 as u64)), v338);
												v353 = bsl_r(v338, v352, splat(v264 as i32 as u32));
												v355 = lda_i16(add64(v350, splat64(6u64 as u64)), v338);
												v356 = bsl_r(v338, v355, splat(v264 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(31232), iota(0), 12), l64(add64(v350, splat64(8u64 as u64))), &v338, 12);
												cpy(at((fp as u64).wrapping_add(31744), iota(0), 12), l64(add64(v350, splat64(20u64 as u64))), &v338, 12);
												(v288, v289, v290, v291) = (v319, v353, v320, v356);
												break 'b61;
											} else {
												(v288, v289, v290, v291) = (v319, splat(v264 as i32 as u32), v320, splat(v264 as i32 as u32));
												break 'b61;
											}
										} else {
											(v288, v289, v290, v291) = (v319, splat(v264 as i32 as u32), v320, splat(v264 as i32 as u32));
											break 'b61;
										}
									} else {
										(v288, v289, v290, v291) = (splat((-1i64 as i32) as u32), splat(v264 as i32 as u32), splat(v263.to_bits()), splat(v264 as i32 as u32));
										break 'b61;
									}
								}
								if v236 {
									'b92: {
										v363 = (v75 != 0u32);
										if v363 {
											v367 = bsl_r(v235, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v288.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v363 { u32::MAX } else { 0 }));
											v370 = v367;
											break 'b92;
										} else {
											v370 = splat(if v363 { u32::MAX } else { 0 });
											break 'b92;
										}
									}
									'b109: {
										v371 = v370;
										v372 = and_r(v235, v371);
										v376 = lda_u32(add64(splat64(v12 as u64), mul64(sx64(v289), splat64(4u64 as u64))), v372);
										v379 = and_r(v370, ceq_r(v376, splat(2u32 as u32)));
										v380 = and_r(v235, v379);
										v381 = any(&v380);
										if v381 {
											'b113: {
												if v381 {
													if ((0u32 < v69)) {
														(v387, v388, v389, v390) = (v380, 0u32, splat(0u32 as u32), v38);
														'l118: loop {
															v396 = (((base_on(&v387, (v11.wrapping_add((((v106.wrapping_mul(v69).wrapping_add(v388) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v399 = ceq_r(splat(v396 as u32), v288);
															v400 = and_r(v387, v399);
															v401 = bsl_r(v400, splat(v388 as u32), v389);
															v402 = orr_r(v390, v400);
															v403 = bic_r(v387, v402);
															v404 = any(&v403);
															if v404 {
																v413 = v388.wrapping_add(1u32);
																if v404 {
																	if ((v413 < v69)) {
																		(v387, v388, v389, v390) = (v403, v413, v401, v402);
																		continue 'l118;
																	} else {
																		v406 = v401;
																		break 'b113;
																	}
																} else {
																	v406 = v401;
																	break 'b113;
																}
															} else {
																v406 = v401;
																break 'b113;
															}
														}
													} else {
														v406 = splat(0u32 as u32);
														break 'b113;
													}
												} else {
													v406 = splat(0u32 as u32);
													break 'b113;
												}
											}
											if v381 {
												v422 = { let b = bits(&v380); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
												v423 = bsl_r(v380, v422, splat(4294967295u32 as u32));
												v428 = mul_r(add_r(mul_r(add_r(splat(v161 as u32), v231), splat(v69 as u32)), v406), splat(16u32 as u32));
												v431 = add64(splat64(v15 as u64), mul64(cat_w(v428, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v432 = mul_r(v423, splat(16u32 as u32));
												v435 = add64(splat64(v18 as u64), mul64(cat_w(v432, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												if v381 {
													v438 = 0u32;
													'l138: loop {
														v440 = ((v438 as u64)).wrapping_mul(4u64);
														v441 = add64(v435, splat64(v440 as u64));
														v443 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v15 as u64)).wrapping_add((v440 as u64))) as *const u32, v428.0[r], v380.0[r]) }]);
														{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v443, v432, v380); for r in 0..1 { scatter_u32((0u64.wrapping_add((v18 as u64)).wrapping_add((v440 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
														if v381 {
															v448 = v438.wrapping_add(1u32);
															if v381 {
																if ((v448 < 16u32)) {
																	v438 = v448;
																	continue 'l138;
																} else {
																	v385 = v423;
																	break 'b109;
																}
															} else {
																v385 = v423;
																break 'b109;
															}
														} else {
															v385 = v423;
															break 'b109;
														}
													}
												} else {
													v385 = v423;
													break 'b109;
												}
											} else {
												v385 = splat(4294967295u32 as u32);
												break 'b109;
											}
										} else {
											v385 = splat(4294967295u32 as u32);
											break 'b109;
										}
									}
									if v236 {
										v458 = add64(splat64(v197 as u64), mul64(cat_w(v231, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										{ let i = words1(v231); stj_u32(v235, v290, |j| ((0u64.wrapping_add((v197 as u64))).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v231); stj_u16(v235, v289, |j| ((0u64.wrapping_add((v197 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v231); stj_u16(v235, v291, |j| ((0u64.wrapping_add((v197 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										cpy(at(0u64.wrapping_add((v197 as u64)).wrapping_add(8u64), v231, 40), at((fp as u64).wrapping_add(31232), iota(0), 12), &v235, 12);
										cpy(at(0u64.wrapping_add((v197 as u64)).wrapping_add(20u64), v231, 40), at((fp as u64).wrapping_add(31744), iota(0), 12), &v235, 12);
										{ let i = words1(v231); stj_u32(v235, v262, |j| ((0u64.wrapping_add((v197 as u64)).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v231); stj_u32(v235, v385, |j| ((0u64.wrapping_add((v197 as u64)).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										v472 = fla((fp as u64).wrapping_add(34048), 4);
										zrob((fp as u64).wrapping_add(34048), &v235, 4);
										{ let i = words1(iota(0)); stj_u16(v235, splat(v264 as i32 as u32), |j| (((fp as u64).wrapping_add(34048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v475 = fla((fp as u64).wrapping_add(34050), 4);
										{ let i = words1(iota(0)); stj_u16(v235, splat(v264 as i32 as u32), |j| (((fp as u64).wrapping_add(34050)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v478 = add_r(splat(v194 as u32), v231);
										cpy(at(0u64.wrapping_add((v19 as u64)), v478, 4), at((fp as u64).wrapping_add(34048), iota(0), 4), &v235, 4);
										v484 = ceq_r(v289, splat((-1i64 as i32) as u32));
										v485 = v484;
										v486 = bic_r(v235, v485);
										v487 = ld_u32(((fp as u64).wrapping_add(31232)) as *const u8, iota(0), 12);
										v488 = ceq_r(v487, splat((0i64 as i32) as u32));
										v489 = v488;
										v490 = bic_r(v486, v489);
										v491 = ld_u32(((fp as u64).wrapping_add(31236)) as *const u8, iota(0), 12);
										v493 = orr_r(v488, ceq_r(v491, splat((0i64 as i32) as u32)));
										v494 = v493;
										v495 = and_r(v486, v494);
										v496 = ld_u32(((fp as u64).wrapping_add(31744)) as *const u8, iota(0), 12);
										v497 = ceq_r(v496, splat((0i64 as i32) as u32));
										v498 = v497;
										v499 = bic_r(v495, v498);
										v500 = ld_u32(((fp as u64).wrapping_add(31748)) as *const u8, iota(0), 12);
										v504 = orr_r(v484, and_r(v493, orr_r(v497, ceq_r(v500, splat((0i64 as i32) as u32)))));
										v505 = bsl_r(v235, v504, splat(if false { u32::MAX } else { 0 }));
										if ((v228 == (0i64 as i32))) {
											v509 = bsl_r(v235, v262, v223);
											v510 = bsl_r(v235, v504, v224);
											v512 = ceq_r(v505, R([vdupq_n_u32(0); 1]));
											v513 = and_r(v235, v512);
											v514 = any(&v513);
											if v514 {
												v517 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v518 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v519 = { let (_a, _b) = (v517, v518); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
												v521 = bsl_r(v513, v519, v225);
												v522 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v523 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v525 = bsl_r(v513, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v522.0[r]), vreinterpretq_s32_u32(v523.0[r])) }]), v226);
												(v249, v250, v251, v252, v253) = (v505, v509, v510, v521, v525);
												break 'b42;
											} else {
												(v249, v250, v251, v252, v253) = (v505, v509, v510, v225, v226);
												break 'b42;
											}
										} else {
											(v249, v250, v251, v252, v253) = (v505, v223, v224, v225, v226);
											break 'b42;
										}
									} else {
										(v249, v250, v251, v252, v253) = (splat(if false { u32::MAX } else { 0 }), v223, v224, v225, v226);
										break 'b42;
									}
								} else {
									(v249, v250, v251, v252, v253) = (splat(if false { u32::MAX } else { 0 }), v223, v224, v225, v226);
									break 'b42;
								}
							} else {
								(v249, v250, v251, v252, v253) = (splat(if false { u32::MAX } else { 0 }), v223, v224, v225, v226);
								break 'b42;
							}
						}
						'b55: {
							v254 = any(&v8);
							if v254 {
								if ((v73 != 0u32)) {
									'b74: {
										v533 = v249;
										v534 = and_r(v8, v533);
										v535 = bits(&v534) as u32;
										v536 = (v535.count_ones() as u32);
										v537 = bits(&v534) as u32;
										v541 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v537 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v179.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
										if v236 {
											'b84: {
												v544 = and_r(v235, v533);
												v545 = bic_r(v235, v533);
												v546 = any(&v544);
												if v546 {
													v552 = add64(splat64(v171 as u64), cat_w(v231, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v231); stj_u8(v544, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v555 = v227.wrapping_add(0u32);
													v556 = add_r(splat(v555 as u32), v541);
													{ let i = words1(v556); stj_u16(v544, v231, |j| ((0u64.wrapping_add((v29 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													break 'b84;
												} else {
													break 'b84;
												}
											}
											v563 = any(&v545);
											if v563 {
												{ let i = words1(v231); stj_u8(v545, splat(0u8 as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b74;
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									}
									v549 = v227.wrapping_add(v536);
									v531 = v549;
									break 'b55;
								} else {
									v531 = v227;
									break 'b55;
								}
							} else {
								v531 = v227;
								break 'b55;
							}
						}
						if v254 {
							v571 = (v228.wrapping_add((16i64 as i32)) as u16);
							if v254 {
								if ((((v571 as i32)) < v198)) {
									(v222, v223, v224, v225, v226, v227) = (v571, v250, v251, v252, v253, v531);
									continue 'l34;
								} else {
									(v238, v239, v240, v241, v242) = (v531, v251, v250, v252, v253);
									break 'b35;
								}
							} else {
								(v238, v239, v240, v241, v242) = (v531, v251, v250, v252, v253);
								break 'b35;
							}
						} else {
							(v238, v239, v240, v241, v242) = (v531, v251, v250, v252, v253);
							break 'b35;
						}
					}
				} else {
					(v238, v239, v240, v241, v242) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v73 == 0u32)) {
				return;
			} else {
				'b48: {
					v581 = v148.wrapping_sub(v238);
					if ((v581 == 0u32)) {
						v587 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v581 > v238)) {
								v589 = v581.wrapping_sub(v238);
								v592 = v589;
								break 'b58;
							} else {
								v592 = 0u32;
								break 'b58;
							}
						}
						v593 = v148.wrapping_add(v592);
						v587 = v593;
						break 'b48;
					}
				}
				'b66: {
					if v133 {
						v599 = 0u32;
						break 'b66;
					} else {
						v597 = (((v115.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v599 = v597;
						break 'b66;
					}
				}
				'b87: {
					v600 = v599.wrapping_add(v148);
					v602 = (v587 > ((v160 as u32)));
					if v602 {
						v610 = v602;
						break 'b87;
					} else {
						v605 = v600.wrapping_add(v587);
						v607 = (((v114.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v608 = (v605 > v607);
						v610 = v608;
						break 'b87;
					}
				}
				v611 = v610;
				if v611 {
					if v183 {
						(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b110: {
						if v183 {
							v623 = v175.wrapping_add(0u64);
							(((v175.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v623 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b110;
						} else {
							break 'b110;
						}
					}
					'b125: {
						if ((v581 > 0u32)) {
							'b133: {
								if v199 {
									(v637, v638, v639) = ((0i64 as i16), 0u32, 0u32);
									'l132: loop {
										'b150: {
											v641 = (((v637 as u16)) as i32);
											v646 = and_r(R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v641 as u32), v108), splat(0xffff)).0[r])))) }]), splat(0xffff));
											v647 = cat_w(v646, R([vdupq_n_u32(0); 1]));
											v649 = add64(splat64(v170 as u64), mul64(v647, splat64(8u64 as u64)));
											v650 = v646;
											v652 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v650.0[r]), vreinterpretq_s32_u32(splat(v198 as u32).0[r])) }]);
											v653 = and_r(v8, v652);
											v654 = any(&v653);
											if v654 {
												if ((v641 == (0i64 as i32))) {
													'b169: {
														v682 = bsl_r(v653, v239, splat(if true { u32::MAX } else { 0 }));
														v683 = v682;
														v684 = and_r(v653, v683);
														v685 = bic_r(v653, v683);
														v686 = any(&v684);
														if v686 {
															{ let i = words1(v646); stj_u32(v684, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v646); stj_u32(v684, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b169;
														} else {
															break 'b169;
														}
													}
													v734 = bsl_r(v685, v240, splat((0i64 as i32) as u32));
													v735 = bsl_r(v685, v241, splat(0u32 as u32));
													v736 = bsl_r(v685, v242, splat(if false { u32::MAX } else { 0 }));
													(v665, v666, v667, v668) = (v735, v682, v736, v734);
													break 'b150;
												} else {
													'b170: {
														v689 = add64(splat64(v197 as u64), mul64(v647, splat64(40u64 as u64)));
														v691 = ld_i16((0u64.wrapping_add((v197 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v653, v646), 40);
														v692 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), at(0u64.wrapping_add((v197 as u64)).wrapping_add(8u64), v646, 40), &v653, 12);
														v695 = fla((fp as u64).wrapping_add(33536), 12);
														cpy(at((fp as u64).wrapping_add(33536), iota(0), 12), at(0u64.wrapping_add((v197 as u64)).wrapping_add(20u64), v646, 40), &v653, 12);
														v699 = ceq_r(v691, splat((-1i64 as i32) as u32));
														v700 = v699;
														v701 = bic_r(v653, v700);
														v702 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v703 = ceq_r(v702, splat((0i64 as i32) as u32));
														v704 = v703;
														v705 = bic_r(v701, v704);
														v706 = fla((fp as u64).wrapping_add(33028), 12);
														v707 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v709 = orr_r(v703, ceq_r(v707, splat((0i64 as i32) as u32)));
														v710 = v709;
														v711 = and_r(v701, v710);
														v712 = ld_u32(((fp as u64).wrapping_add(33536)) as *const u8, iota(0), 12);
														v713 = ceq_r(v712, splat((0i64 as i32) as u32));
														v714 = v713;
														v715 = bic_r(v711, v714);
														v716 = fla((fp as u64).wrapping_add(33540), 12);
														v717 = ld_u32(((fp as u64).wrapping_add(33540)) as *const u8, iota(0), 12);
														v722 = bsl_r(v653, orr_r(v699, and_r(v709, orr_r(v713, ceq_r(v717, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v723 = v722;
														v724 = and_r(v653, v723);
														v725 = bic_r(v653, v723);
														v726 = any(&v724);
														if v726 {
															{ let i = words1(v646); stj_u32(v724, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v646); stj_u32(v724, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b170;
														} else {
															break 'b170;
														}
													}
													v743 = any(&v725);
													if v743 {
														v746 = ld_u32((0u64.wrapping_add((v197 as u64)).wrapping_add(32u64)) as *const u8, ix_on(v725, v646), 40);
														v748 = bsl_r(v725, v746, splat((0i64 as i32) as u32));
														v749 = fla((fp as u64).wrapping_add(33032), 12);
														v750 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v751 = fla((fp as u64).wrapping_add(33544), 12);
														v752 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v753 = { let (_a, _b) = (v750, v752); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
														v755 = bsl_r(v725, v753, splat(0u32 as u32));
														v756 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v757 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v759 = bsl_r(v725, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v756.0[r]), vreinterpretq_s32_u32(v757.0[r])) }]), splat(if false { u32::MAX } else { 0 }));
														(v665, v666, v667, v668) = (v755, v722, v759, v748);
														break 'b150;
													} else {
														(v665, v666, v667, v668) = (splat(0u32 as u32), v722, splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
														break 'b150;
													}
												}
											} else {
												(v665, v666, v667, v668) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
												break 'b150;
											}
										}
										'b173: {
											v669 = { let v = words1(v665); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v671 = ceq_r(v666, R([vdupq_n_u32(0); 1]));
											v672 = and_r(v8, v671);
											v673 = bits(&v672) as u32;
											v674 = (v673.count_ones() as u32);
											v675 = bits(&v672) as u32;
											v679 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v675 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v179.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
											v680 = any(&v672);
											if v680 {
												'b179: {
													v762 = v638.wrapping_add(0u32);
													v763 = add_r(splat(v762 as u32), v679);
													v765 = clt_r(v763, splat(v238 as u32));
													v766 = and_r(v672, v765);
													v767 = bic_r(v672, v765);
													v769 = mul64(cat_w(v763, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
													v771 = ld_u16(base_on(&v766, 0u64.wrapping_add((v29 as u64))), ix_on(v766, v763), 2);
													v772 = v771;
													v775 = bsl_r(v767, add_r(splat(v148 as u32), sub_r(v763, splat(v238 as u32))), v772);
													v776 = add64(splat64(v177 as u64), v769);
													v777 = and_r(v775, splat(0xffff));
													{ let i = words1(v763); stj_u16(v672, v777, |j| ((0u64.wrapping_add((v177 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words1(v763); stj_u16(v672, v646, |j| ((0u64.wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v781 = add_r(splat(1u32 as u32), v763);
													v783 = clt_r(v781, splat(255u32 as u32));
													v784 = and_r(v672, v783);
													v785 = bic_r(v672, v783);
													v786 = any(&v784);
													if v786 {
														v794 = add64(splat64(v171 as u64), cat_w(v775, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v775); stj_u8(v784, and_r(v781, splat(0xff)), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words1(v781); stj_u16(v784, v777, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b179;
													} else {
														break 'b179;
													}
												}
												'b190: {
													v803 = any(&v785);
													if v803 {
														v806 = add64(splat64(v171 as u64), cat_w(v775, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v775); stj_u8(v785, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												'b197: {
													v812 = ceq_r(v667, R([vdupq_n_u32(0); 1]));
													v813 = and_r(v672, v812);
													v814 = bic_r(v672, v812);
													v815 = any(&v813);
													if v815 {
														{ let i = words1(v646); stj_u32(v813, v650, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v818 = add64(v649, splat64(4u64 as u64));
														{ let i = words1(v646); stj_u32(v813, v775, |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b197;
													} else {
														break 'b197;
													}
												}
												'b200: {
													v823 = any(&v814);
													if v823 {
														{ let i = words1(v646); stj_u32(v814, v775, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words1(v646); stj_u32(v814, v650, |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b200;
													} else {
														break 'b200;
													}
												}
												v831 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v672, v646), 8);
												v834 = add64(splat64(v168 as u64), mul64(sx64(v831), splat64(4u64 as u64)));
												v835 = v668;
												v837 = ceq_r(v835, splat(0u32 as u32));
												v838 = bic_r(v672, v837);
												v839 = ((-1i64 as i32) as u32);
												v840 = R([{ let r = 0usize; vclzq_u32(v835.0[r]) }]);
												v843 = bsl_r(v838, sub_r(splat(31u32 as u32), v840), splat(v839 as u32));
												sta_u32(v834, v672, add_r(v835, R([{ let r = 0usize; vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v843.0[r], vdupq_n_u32(31)))) }])));
												v848 = add64(v649, splat64(4u64 as u64));
												v849 = ld_u32((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v672, v646), 8);
												v852 = add64(splat64(v168 as u64), mul64(sx64(v849), splat64(4u64 as u64)));
												sta_u32(v852, v672, add_r(v835, R([{ let r = 0usize; vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v843.0[r], vdupq_n_u32(31)))) }])));
												v857 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v672, 4);
												v859 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v672, v646), 8);
												{ let i = words1(iota(0)); stj_u16(v672, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v859.0[r])))) }]), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v862 = fla((fp as u64).wrapping_add(35586), 4);
												v863 = ld_u32((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v672, v646), 8);
												{ let i = words1(iota(0)); stj_u16(v672, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v863.0[r])))) }]), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v867 = add_r(splat(v194 as u32), v646);
												cpy(at(0u64.wrapping_add((v19 as u64)), v867, 4), at((fp as u64).wrapping_add(35584), iota(0), 4), &v672, 4);
												break 'b173;
											} else {
												break 'b173;
											}
										}
										v789 = v639.wrapping_add(v669);
										v790 = v638.wrapping_add(v674);
										v791 = any(&v8);
										if v791 {
											v875 = (((v641.wrapping_add((16i64 as i32)) as u16)) as i16);
											if v791 {
												if ((((((v875 as u16)) as i32)) < v198)) {
													(v637, v638, v639) = (v875, v790, v789);
													continue 'l132;
												} else {
													(v656, v657) = (v790, v789);
													break 'b133;
												}
											} else {
												(v656, v657) = (v790, v789);
												break 'b133;
											}
										} else {
											(v656, v657) = (v790, v789);
											break 'b133;
										}
									}
								} else {
									(v656, v657) = (0u32, 0u32);
									break 'b133;
								}
							}
							v658 = add_r(splat(v656 as u32), v179);
							(v885, v886) = (v8, v658);
							'l141: loop {
								'b164: {
									v887 = any(&v885);
									if v887 {
										v893 = clt_r(v886, splat(v238 as u32));
										v894 = and_r(v885, v893);
										v895 = any(&v894);
										if v895 {
											v901 = ld_u16((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v894, v886), 2);
											v902 = cat_w(v901, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v901); stj_u8(v894, splat(0u8 as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(0u32 as u32), v901, v894); for r in 0..1 { scatter_u32((0u64.wrapping_add((v168 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
											if v895 {
												v910 = add_r(v886, splat(16u32 as u32));
												(v885, v886) = (v894, v910);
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
								v890 = 255u32.min(v587.checked_div(2u32).unwrap_or(0));
								(v913, v914) = (v8, v658);
								'l176: loop {
									v915 = any(&v913);
									if v915 {
										v918 = clt_r(v914, splat(v890 as u32));
										v919 = and_r(v913, v918);
										v920 = any(&v919);
										if v920 {
											v923 = add_r(v914, splat(1u32 as u32));
											{ let i = words1(v923); stj_u16(v919, splat(0u16 as u32), |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v920 {
												v930 = add_r(v914, splat(16u32 as u32));
												(v913, v914) = (v919, v930);
												continue 'l176;
											} else {
												v634 = v657;
												break 'b125;
											}
										} else {
											v634 = v657;
											break 'b125;
										}
									} else {
										v634 = v657;
										break 'b125;
									}
								}
							}
						} else {
							v634 = 0u32;
							break 'b125;
						}
					}
					if v183 {
						'b153: {
							(((v115.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v148);
							(((v115.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v587);
							(((v115.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v634);
							(((v115.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v194);
							v941 = v115.wrapping_add(12u64);
							if v133 {
								v947 = 0u32;
								break 'b153;
							} else {
								v945 = (((v941 as u64)) as *const u32).read_unaligned();
								v947 = v945;
								break 'b153;
							}
						}
						(((v941 as u64)) as *mut u32).write_unaligned(v947.wrapping_add(v148));
						(((v115 as u64)) as *mut u32).write_unaligned(v118.wrapping_add(1u32));
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v581);
						if ((v587 > 0u32)) {
							{ let b = bits(&v182); let xs = words1(splat(1u32 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r | x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v182); let xs = words1(splat(v587 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v182); let xs = words1(splat(v148 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v182); let xs = words1(splat(v581 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42c94b66d6c2eba3(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<1>;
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
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v42: R<1>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v106: u32;
	let mut v107: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: u32;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v502: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v297: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v305: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v306: bool;
	let mut v320: bool;
	let mut v308: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: f32;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v335: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v353: R<1>;
	let mut v358: R<1>;
	let mut v363: R<1>;
	let mut v368: R<1>;
	let mut v372: R<1>;
	let mut v419: R<1>;
	let mut v374: R<1>;
	let mut v378: R<1>;
	let mut v383: R<1>;
	let mut v388: R<1>;
	let mut v393: R<1>;
	let mut v398: R<1>;
	let mut v403: R<1>;
	let mut v408: R<1>;
	let mut v413: R<1>;
	let mut v417: R<1>;
	let mut v498: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v440: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v450: R<1>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v462: R<1>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v471: u32;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	'b5: {
		v19 = R([vdupq_n_u32(u32::MAX); 1]);
		v20 = (*cx.argv.add(0) as u64);
		v21 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(15) as *const u32).read_unaligned();
		v42 = R([vdupq_n_u32(0); 1]);
		v65 = (((v20 as u64)) as *const u32).read_unaligned();
		v67 = (((v20.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v20.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v20.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v76 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v80 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v76 >= v80)) {
				return 4294967295;
			} else {
				v85 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v90 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v85 >= v90)) {
					return 4294967295;
				} else {
					v94 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v99 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v94 >= v99)) {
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
		v104 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v105 = iota(cx.lid0);
		v106 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v107 = and_r(v105, splat(0xffff));
		v110 = ((((v106 as u16)) as u32)).checked_div(v73).unwrap_or(0);
		v111 = v107;
		v112 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v113 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = { let w0 = words1(v115); let w1 = words1(splat(v116 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v119 = sub_r(v115, mul_r(v117, splat(v116 as u32)));
		v121 = add_r(mul_r(v119, splat(v67 as u32)), v117);
		v123 = (((v21.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v124 = clt_r(v115, splat(v65 as u32));
		v126 = and_r(v124, clt_r(v119, splat(v123 as u32)));
		v127 = v126;
		v128 = any(&v127);
		if v128 {
			'b15: {
				v130 = (v69 <= 8u32);
				if ((0u32 < v69)) {
					v139 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(0u64), v119);
					v142 = v139;
					break 'b15;
				} else {
					v142 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				if ((1u32 < v69)) {
					v146 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(32u64), v119);
					v149 = v146;
					break 'b21;
				} else {
					v149 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v153 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(64u64), v119);
					v156 = v153;
					break 'b24;
				} else {
					v156 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v160 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(96u64), v119);
					v163 = v160;
					break 'b27;
				} else {
					v163 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v167 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(128u64), v119);
					v170 = v167;
					break 'b30;
				} else {
					v170 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v174 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(160u64), v119);
					v177 = v174;
					break 'b33;
				} else {
					v177 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v181 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(192u64), v119);
					v184 = v181;
					break 'b36;
				} else {
					v184 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v188 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(224u64), v119);
					v191 = v188;
					break 'b39;
				} else {
					v191 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v193 = orr_r(v142, R([{ let r = 0usize; vshlq_u32(v149.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v195 = orr_r(v156, R([{ let r = 0usize; vshlq_u32(v163.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v197 = orr_r(v170, R([{ let r = 0usize; vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v199 = orr_r(v184, R([{ let r = 0usize; vshlq_u32(v191.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				if ((!v130)) {
					'b45: {
						if ((8u32 < v69)) {
							v221 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(256u64), v119);
							v224 = v221;
							break 'b45;
						} else {
							v224 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v228 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(288u64), v119);
							v231 = v228;
							break 'b51;
						} else {
							v231 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v235 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(320u64), v119);
							v238 = v235;
							break 'b57;
						} else {
							v238 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v242 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(352u64), v119);
							v245 = v242;
							break 'b65;
						} else {
							v245 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						if ((12u32 < v69)) {
							v249 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(384u64), v119);
							v252 = v249;
							break 'b74;
						} else {
							v252 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						if ((13u32 < v69)) {
							v256 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(416u64), v119);
							v259 = v256;
							break 'b82;
						} else {
							v259 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v263 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(448u64), v119);
							v266 = v263;
							break 'b88;
						} else {
							v266 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v270 = id68a1e9313477193(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(480u64), v119);
							v273 = v270;
							break 'b93;
						} else {
							v273 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v275 = orr_r(v224, R([{ let r = 0usize; vshlq_u32(v231.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v277 = orr_r(v238, R([{ let r = 0usize; vshlq_u32(v245.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v279 = orr_r(v252, R([{ let r = 0usize; vshlq_u32(v259.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v281 = orr_r(v266, R([{ let r = 0usize; vshlq_u32(v273.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					(v205, v206, v207, v208) = (v275, v277, v279, v281);
					break 'b44;
				} else {
					(v205, v206, v207, v208) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v209 = add_r(v117, splat(1u32 as u32));
			v213 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v209.0[r], v127.0[r]) }]);
			v217 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v117.0[r], v127.0[r]) }]);
			v218 = add_r(v217, v113);
			(v283, v284, v285, v286, v287) = (v127, v218, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v288 = any(&v283);
				if v288 {
					v291 = clt_r(v284, v213);
					v292 = and_r(v283, v291);
					v293 = any(&v292);
					if v293 {
						v297 = mul64(cat_w(v284, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v299 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v284.0[r], v292.0[r]) }]);
						v300 = v299;
						(v303, v304, v305) = (v292, 0u32, v300);
						'l56: loop {
							'b64: {
								v306 = any(&v303);
								if v306 {
									'b66: {
										v320 = (v304 < v71);
										if v320 {
											v325 = bsl_r(v303, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v305.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v320 { u32::MAX } else { 0 }));
											v328 = v325;
											break 'b66;
										} else {
											v328 = splat(if v320 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v329 = v328;
									v330 = and_r(v303, v329);
									v331 = any(&v330);
									if v331 {
										'b81: {
											v335 = R([{ let r = 0usize; vshlq_u32(v305.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]);
											v339 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v335.0[r], v330.0[r]) }]);
											v340 = add_r(v335, splat(1u32 as u32));
											v344 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v340.0[r], v330.0[r]) }]);
											v345 = and_r(v339, splat(65535u32 as u32));
											v346 = R([{ let r = 0usize; vshlq_u32(v339.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
											if v130 {
												v349 = R([{ let r = 0usize; vshlq_u32(v345.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
												v353 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v349, splat(0u32 as u32)), splat(1))), v193);
												v358 = orr_r(v353, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v349, splat(1u32 as u32)), splat(1))), v195));
												v363 = orr_r(v358, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v349, splat(2u32 as u32)), splat(1))), v197));
												v368 = orr_r(v363, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v349, splat(3u32 as u32)), splat(1))), v199));
												v372 = and_r(R([{ let r = 0usize; vshlq_u32(v368.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v345, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
												v419 = v372;
												break 'b81;
											} else {
												v374 = R([{ let r = 0usize; vshlq_u32(v345.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
												v378 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(0u32 as u32)), splat(1))), v193);
												v383 = orr_r(v378, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(1u32 as u32)), splat(1))), v195));
												v388 = orr_r(v383, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(2u32 as u32)), splat(1))), v197));
												v393 = orr_r(v388, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(3u32 as u32)), splat(1))), v199));
												v398 = orr_r(v393, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(4u32 as u32)), splat(1))), v205));
												v403 = orr_r(v398, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(5u32 as u32)), splat(1))), v206));
												v408 = orr_r(v403, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(6u32 as u32)), splat(1))), v207));
												v413 = orr_r(v408, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(7u32 as u32)), splat(1))), v208));
												v417 = and_r(R([{ let r = 0usize; vshlq_u32(v413.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v345, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
												v419 = v417;
												break 'b81;
											}
										}
										'b87: {
											v420 = ceq_r(v346, splat(1u32 as u32));
											v421 = clt_r(v419, v344);
											v422 = and_r(v420, splat(1));
											v424 = and_r(v422, and_r(v421, splat(1)));
											v425 = ceq_r(v346, splat(0u32 as u32));
											v426 = ceq_r(v419, v344);
											v427 = and_r(v425, splat(1));
											v431 = cne_r(orr_r(v424, and_r(v427, and_r(v426, splat(1)))), R([vdupq_n_u32(0); 1]));
											v433 = ceq_r(v346, splat(2u32 as u32));
											v434 = and_r(v330, v433);
											v435 = any(&v434);
											if v435 {
												v440 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v344, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v442 = and_r(v419, splat(0xffff));
												v443 = clt_r(v442, splat(512u32 as u32));
												v444 = v443;
												v445 = and_r(v434, v444);
												v450 = lda_u32(add64(v440, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v442.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v445);
												v456 = bsl_r(v434, and_r(v443, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v450.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v442, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v431);
												v459 = v456;
												break 'b87;
											} else {
												v459 = v431;
												break 'b87;
											}
										}
										v462 = add_r(v335, sub_r(splat(3u32 as u32), and_r(v459, splat(1))));
										v466 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v462.0[r], v330.0[r]) }]);
										v469 = bsl_r(v330, v466, v305);
										if v331 {
											v471 = v304.wrapping_add(1u32);
											(v303, v304, v305) = (v330, v471, v469);
											continue 'l56;
										} else {
											v308 = v469;
											break 'b64;
										}
									} else {
										v308 = v305;
										break 'b64;
									}
								} else {
									v308 = v305;
									break 'b64;
								}
							}
							'b73: {
								v309 = v308;
								v311 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v309.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
								v312 = and_r(v292, v311);
								v313 = f32::from_bits(2143289344u32 as u32);
								v314 = bsl_r(v312, splat(v313.to_bits()), v286);
								v315 = bsl_r(v312, splat(v313.to_bits()), v287);
								v316 = orr_r(v285, v312);
								v317 = bic_r(v292, v316);
								v318 = any(&v317);
								if v318 {
									v476 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v309, splat((1i64 as i32) as u32)));
									v478 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v284.0[r], v317.0[r]) }]);
									v479 = mul_r(splat(2u32 as u32), v476);
									v483 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v479.0[r], v317.0[r]) }]);
									v484 = R([{ let r = 0usize; vfmaq_f32_bits(v478.0[r], v483.0[r], v315.0[r]) }]);
									v485 = bsl_r(v317, v484, v315);
									v486 = add_r(v479, splat(1u32 as u32));
									v490 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v486.0[r], v317.0[r]) }]);
									v491 = R([{ let r = 0usize; vfmaq_f32_bits(v478.0[r], v490.0[r], v314.0[r]) }]);
									v492 = bsl_r(v317, v491, v314);
									(v495, v496) = (v492, v485);
									break 'b73;
								} else {
									(v495, v496) = (v314, v315);
									break 'b73;
								}
							}
							if v318 {
								v498 = add_r(v284, splat(v73 as u32));
								(v283, v284, v285, v286, v287) = (v317, v498, v316, v495, v496);
								continue 'l46;
							} else {
								(v134, v135) = (v496, v495);
								break 'b14;
							}
						}
					} else {
						(v134, v135) = (v287, v286);
						break 'b14;
					}
				} else {
					(v134, v135) = (v287, v286);
					break 'b14;
				}
			}
		} else {
			(v134, v135) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v502 = mul_r(splat((2i64 as i32) as u32), v107);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(v502), splat64(4u64 as u64))), v134);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v502, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v135);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(576) as *mut u32).write_unaligned(v73);
	(st.add(592) as *mut u32).write_unaligned(v110);
	(st.add(608) as *mut R<1>).write_unaligned(v112);
	(st.add(672) as *mut R<1>).write_unaligned(v113);
	(st.add(736) as *mut R<1>).write_unaligned(v121);
	(st.add(800) as *mut R<1>).write_unaligned(v126);
	(st.add(864) as *mut R<1>).write_unaligned(v127);
	(st.add(928) as *mut bool).write_unaligned(v128);
	(st.add(944) as *mut R<1>).write_unaligned(v134);
	(st.add(1008) as *mut R<1>).write_unaligned(v135);
	return 1;
}

/// `rowBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4480f8831394cd40(cx: Cx, k: R<1>) {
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
			v64 = { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v61); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
			v66 = mul_r(({ let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v61); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }), splat(8u32 as u32));
			v69 = add64(splat64(v7 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v71 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u32, v66.0[r], v61.0[r]) }]);
			v73 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u32, v66.0[r], v61.0[r]) }]);
			v75 = clt_r(v64, v73);
			v76 = and_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v80 = mul_r(splat(32u32 as u32), v64);
				v81 = { let w0 = words1(v80); let w1 = words1(v71); let mut _o = [0u32; 16]; let mut _m = bits(&v76); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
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
								v108 = if900bf1c7beef82e(cx, fp.wrapping_add(11264), v100, v69, v90);
								v110 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v107.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
								v111 = bic_r(v100, v110);
								v113 = R([{ let r = 0usize; vshlq_u32(v108.0[r], vreinterpretq_s32_u32(vandq_u32(v107.0[r], vdupq_n_u32(31)))) }]);
								v119 = bsl_r(v100, orr_r(v89, bsl_r(v111, R([{ let r = 0usize; vshlq_u32(v108.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v107).0[r], vdupq_n_u32(31))))) }]), v113)), v89);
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
			{ let v: R<1> = v84; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v12 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v61.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46ce42479cde7f09(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ice3c53223bebc63e(cx, k, st),
		1 => iaca8be8138c7b2a6(cx, k, st),
		_ => 4294967295,
	}
}

/// `markCodesKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4829e459b5a0076a(cx: Cx) {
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
		v52 = R([{ let r = 0usize; load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v46.0[r]) }]);
		v54 = clt_r(v52, splat(v12 as u32));
		v55 = bic_r(v46, v54);
		v56 = bsl_r(v55, splat(v12 as u32), v52);
		{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(1u32 as u32), v56, v46); for r in 0..1 { scatter_u32((0u64.wrapping_add((v4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `scanFlatTreesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i531618317ec86241(cx: Cx, k: R<1>) {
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

/// `markCodesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5681e2b0b6519994(cx: Cx, k: R<1>) {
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
		v53 = R([{ let r = 0usize; load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v47.0[r]) }]);
		v55 = clt_r(v53, splat(v12 as u32));
		v56 = bic_r(v47, v55);
		v57 = bsl_r(v56, splat(v12 as u32), v53);
		{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(1u32 as u32), v57, v47); for r in 0..1 { scatter_u32((0u64.wrapping_add((v4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `fixupBucketsBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i572417f676b49534(cx: Cx, k: R<1>) {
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
	let mut v12: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v90: u32;
	let mut v96: u32;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: u32;
	let mut v132: u64;
	let mut v134: u16;
	let mut v135: u32;
	let mut v137: u16;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v150: R<2>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: R<1>;
	let mut v160: i32;
	let mut v161: i32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: i32;
	let mut v168: i32;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: i32;
	let mut v175: i32;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v212: u64;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v234: u32;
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
		v12 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v2 as u64)) as *const u32).read_unaligned();
		v28 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v11 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v11.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v11.wrapping_add((((v12.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
		v63 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v70 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v71 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v72 = v70.wrapping_mul(v71);
			v76 = v72;
			break 'b12;
		} else {
			v74 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v76 = v74;
			break 'b12;
		}
	}
	v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v77 >= v26)) {
		return;
	} else {
		v81 = (v77 as u64);
		v82 = v81.wrapping_mul(28u64);
		v83 = v4.wrapping_add(v82);
		v85 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v85 != 0u32)) {
			return;
		} else {
			v90 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v90 == 0u32)) {
				return;
			} else {
				v96 = (((v7.wrapping_add(v81.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					return;
				} else {
					v102 = (((v3.wrapping_add(v82).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v104 = cge_r(v63, splat(v102 as u32));
					v105 = and_r(v1, v104);
					v106 = bic_r(v1, v105);
					v107 = any(&v106);
					if v107 {
						v109 = v77.wrapping_mul(v30);
						v113 = v8.wrapping_add((((v109.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v114 = (v109 as u64);
						v116 = v9.wrapping_add(v114.wrapping_mul(12u64));
						v120 = v10.wrapping_add((((v109.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v121 = v114.wrapping_mul(2u64);
						v122 = v5.wrapping_add(v121);
						v123 = v6.wrapping_add(v121);
						v124 = R([{ let r = 0usize; vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
						v125 = R([{ let r = 0usize; vshlq_u32(v124.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
						v127 = R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v124, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))) }]);
						if v107 {
							if ((v64 < v96)) {
								v130 = v64;
								'l27: loop {
									'b30: {
										v132 = ((v130 as u64)).wrapping_mul(2u64);
										v134 = (((v122.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v135 = (v134 as u32);
										v137 = (((v123.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v138 = (v137 as u32);
										v140 = ceq_r(v63, splat(0u32 as u32));
										v141 = and_r(v106, v140);
										v142 = any(&v141);
										if v142 {
											v150 = fla((fp as u64).wrapping_add(14848), 12);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), [(v116.wrapping_add((((v134 as u64)).wrapping_mul(12u64))) as u64); 16], &v141, 12);
											v157 = v116.wrapping_add((((v137 as u64)).wrapping_mul(12u64)));
											v158 = v157.wrapping_add(0u64);
											v159 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v160 = (((fp as u64).wrapping_add(14848).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v161 = (((v158 as u64)) as *const i32).read_unaligned();
											(((v158 as u64)) as *mut i32).write_unaligned(v161.wrapping_sub(v160));
											v164 = v157.wrapping_add(4u64);
											v165 = fla((fp as u64).wrapping_add(14852), 12);
											v166 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v167 = (((fp as u64).wrapping_add(14852).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v168 = (((v164 as u64)) as *const i32).read_unaligned();
											(((v164 as u64)) as *mut i32).write_unaligned(v168.wrapping_sub(v167));
											v171 = v157.wrapping_add(8u64);
											v172 = fla((fp as u64).wrapping_add(14856), 12);
											v173 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v174 = (((fp as u64).wrapping_add(14856).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v175 = (((v171 as u64)) as *const i32).read_unaligned();
											(((v171 as u64)) as *mut i32).write_unaligned(v175.wrapping_sub(v174));
											break 'b30;
										} else {
											break 'b30;
										}
									}
									'b35: {
										v180 = v135.wrapping_mul(v32);
										v181 = add_r(splat(v180 as u32), v125);
										v185 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v120 as u64))) as *const u32, v181.0[r], v106.0[r]) }]);
										v188 = ceq_r(and_r(v185, v127), splat(0u32 as u32));
										v189 = and_r(v106, v188);
										v190 = bic_r(v106, v189);
										v191 = bic_r(v190, v105);
										v192 = any(&v191);
										if v192 {
											v194 = fla((fp as u64).wrapping_add(14848), 12);
											v196 = add_r(splat(v135.wrapping_mul(v102) as u32), v63);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v113 as u64)), v196, 12), &v191, 12);
											v201 = fla((fp as u64).wrapping_add(14856), 12);
											v202 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v204 = cne_r(v202, splat((0i64 as i32) as u32));
											v205 = and_r(v191, v204);
											v206 = any(&v205);
											if v206 {
												v212 = v113.wrapping_add((((v138.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v215 = add64(splat64(v212 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
												v216 = add64(v215, splat64(0u64 as u64));
												v217 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v218 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v218, v217), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v221 = add64(v215, splat64(4u64 as u64));
												v222 = fla((fp as u64).wrapping_add(14852), 12);
												v223 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v224 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v224, v223), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v227 = add64(v215, splat64(8u64 as u64));
												v228 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
												v229 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v229, v228), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												break 'b35;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									if v107 {
										v234 = v130.wrapping_add(v76);
										if v107 {
											if ((v234 < v96)) {
												v130 = v234;
												continue 'l27;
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
			}
		}
	}
}

