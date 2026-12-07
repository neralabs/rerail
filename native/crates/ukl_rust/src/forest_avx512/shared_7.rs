//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `bestSplitAndAssignBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibebef6628b2a4a3a(cx: Cx, k: R<1>) {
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

/// `numericBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic336b00137d90646(cx: Cx, k: R<1>) {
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
								v97 = R([{ let r = 0usize; vshlq_u32(add_r(v76, v77).0[r], vdupq_n_s32(-1)) }]);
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
		{ let v: R<1> = v71; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v53.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `decompressRowsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic539ba0edeca5b90(cx: Cx, k: R<1>) {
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
		v7 = k;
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
					v148 = lo::<1, 2>(sub64(v142, cat_w(R([{ let r = 0usize; vshlq_u32(v144.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1]))));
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
						v200 = R([{ let r = 0usize; vfmulq_f32_bits(R([{ let r = 0usize; vcvtq_f32_u32_bits(v196.0[r]) }]).0[r], splat(v44.to_bits()).0[r]) }]);
						v204 = v200;
						break 'b35;
					} else {
						if ((v42 == (2i64 as i32))) {
							v230 = v196;
							v204 = v230;
							break 'b35;
						} else {
							if ((v42 == (1i64 as i32))) {
								v237 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v10 as u64))) as *const u32, v196.0[r], v136.0[r]) }]);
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
					{ let v = v191; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v136, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					{ let v = v205; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v136, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					{ let v = and_r(v208, splat(1)); stj_u8(v136, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v216 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v136, 12);
					v219 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v221 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v223 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
					v224 = bsl_r(v136, v219, v129);
					v225 = bsl_r(v136, v221, v130);
					v226 = bsl_r(v136, v223, v131);
					if ((v46 != 0u32)) {
						v244 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v11 as u64))) as *const u32, v224.0[r], v136.0[r]) }]);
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
				v256 = R([{ let r = 0usize; vfmaq_f32_bits(eor_r(v225, splat(0x8000_0000u32)).0[r], v250.0[r], v225.0[r]) }]);
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v256, v251, v136); for r in 0..1 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v258 = add_r(v251, splat(1u32 as u32));
				v261 = add64(splat64(v12 as u64), mul64(cat_w(v258, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (R([{ let r = 0usize; vfmulq_f32_bits(v225.0[r], v250.0[r]) }]), v258, v136); for r in 0..1 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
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

/// `countFlatTreesBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf7b09ff21857371(cx: Cx, k: R<1>) {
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

/// `emitFlatTreesBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3b987c0502bb3d1(cx: Cx, k: R<1>) {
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
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v80: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u32;
	let mut v107: u64;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: i32;
	let mut v123: f32;
	let mut v124: u64;
	let mut v125: i32;
	let mut v127: f32;
	let mut v128: f32;
	let mut v129: u32;
	let mut v133: u64;
	let mut v136: u32;
	let mut v141: u64;
	let mut v144: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: u32;
	let mut v173: i32;
	let mut v174: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v179: u32;
	let mut v181: u8;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u8;
	let mut v185: u32;
	let mut v191: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v197: i16;
	let mut v201: u32;
	let mut v203: u16;
	let mut v206: u8;
	let mut v209: u8;
	let mut v210: u64;
	let mut v211: i16;
	let mut v212: u32;
	let mut v225: u32;
	let mut v226: u32;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u32;
	let mut v231: u32;
	let mut v263: u32;
	let mut v234: u32;
	let mut v235: u32;
	let mut v442: u64;
	let mut v443: u64;
	let mut v445: u64;
	let mut v448: u32;
	let mut v450: u64;
	let mut v452: u64;
	let mut v454: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: i32;
	let mut v222: u32;
	let mut v267: u64;
	let mut v272: u32;
	let mut v274: bool;
	let mut v236: u32;
	let mut v237: u32;
	let mut v238: u32;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u64;
	let mut v247: u64;
	let mut v249: u64;
	let mut v251: u64;
	let mut v253: u64;
	let mut v257: u64;
	let mut v458: u64;
	let mut v459: i16;
	let mut v476: bool;
	let mut v477: u32;
	let mut v223: bool;
	let mut v278: u32;
	let mut v286: i32;
	let mut v298: i32;
	let mut v289: u64;
	let mut v292: u32;
	let mut v294: u8;
	let mut v464: u64;
	let mut v467: u64;
	let mut v469: i16;
	let mut v470: u32;
	let mut v471: u64;
	let mut v472: u32;
	let mut v276: u32;
	let mut v300: u64;
	let mut v302: u64;
	let mut v304: u32;
	let mut v310: u64;
	let mut v317: u64;
	let mut v479: u32;
	let mut v480: i16;
	let mut v482: u32;
	let mut v485: u64;
	let mut v486: u64;
	let mut v488: u64;
	let mut v489: u32;
	let mut v531: u64;
	let mut v532: u64;
	let mut v537: u64;
	let mut v542: u32;
	let mut v544: u32;
	let mut v545: u32;
	let mut v546: u32;
	let mut v547: u64;
	let mut v548: i32;
	let mut v550: f32;
	let mut v551: u64;
	let mut v552: i32;
	let mut v554: f32;
	let mut v555: f32;
	let mut v556: u32;
	let mut v559: u64;
	let mut v565: u64;
	let mut v571: u64;
	let mut v321: i16;
	let mut v338: bool;
	let mut v339: u32;
	let mut v494: u64;
	let mut v495: i16;
	let mut v326: u64;
	let mut v329: u64;
	let mut v331: i16;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v500: u64;
	let mut v501: i16;
	let mut v341: u32;
	let mut v342: i16;
	let mut v344: u32;
	let mut v347: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v351: u32;
	let mut v398: u64;
	let mut v399: u64;
	let mut v404: u64;
	let mut v409: u32;
	let mut v411: u32;
	let mut v412: u32;
	let mut v413: u32;
	let mut v414: u64;
	let mut v415: i32;
	let mut v417: f32;
	let mut v418: u64;
	let mut v419: i32;
	let mut v421: f32;
	let mut v422: f32;
	let mut v423: u32;
	let mut v426: u64;
	let mut v432: u64;
	let mut v435: u64;
	let mut v506: u64;
	let mut v507: i32;
	let mut v508: u64;
	let mut v509: i32;
	let mut v356: u64;
	let mut v357: i16;
	let mut v514: u64;
	let mut v515: i32;
	let mut v516: u64;
	let mut v517: i32;
	let mut v362: u64;
	let mut v363: i16;
	let mut v522: u64;
	let mut v523: i32;
	let mut v524: u64;
	let mut v525: i32;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: i32;
	let mut v372: u64;
	let mut v373: i32;
	let mut v380: u64;
	let mut v381: i32;
	let mut v382: u64;
	let mut v383: i32;
	let mut v389: u64;
	let mut v390: i32;
	let mut v391: u64;
	let mut v392: i32;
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
		v44 = false;
		v45 = (((v7 as u64)) as *const u32).read_unaligned();
		v47 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
			v52 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v56 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v52 >= v56)) {
				return;
			} else {
				v61 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v66 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v61 >= v66)) {
					return;
				} else {
					v70 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v75 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v70 >= v75)) {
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
	v80 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v80 >= v45)) {
		return;
	} else {
		v84 = (fp as u64).wrapping_add(14080);
		v85 = (v80 as u64);
		v87 = v15.wrapping_add(v85.wrapping_mul(32u64));
		core::ptr::copy((v87 as u64) as *const u8, (v84 as u64) as *mut u8, 32);
		v89 = (fp as u64).wrapping_add(14108);
		v90 = (((v89 as u64)) as *const u32).read_unaligned();
		if ((((v90 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v99 = v15.wrapping_add((((v80.checked_div(v47).unwrap_or(0).wrapping_mul(v47) as u64)).wrapping_mul(32u64)));
			v100 = (((v99 as u64)) as *const u32).read_unaligned();
			v102 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v84 as u64)) as *const u32).read_unaligned();
			v106 = v105.wrapping_sub(v100);
			v107 = (fp as u64).wrapping_add(14088);
			v108 = (((v107 as u64)) as *const u32).read_unaligned();
			v109 = v108.wrapping_sub(v102);
			v110 = (fp as u64).wrapping_add(14096);
			v111 = (((v110 as u64)) as *const u32).read_unaligned();
			v112 = v111.wrapping_sub(v104);
			v113 = (fp as u64).wrapping_add(14084);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			if ((v114 == 0u32)) {
				v117 = (fp as u64).wrapping_add(17152);
				v119 = v10.wrapping_add(v85.wrapping_mul(12u64));
				core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 12);
				v121 = (((v117 as u64)) as *const i32).read_unaligned();
				v123 = (((v121 as f32)) * f32::from_bits(813694976u32));
				v124 = (fp as u64).wrapping_add(17156);
				v125 = (((v124 as u64)) as *const i32).read_unaligned();
				v127 = (((v125 as f32)) * f32::from_bits(813694976u32));
				v128 = (v123 + v127);
				v129 = (((v107 as u64)) as *const u32).read_unaligned();
				v133 = v17.wrapping_add((((v129.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v133 as u64)) as *mut f32).write_unaligned(((v123 / v128)));
				v136 = (((v107 as u64)) as *const u32).read_unaligned();
				v141 = v17.wrapping_add((((v136.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v141 as u64)) as *mut f32).write_unaligned(((v127 / v128)));
				v144 = v87.wrapping_add(24u64);
				(((v144 as u64)) as *mut i32).write_unaligned(((((v109 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v150 = (fp as u64).wrapping_add(17152);
				v152 = v9.wrapping_add(v85.wrapping_mul(28u64));
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 28);
				v157 = v11.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(8u64)));
				v158 = (((v150 as u64)) as *const u32).read_unaligned();
				v159 = v26.wrapping_add(0u64);
				v161 = (((v157.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v159 as u64)) as *mut u32).write_unaligned(v161);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v170, v171, v172, v173, v174) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b27: {
						v175 = v170.wrapping_sub(1u32);
						v176 = (v175 as u64);
						v177 = v176.wrapping_mul(4u64);
						v179 = (((v26.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
						v181 = (((v28.wrapping_add(v176) as u64)) as *const u8).read_unaligned();
						v182 = (v181 as u32);
						v183 = v29.wrapping_add(v176);
						v184 = (((v183 as u64)) as *const u8).read_unaligned();
						v185 = (v184 as u32);
						if ((v185 == 0u32)) {
							'b24: {
								v191 = (fp as u64).wrapping_add(21248);
								v192 = (v179 as u64);
								v194 = v12.wrapping_add(v192.wrapping_mul(40u64));
								core::ptr::copy((v194 as u64) as *const u8, (v191 as u64) as *mut u8, 40);
								v196 = (fp as u64).wrapping_add(21252);
								v197 = (((v196 as u64)) as *const i16).read_unaligned();
								v201 = (((v8.wrapping_add((((v197 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v203 = (((v201 & 65535u32)) as u16);
								v206 = (((v201.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v209 = (((v201.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v210 = (fp as u64).wrapping_add(21254);
								v211 = (((v210 as u64)) as *const i16).read_unaligned();
								v212 = (v211 as u32);
								if ((((v209 as u32)) == 2u32)) {
									v225 = v112.wrapping_add(v171);
									v226 = (((v110 as u64)) as *const u32).read_unaligned();
									v228 = v226.wrapping_add(v171).wrapping_mul(16u32);
									v229 = (fp as u64).wrapping_add(21284);
									v230 = (((v229 as u64)) as *const u32).read_unaligned();
									v231 = v230.wrapping_mul(16u32);
									v263 = 0u32;
									'l23: loop {
										'b39: {
											v267 = v18.wrapping_add((((v228.wrapping_add(v263) as u64)).wrapping_mul(4u64)));
											v272 = (((v13.wrapping_add((((v231.wrapping_add(v263) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v267 as u64)) as *mut u32).write_unaligned(v272);
											v274 = any(&v6);
											if v274 {
												v278 = v263.wrapping_add(1u32);
												if v274 {
													if ((v278 < 16u32)) {
														v263 = v278;
														continue 'l23;
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										}
										v276 = v171.wrapping_add(1u32);
										(v234, v235) = (v225, v276);
										break 'b24;
									}
								} else {
									(v234, v235) = (v212, v171);
									break 'b24;
								}
							}
							'b40: {
								v236 = v172.wrapping_add(1u32);
								v237 = (((v84 as u64)) as *const u32).read_unaligned();
								v238 = v237.wrapping_add(v172);
								v241 = (((v106.wrapping_add(v172) as i32)) as u32);
								v242 = (fp as u64).wrapping_add(24576);
								core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 16);
								(((v242 as u64)) as *mut u16).write_unaligned(v203);
								v245 = (fp as u64).wrapping_add(24578);
								(((v245 as u64)) as *mut u8).write_unaligned(v206);
								v247 = (fp as u64).wrapping_add(24579);
								(((v247 as u64)) as *mut u8).write_unaligned(v209);
								v249 = (fp as u64).wrapping_add(24580);
								(((v249 as u64)) as *mut u32).write_unaligned(v234);
								v251 = (fp as u64).wrapping_add(24584);
								(((v251 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v253 = (fp as u64).wrapping_add(24588);
								(((v253 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v257 = v16.wrapping_add((((v238 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v242 as u64) as *const u8, (v257 as u64) as *mut u8, 16);
								(((v27.wrapping_add(v177) as u64)) as *mut u32).write_unaligned(v238);
								if ((v170 == 1u32)) {
									v286 = (v241 as i32);
									v298 = v286;
									break 'b40;
								} else {
									v289 = (v175.wrapping_sub(1u32) as u64);
									v292 = (((v27.wrapping_add(v289.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									v294 = (((v29.wrapping_add(v289) as u64)) as *const u8).read_unaligned();
									if ((((v294 as u32)) == 1u32)) {
										v310 = v16.wrapping_add((((v292 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										(((v310 as u64)) as *mut i32).write_unaligned(((v241 as i32)));
										v298 = v173;
										break 'b40;
									} else {
										v317 = v16.wrapping_add((((v292 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										(((v317 as u64)) as *mut i32).write_unaligned(((v241 as i32)));
										v298 = v173;
										break 'b40;
									}
								}
							}
							'b58: {
								(((v183 as u64)) as *mut u8).write_unaligned(1u8);
								v300 = (fp as u64).wrapping_add(25344);
								v302 = v14.wrapping_add(v192.wrapping_mul(4u64));
								core::ptr::copy((v302 as u64) as *const u8, (v300 as u64) as *mut u8, 4);
								v304 = v182.wrapping_add(1u32);
								if ((v304 < v158)) {
									v321 = (((v300 as u64)) as *const i16).read_unaligned();
									if ((((v321 as i32)) >= (0i64 as i32))) {
										v326 = (fp as u64).wrapping_add(26112);
										v329 = v157.wrapping_add((((v304 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v329 as u64) as *const u8, (v326 as u64) as *mut u8, 8);
										v331 = (((v300 as u64)) as *const i16).read_unaligned();
										v332 = (v331 as u32);
										v333 = (fp as u64).wrapping_add(26116);
										v334 = (((v333 as u64)) as *const u32).read_unaligned();
										if ((v332 < v334)) {
											v341 = (((v326 as u64)) as *const u32).read_unaligned();
											v342 = (((v300 as u64)) as *const i16).read_unaligned();
											v344 = v341.wrapping_add(((v342 as u32)));
											v347 = v12.wrapping_add((((v344 as u64)).wrapping_mul(40u64)));
											v348 = (fp as u64).wrapping_add(28160);
											core::ptr::copy((v347 as u64) as *const u8, (v348 as u64) as *mut u8, 40);
											v350 = (fp as u64).wrapping_add(28192);
											v351 = (((v350 as u64)) as *const u32).read_unaligned();
											if ((v351 == 0u32)) {
												(v338, v339) = (false, v344);
												break 'b58;
											} else {
												v356 = (fp as u64).wrapping_add(28164);
												v357 = (((v356 as u64)) as *const i16).read_unaligned();
												if ((((v357 as i32)) < (0i64 as i32))) {
													(v338, v339) = (false, v344);
													break 'b58;
												} else {
													v362 = (fp as u64).wrapping_add(28166);
													v363 = (((v362 as u64)) as *const i16).read_unaligned();
													if ((((v363 as i32)) < (0i64 as i32))) {
														(v338, v339) = (false, v344);
														break 'b58;
													} else {
														v368 = any(&v6);
														if v368 {
															v370 = (fp as u64).wrapping_add(28176);
															v371 = (((v370 as u64)) as *const i32).read_unaligned();
															v372 = (fp as u64).wrapping_add(28188);
															v373 = (((v372 as u64)) as *const i32).read_unaligned();
															if ((v371.wrapping_add(v373) == (0i64 as i32))) {
																(v338, v339) = (false, v344);
																break 'b58;
															} else {
																if v368 {
																	v380 = (fp as u64).wrapping_add(28168);
																	v381 = (((v380 as u64)) as *const i32).read_unaligned();
																	v382 = (fp as u64).wrapping_add(28180);
																	v383 = (((v382 as u64)) as *const i32).read_unaligned();
																	if ((v381.wrapping_add(v383) == (0i64 as i32))) {
																		(v338, v339) = (false, v344);
																		break 'b58;
																	} else {
																		v389 = (fp as u64).wrapping_add(28172);
																		v390 = (((v389 as u64)) as *const i32).read_unaligned();
																		v391 = (fp as u64).wrapping_add(28184);
																		v392 = (((v391 as u64)) as *const i32).read_unaligned();
																		if ((v390.wrapping_add(v392) == (0i64 as i32))) {
																			(v338, v339) = (false, v344);
																			break 'b58;
																		} else {
																			(v338, v339) = (true, v344);
																			break 'b58;
																		}
																	}
																} else {
																	(v338, v339) = (v44, v344);
																	break 'b58;
																}
															}
														} else {
															(v338, v339) = (v44, v344);
															break 'b58;
														}
													}
												}
											}
										} else {
											(v338, v339) = (false, 0u32);
											break 'b58;
										}
									} else {
										(v338, v339) = (false, 0u32);
										break 'b58;
									}
								} else {
									(v338, v339) = (false, 0u32);
									break 'b58;
								}
							}
							if v338 {
								v398 = (v170 as u64);
								v399 = v398.wrapping_mul(4u64);
								(((v26.wrapping_add(v399) as u64)) as *mut u32).write_unaligned(v339);
								(((v27.wrapping_add(v399) as u64)) as *mut u32).write_unaligned(0u32);
								v404 = v28.wrapping_add(v398);
								(((v404 as u64)) as *mut u8).write_unaligned(((v304 as u8)));
								(((v29.wrapping_add(v398) as u64)) as *mut u8).write_unaligned(0u8);
								v409 = v170.wrapping_add(1u32);
								(v218, v219, v220, v221, v222) = (v409, v235, v236, v298, v174);
								break 'b27;
							} else {
								v411 = v174.wrapping_add(1u32);
								v412 = (((v107 as u64)) as *const u32).read_unaligned();
								v413 = v412.wrapping_add(v174);
								v414 = (fp as u64).wrapping_add(21256);
								v415 = (((v414 as u64)) as *const i32).read_unaligned();
								v417 = (((v415 as f32)) * f32::from_bits(813694976u32));
								v418 = (fp as u64).wrapping_add(21260);
								v419 = (((v418 as u64)) as *const i32).read_unaligned();
								v421 = (((v419 as f32)) * f32::from_bits(813694976u32));
								v422 = (v417 + v421);
								v423 = v413.wrapping_mul(2u32);
								v426 = v17.wrapping_add((((v423 as u64)).wrapping_mul(4u64)));
								(((v426 as u64)) as *mut f32).write_unaligned(((v417 / v422)));
								v432 = v17.wrapping_add((((v423.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v432 as u64)) as *mut f32).write_unaligned(((v421 / v422)));
								v435 = v257.wrapping_add(8u64);
								(((v435 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v218, v219, v220, v221, v222) = (v170, v235, v236, v298, v411);
								break 'b27;
							}
						} else {
							if ((v185 == 1u32)) {
								'b34: {
									v442 = (fp as u64).wrapping_add(21248);
									v443 = (v179 as u64);
									v445 = v12.wrapping_add(v443.wrapping_mul(40u64));
									core::ptr::copy((v445 as u64) as *const u8, (v442 as u64) as *mut u8, 40);
									v448 = (((v27.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
									(((v183 as u64)) as *mut u8).write_unaligned(2u8);
									v450 = (fp as u64).wrapping_add(24576);
									v452 = v14.wrapping_add(v443.wrapping_mul(4u64));
									core::ptr::copy((v452 as u64) as *const u8, (v450 as u64) as *mut u8, 4);
									v454 = v182.wrapping_add(1u32);
									if ((v454 < v158)) {
										v458 = (fp as u64).wrapping_add(24578);
										v459 = (((v458 as u64)) as *const i16).read_unaligned();
										if ((((v459 as i32)) >= (0i64 as i32))) {
											v464 = (fp as u64).wrapping_add(25344);
											v467 = v157.wrapping_add((((v454 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v467 as u64) as *const u8, (v464 as u64) as *mut u8, 8);
											v469 = (((v458 as u64)) as *const i16).read_unaligned();
											v470 = (v469 as u32);
											v471 = (fp as u64).wrapping_add(25348);
											v472 = (((v471 as u64)) as *const u32).read_unaligned();
											if ((v470 < v472)) {
												v479 = (((v464 as u64)) as *const u32).read_unaligned();
												v480 = (((v458 as u64)) as *const i16).read_unaligned();
												v482 = v479.wrapping_add(((v480 as u32)));
												v485 = v12.wrapping_add((((v482 as u64)).wrapping_mul(40u64)));
												v486 = (fp as u64).wrapping_add(28160);
												core::ptr::copy((v485 as u64) as *const u8, (v486 as u64) as *mut u8, 40);
												v488 = (fp as u64).wrapping_add(28192);
												v489 = (((v488 as u64)) as *const u32).read_unaligned();
												if ((v489 == 0u32)) {
													(v476, v477) = (false, v482);
													break 'b34;
												} else {
													v494 = (fp as u64).wrapping_add(28164);
													v495 = (((v494 as u64)) as *const i16).read_unaligned();
													if ((((v495 as i32)) < (0i64 as i32))) {
														(v476, v477) = (false, v482);
														break 'b34;
													} else {
														v500 = (fp as u64).wrapping_add(28166);
														v501 = (((v500 as u64)) as *const i16).read_unaligned();
														if ((((v501 as i32)) < (0i64 as i32))) {
															(v476, v477) = (false, v482);
															break 'b34;
														} else {
															v506 = (fp as u64).wrapping_add(28176);
															v507 = (((v506 as u64)) as *const i32).read_unaligned();
															v508 = (fp as u64).wrapping_add(28188);
															v509 = (((v508 as u64)) as *const i32).read_unaligned();
															if ((v507.wrapping_add(v509) == (0i64 as i32))) {
																(v476, v477) = (false, v482);
																break 'b34;
															} else {
																v514 = (fp as u64).wrapping_add(28168);
																v515 = (((v514 as u64)) as *const i32).read_unaligned();
																v516 = (fp as u64).wrapping_add(28180);
																v517 = (((v516 as u64)) as *const i32).read_unaligned();
																if ((v515.wrapping_add(v517) == (0i64 as i32))) {
																	(v476, v477) = (false, v482);
																	break 'b34;
																} else {
																	v522 = (fp as u64).wrapping_add(28172);
																	v523 = (((v522 as u64)) as *const i32).read_unaligned();
																	v524 = (fp as u64).wrapping_add(28184);
																	v525 = (((v524 as u64)) as *const i32).read_unaligned();
																	if ((v523.wrapping_add(v525) == (0i64 as i32))) {
																		(v476, v477) = (false, v482);
																		break 'b34;
																	} else {
																		(v476, v477) = (true, v482);
																		break 'b34;
																	}
																}
															}
														}
													}
												}
											} else {
												(v476, v477) = (false, 0u32);
												break 'b34;
											}
										} else {
											(v476, v477) = (false, 0u32);
											break 'b34;
										}
									} else {
										(v476, v477) = (false, 0u32);
										break 'b34;
									}
								}
								if v476 {
									v531 = (v170 as u64);
									v532 = v531.wrapping_mul(4u64);
									(((v26.wrapping_add(v532) as u64)) as *mut u32).write_unaligned(v477);
									(((v27.wrapping_add(v532) as u64)) as *mut u32).write_unaligned(0u32);
									v537 = v28.wrapping_add(v531);
									(((v537 as u64)) as *mut u8).write_unaligned(((v454 as u8)));
									(((v29.wrapping_add(v531) as u64)) as *mut u8).write_unaligned(0u8);
									v542 = v170.wrapping_add(1u32);
									(v218, v219, v220, v221, v222) = (v542, v171, v172, v173, v174);
									break 'b27;
								} else {
									v544 = v174.wrapping_add(1u32);
									v545 = (((v107 as u64)) as *const u32).read_unaligned();
									v546 = v545.wrapping_add(v174);
									v547 = (fp as u64).wrapping_add(21268);
									v548 = (((v547 as u64)) as *const i32).read_unaligned();
									v550 = (((v548 as f32)) * f32::from_bits(813694976u32));
									v551 = (fp as u64).wrapping_add(21272);
									v552 = (((v551 as u64)) as *const i32).read_unaligned();
									v554 = (((v552 as f32)) * f32::from_bits(813694976u32));
									v555 = (v550 + v554);
									v556 = v546.wrapping_mul(2u32);
									v559 = v17.wrapping_add((((v556 as u64)).wrapping_mul(4u64)));
									(((v559 as u64)) as *mut f32).write_unaligned(((v550 / v555)));
									v565 = v17.wrapping_add((((v556.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v565 as u64)) as *mut f32).write_unaligned(((v554 / v555)));
									v571 = v16.wrapping_add((((v448 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v571 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v218, v219, v220, v221, v222) = (v170, v171, v172, v173, v544);
									break 'b27;
								}
							} else {
								(v218, v219, v220, v221, v222) = (v175, v171, v172, v173, v174);
								break 'b27;
							}
						}
					}
					'b49: {
						v223 = any(&v6);
						if v223 {
							if ((v218 > 0u32)) {
								(v170, v171, v172, v173, v174) = (v218, v219, v220, v221, v222);
								continue 'l16;
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					(((v87.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v221);
					return;
				}
			}
		}
	}
}

