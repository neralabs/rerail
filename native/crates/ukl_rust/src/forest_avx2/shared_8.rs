//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `predictForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie88500b7c83b247f(cx: Cx) {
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
								v174 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v170, ((v172 as u16)), v123);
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
								v188 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v184, ((v186 as u16)), v123);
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
								v203 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v199, ((v201 as u16)), v123);
								v204 = v203;
								v207 = v204;
								break 'b49;
							} else {
								v207 = splat(0u32 as u32);
								break 'b49;
							}
						}
						'b62: {
							{ let v = v207; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v134, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v209 = fla((fp as u64).wrapping_add(18432), 4);
							if ((3u32 < v61)) {
								v215 = v16.wrapping_add((((3u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v217 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v219 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v215, ((v217 as u16)), v123);
								v220 = v219;
								v223 = v220;
								break 'b62;
							} else {
								v223 = splat(0u32 as u32);
								break 'b62;
							}
						}
						'b75: {
							{ let v = v223; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v134, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							if ((4u32 < v61)) {
								v230 = v16.wrapping_add((((4u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v232 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v234 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v230, ((v232 as u16)), v123);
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
								v248 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v244, ((v246 as u16)), v123);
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
								v262 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v258, ((v260 as u16)), v123);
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
								v276 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v272, ((v274 as u16)), v123);
								v277 = v276;
								v280 = v277;
								break 'b96;
							} else {
								v280 = splat(0u32 as u32);
								break 'b96;
							}
						}
						v283 = bsl_r(v134, orr_r(v178, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v284 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r))));
						v285 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r))));
						v288 = bsl_r(v134, orr_r(v284, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v285.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v291 = bsl_r(v134, orr_r(v238, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v252.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v294 = bsl_r(v134, orr_r(v266, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v280.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						if ((!v127)) {
							'b101: {
								v297 = fla((fp as u64).wrapping_add(19712), 4);
								if ((8u32 < v61)) {
									v304 = v16.wrapping_add((((8u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v306 = (((v17.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v308 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v304, ((v306 as u16)), v123);
									v309 = v308;
									v312 = v309;
									break 'b101;
								} else {
									v312 = splat(0u32 as u32);
									break 'b101;
								}
							}
							'b104: {
								{ let v = v312; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v134, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								if ((9u32 < v61)) {
									v319 = v16.wrapping_add((((9u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v321 = (((v17.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v323 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v319, ((v321 as u16)), v123);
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
									v337 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v333, ((v335 as u16)), v123);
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
									v351 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v347, ((v349 as u16)), v123);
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
									v365 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v361, ((v363 as u16)), v123);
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
									v379 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v375, ((v377 as u16)), v123);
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
									v393 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v389, ((v391 as u16)), v123);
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
									v407 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v134, v403, ((v405 as u16)), v123);
									v408 = v407;
									v411 = v408;
									break 'b122;
								} else {
									v411 = splat(0u32 as u32);
									break 'b122;
								}
							}
							v412 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r))));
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
					{ let v = v426; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v430 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
					v431 = v430;
					v432 = v427;
					v433 = { let v = words1(v431); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v435 = v433;
					{ let v = v158; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v438 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
					v440 = { let v = words1(v438); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v442 = v440;
					{ let v = v159; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v445 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
					v447 = { let v = words1(v445); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v449 = v447;
					{ let v = v160; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v452 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
					v454 = { let v = words1(v452); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v456 = v454;
					if ((!v127)) {
						{ let v = v161; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v462 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
						v464 = { let v = words1(v462); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v466 = v464;
						{ let v = v162; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v469 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
						v471 = { let v = words1(v469); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v473 = v471;
						{ let v = v163; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v476 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
						v478 = { let v = words1(v476); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v480 = v478;
						{ let v = v164; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v483 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
						v485 = { let v = words1(v483); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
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
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v148 = fla((fp as u64).wrapping_add(18432), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
												{ let v = v523; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v550, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
												v557 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r))));
												v558 = mul_r(v557, splat(2u32 as u32));
												v562 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v550, v558), 8);
												v563 = v18.wrapping_add(8u64);
												v564 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r))));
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
													{ let v = v576; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v550, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
													v582 = fla((fp as u64).wrapping_add(24576), 4);
													{ let v = v141; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v550, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
													v584 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
													v585 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v584.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v589 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(0u32 as u32)), splat(1))), v138);
													v594 = orr_r(v589, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(1u32 as u32)), splat(1))), v139));
													v599 = orr_r(v594, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(2u32 as u32)), splat(1))), v140));
													v602 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(3u32 as u32)), splat(1)));
													v603 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r))));
													v605 = orr_r(v599, and_r(v602, v603));
													v606 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
													v610 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v605.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v606, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v613 = v610;
													break 'b82;
												} else {
													if v128 {
														v631 = fla((fp as u64).wrapping_add(23552), 4);
														{ let v = v576; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v550, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v633 = fla((fp as u64).wrapping_add(24576), 4);
														{ let v = v141; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v550, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v635 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
														v636 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v635.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
														v640 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(0u32 as u32)), splat(1))), v138);
														v645 = orr_r(v640, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(1u32 as u32)), splat(1))), v139));
														v650 = orr_r(v645, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(2u32 as u32)), splat(1))), v140));
														v653 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(3u32 as u32)), splat(1)));
														v654 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r))));
														v656 = orr_r(v650, and_r(v653, v654));
														v661 = orr_r(v656, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(4u32 as u32)), splat(1))), v142));
														v666 = orr_r(v661, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(5u32 as u32)), splat(1))), v143));
														v671 = orr_r(v666, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(6u32 as u32)), splat(1))), v144));
														v676 = orr_r(v671, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(7u32 as u32)), splat(1))), v145));
														v677 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
														v681 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v676.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v677, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
														v613 = v681;
														break 'b82;
													} else {
														v686 = add64(splat64(v16 as u64), mul64(cat_w(mul_r(v576, splat(v67 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v690 = i26b0281e6bbe8f25(cx, fp.wrapping_add(23552), v550, v686, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v570.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v123);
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
									{ let v = splat(v532.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v531, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									{ let v = splat(v532.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v531, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v535 = orr_r(v505, v531);
									v536 = bic_r(v527, v535);
									v537 = bic_r(v536, v116);
									v538 = any(&v537);
									if v538 {
										v733 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v528, splat((1i64 as i32) as u32)));
										v734 = fla((fp as u64).wrapping_add(19712), 4);
										v736 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v504.0[r], v537.0[r])));
										{ let v = v736; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v537, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v741 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v537, v733), 8);
										v742 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r))));
										v744 = (lo::<1, 2>(v741));
										v745 = fla((fp as u64).wrapping_add(23552), 4);
										{ let v = v744; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v537, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v747 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
										v748 = v747;
										v749 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r))));
										v750 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v742.0[r], v748.0[r], v749.0[r])));
										{ let v = v750; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v537, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v752 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r))));
										{ let v = ((lo::<1, 2>(shr64(v741, (32u64 as u32) % 64)))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v537, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v757 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
										v758 = v757;
										v759 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r))));
										v760 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v752.0[r], v758.0[r], v759.0[r])));
										{ let v = v760; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v537, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
							v777 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r))));
							v778 = fla((fp as u64).wrapping_add(23552), 4);
							{ let v = v777; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v780 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
							v781 = fla((fp as u64).wrapping_add(24576), 4);
							{ let v = v780; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v783 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r))));
							v784 = v783;
							v785 = v784;
							v786 = (v776 as u32);
							v787 = { let v = words1(v785); let l = words1(splat(v786 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v787; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v790 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r))));
							v791 = v790;
							v792 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v792.0[r], v791.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v795 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r))));
							{ let v = v795; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v797 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
							{ let v = v797; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v799 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r))));
							v800 = v799;
							v802 = { let v = words1(v800); let l = words1(splat(v786 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v802; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v805 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r))));
							v806 = v805;
							v807 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v807.0[r], v806.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v117, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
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
				v834 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r))));
				{ let i = words1(v830); stj_u32(v814, v834, |j| ((0u64.wrapping_add((v24 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v836 = add_r(v830, splat(1u32 as u32));
				v839 = add64(splat64(v24 as u64), mul64(cat_w(v836, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v840 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r))));
				{ let i = words1(v836); stj_u32(v814, v840, |j| ((0u64.wrapping_add((v24 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

/// `numericBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea781259d1f052ff(cx: Cx) {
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
	let mut v53: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v70: R<1>;
	let mut v77: bool;
	let mut v83: bool;
	let mut v79: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v81: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v110: u32;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 1]);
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
	v52 = bic_r(v2, v51);
	v53 = any(&v52);
	if v53 {
		'b15: {
			v55 = cat_w(v49, R([vdupq_n_u32(0); 1]));
			v58 = ld_u64((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v52, v49), 8);
			v60 = add64(splat64(v6 as u64), mul64(v55, splat64(4u64 as u64)));
			v63 = eq64(v58, splat64(((9223372036854775808u64 as i64)) as u64));
			v64 = bic_r(v52, v63);
			v65 = any(&v64);
			if v65 {
				(v73, v74, v75, v76) = (v64, 0u32, splat(0u32 as u32), splat(v16 as u32));
				'l14: loop {
					'b20: {
						v77 = any(&v73);
						if v77 {
							'b21: {
								v83 = (v74 < 32u32);
								if v83 {
									v87 = bsl_r(v73, clt_r(v75, v76), splat(if v83 { u32::MAX } else { 0 }));
									v90 = v87;
									break 'b21;
								} else {
									v90 = splat(if v83 { u32::MAX } else { 0 });
									break 'b21;
								}
							}
							v91 = v90;
							v92 = and_r(v73, v91);
							v93 = any(&v92);
							if v93 {
								v96 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v75, v76).0[r], vdupq_n_s32(-1))));
								v100 = ld_u64((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v92, v96), 8);
								v102 = lt64s(v100, v58);
								v103 = and_r(v92, v102);
								v104 = bic_r(v92, v102);
								v106 = bsl_r(v103, add_r(v96, splat(1u32 as u32)), v75);
								v107 = bsl_r(v104, v96, v76);
								if v93 {
									v110 = v74.wrapping_add(1u32);
									(v73, v74, v75, v76) = (v92, v110, v106, v107);
									continue 'l14;
								} else {
									v79 = v106;
									break 'b20;
								}
							} else {
								v79 = v75;
								break 'b20;
							}
						} else {
							v79 = v75;
							break 'b20;
						}
					}
					v81 = bsl_r(v64, add_r(splat(v18 as u32), v79), splat(0u32 as u32));
					v70 = v81;
					break 'b15;
				}
			} else {
				v70 = splat(0u32 as u32);
				break 'b15;
			}
		}
		{ let v: R<1> = v70; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v52.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaa06ed917ed45da(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v131: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v517: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: u32;
	let mut v311: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v312: bool;
	let mut v326: bool;
	let mut v314: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: f32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v249: R<2>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v487: R<1>;
	let mut v488: R<2>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v339: R<2>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v363: R<1>;
	let mut v368: R<1>;
	let mut v373: R<1>;
	let mut v378: R<1>;
	let mut v382: R<1>;
	let mut v429: R<1>;
	let mut v384: R<1>;
	let mut v388: R<1>;
	let mut v393: R<1>;
	let mut v398: R<1>;
	let mut v403: R<1>;
	let mut v408: R<1>;
	let mut v413: R<1>;
	let mut v418: R<1>;
	let mut v423: R<1>;
	let mut v427: R<1>;
	let mut v513: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v450: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v460: R<1>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v482: u32;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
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
		v112 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v113 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = { let w0 = words1(v115); let w1 = words1(splat(v116 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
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
				v131 = fla((fp as u64).wrapping_add(19200), 4);
				if ((0u32 < v69)) {
					v140 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(0u64), v119);
					v143 = v140;
					break 'b15;
				} else {
					v143 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				{ let v = v143; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v127, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				if ((1u32 < v69)) {
					v148 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(32u64), v119);
					v151 = v148;
					break 'b21;
				} else {
					v151 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v155 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(64u64), v119);
					v158 = v155;
					break 'b24;
				} else {
					v158 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v162 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(96u64), v119);
					v165 = v162;
					break 'b27;
				} else {
					v165 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v169 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(128u64), v119);
					v172 = v169;
					break 'b30;
				} else {
					v172 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v176 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(160u64), v119);
					v179 = v176;
					break 'b33;
				} else {
					v179 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v183 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(192u64), v119);
					v186 = v183;
					break 'b36;
				} else {
					v186 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v190 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(224u64), v119);
					v193 = v190;
					break 'b39;
				} else {
					v193 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v194 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(8 * r))));
				v196 = orr_r(v194, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v151.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v198 = orr_r(v158, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v165.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v200 = orr_r(v172, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v179.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v202 = orr_r(v186, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				if ((!v130)) {
					'b45: {
						if ((8u32 < v69)) {
							v224 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(256u64), v119);
							v227 = v224;
							break 'b45;
						} else {
							v227 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v231 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(288u64), v119);
							v234 = v231;
							break 'b51;
						} else {
							v234 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v238 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(320u64), v119);
							v241 = v238;
							break 'b57;
						} else {
							v241 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v245 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(352u64), v119);
							v248 = v245;
							break 'b65;
						} else {
							v248 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						v249 = fla((fp as u64).wrapping_add(24320), 4);
						if ((12u32 < v69)) {
							v253 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(384u64), v119);
							v256 = v253;
							break 'b74;
						} else {
							v256 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						{ let v = v256; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v127, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						if ((13u32 < v69)) {
							v261 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(416u64), v119);
							v264 = v261;
							break 'b82;
						} else {
							v264 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v268 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(448u64), v119);
							v271 = v268;
							break 'b88;
						} else {
							v271 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v275 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v127, v21.wrapping_add(480u64), v119);
							v278 = v275;
							break 'b93;
						} else {
							v278 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v280 = orr_r(v227, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v282 = orr_r(v241, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v248.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v283 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r))));
					v285 = orr_r(v283, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v264.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v287 = orr_r(v271, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v278.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(v208, v209, v210, v211) = (v280, v282, v285, v287);
					break 'b44;
				} else {
					(v208, v209, v210, v211) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v212 = add_r(v117, splat(1u32 as u32));
			v216 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v212.0[r], v127.0[r])));
			v220 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v117.0[r], v127.0[r])));
			v221 = add_r(v220, v113);
			(v289, v290, v291, v292, v293) = (v127, v221, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v294 = any(&v289);
				if v294 {
					v297 = clt_r(v290, v216);
					v298 = and_r(v289, v297);
					v299 = any(&v298);
					if v299 {
						v303 = mul64(cat_w(v290, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v305 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v290.0[r], v298.0[r])));
						v306 = v305;
						(v309, v310, v311) = (v298, 0u32, v306);
						'l56: loop {
							'b64: {
								v312 = any(&v309);
								if v312 {
									'b66: {
										v326 = (v310 < v71);
										if v326 {
											v331 = bsl_r(v309, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v311.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v326 { u32::MAX } else { 0 }));
											v334 = v331;
											break 'b66;
										} else {
											v334 = splat(if v326 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v335 = v334;
									v336 = and_r(v309, v335);
									v337 = any(&v336);
									if v337 {
										'b81: {
											v339 = fla((fp as u64).wrapping_add(24320), 4);
											{ let v = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v311.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v336, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
											v344 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r))));
											v348 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v344.0[r], v336.0[r])));
											v349 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r))));
											v350 = add_r(v349, splat(1u32 as u32));
											v354 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v350.0[r], v336.0[r])));
											v355 = and_r(v348, splat(65535u32 as u32));
											v356 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v348.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v130 {
												v359 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v355.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v363 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v359, splat(0u32 as u32)), splat(1))), v196);
												v368 = orr_r(v363, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v359, splat(1u32 as u32)), splat(1))), v198));
												v373 = orr_r(v368, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v359, splat(2u32 as u32)), splat(1))), v200));
												v378 = orr_r(v373, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v359, splat(3u32 as u32)), splat(1))), v202));
												v382 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v378.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v355, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v429 = v382;
												break 'b81;
											} else {
												v384 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v355.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v388 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(0u32 as u32)), splat(1))), v196);
												v393 = orr_r(v388, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(1u32 as u32)), splat(1))), v198));
												v398 = orr_r(v393, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(2u32 as u32)), splat(1))), v200));
												v403 = orr_r(v398, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(3u32 as u32)), splat(1))), v202));
												v408 = orr_r(v403, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(4u32 as u32)), splat(1))), v208));
												v413 = orr_r(v408, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(5u32 as u32)), splat(1))), v209));
												v418 = orr_r(v413, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(6u32 as u32)), splat(1))), v210));
												v423 = orr_r(v418, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(7u32 as u32)), splat(1))), v211));
												v427 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v423.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v355, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v429 = v427;
												break 'b81;
											}
										}
										'b87: {
											v430 = ceq_r(v356, splat(1u32 as u32));
											v431 = clt_r(v429, v354);
											v432 = and_r(v430, splat(1));
											v434 = and_r(v432, and_r(v431, splat(1)));
											v435 = ceq_r(v356, splat(0u32 as u32));
											v436 = ceq_r(v429, v354);
											v437 = and_r(v435, splat(1));
											v441 = cne_r(orr_r(v434, and_r(v437, and_r(v436, splat(1)))), R([vdupq_n_u32(0); 1]));
											v443 = ceq_r(v356, splat(2u32 as u32));
											v444 = and_r(v336, v443);
											v445 = any(&v444);
											if v445 {
												v450 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v354, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v452 = and_r(v429, splat(0xffff));
												v453 = clt_r(v452, splat(512u32 as u32));
												v454 = v453;
												v455 = and_r(v444, v454);
												v460 = lda_u32(add64(v450, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v452.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v455);
												v466 = bsl_r(v444, and_r(v453, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v460.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v452, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v441);
												v469 = v466;
												break 'b87;
											} else {
												v469 = v441;
												break 'b87;
											}
										}
										v470 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r))));
										v473 = add_r(v470, sub_r(splat(3u32 as u32), and_r(v469, splat(1))));
										v477 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v473.0[r], v336.0[r])));
										v480 = bsl_r(v336, v477, v311);
										if v337 {
											v482 = v310.wrapping_add(1u32);
											(v309, v310, v311) = (v336, v482, v480);
											continue 'l56;
										} else {
											v314 = v480;
											break 'b64;
										}
									} else {
										v314 = v311;
										break 'b64;
									}
								} else {
									v314 = v311;
									break 'b64;
								}
							}
							'b73: {
								v315 = v314;
								v317 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v315.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v318 = and_r(v298, v317);
								v319 = f32::from_bits(2143289344u32 as u32);
								v320 = bsl_r(v318, splat(v319.to_bits()), v292);
								v321 = bsl_r(v318, splat(v319.to_bits()), v293);
								v322 = orr_r(v291, v318);
								v323 = bic_r(v298, v322);
								v324 = any(&v323);
								if v324 {
									v487 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v315, splat((1i64 as i32) as u32)));
									v488 = fla((fp as u64).wrapping_add(24320), 4);
									v490 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v290.0[r], v323.0[r])));
									{ let v = v490; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v323, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v492 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r))));
									v493 = mul_r(splat(2u32 as u32), v487);
									v497 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v493.0[r], v323.0[r])));
									v498 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v492.0[r], v497.0[r], v321.0[r])));
									v499 = bsl_r(v323, v498, v321);
									v500 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r))));
									v501 = add_r(v493, splat(1u32 as u32));
									v505 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v501.0[r], v323.0[r])));
									v506 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v500.0[r], v505.0[r], v320.0[r])));
									v507 = bsl_r(v323, v506, v320);
									(v510, v511) = (v507, v499);
									break 'b73;
								} else {
									(v510, v511) = (v320, v321);
									break 'b73;
								}
							}
							if v324 {
								v513 = add_r(v290, splat(v73 as u32));
								(v289, v290, v291, v292, v293) = (v323, v513, v322, v510, v511);
								continue 'l46;
							} else {
								(v135, v136) = (v511, v510);
								break 'b14;
							}
						}
					} else {
						(v135, v136) = (v293, v292);
						break 'b14;
					}
				} else {
					(v135, v136) = (v293, v292);
					break 'b14;
				}
			}
		} else {
			(v135, v136) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v517 = mul_r(splat((2i64 as i32) as u32), v107);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(v517), splat64(4u64 as u64))), v135);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v517, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v136);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(320) as *mut u32).write_unaligned(v73);
	(st.add(336) as *mut u32).write_unaligned(v110);
	(st.add(352) as *mut R<1>).write_unaligned(v112);
	(st.add(384) as *mut R<1>).write_unaligned(v113);
	(st.add(416) as *mut R<1>).write_unaligned(v121);
	(st.add(448) as *mut R<1>).write_unaligned(v126);
	(st.add(480) as *mut R<1>).write_unaligned(v127);
	(st.add(512) as *mut bool).write_unaligned(v128);
	(st.add(528) as *mut R<1>).write_unaligned(v135);
	(st.add(560) as *mut R<1>).write_unaligned(v136);
	return 1;
}

/// `fixupBucketsBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee6330b0aa9b1dbf(cx: Cx, k: R<1>) {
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
						v124 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v125 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v127 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v124, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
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
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), [(v116.wrapping_add((((v134 as u64)).wrapping_mul(12u64))) as u64); 8], &v141, 12);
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
										v185 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v120 as u64))) as *const u32, v181.0[r], v106.0[r])));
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

/// `initBatchTreesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1b1cc177fad6715(cx: Cx, k: R<1>) {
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
				{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v106.0[r]); } }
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
				{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v123 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v120.0[r]); } }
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
			{ let f = l64(v143); core::ptr::copy(f[first(&v133) & 7] as *const u8, (v147 as u64) as *mut u8, 12); }
			v150 = v11.wrapping_add(v84.wrapping_mul(12u64));
			{ let f = l64(v143); core::ptr::copy(f[first(&v133) & 7] as *const u8, (v150 as u64) as *mut u8, 12); }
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
			{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v133) & 7] as *const u8, (v169 as u64) as *mut u8, 28); }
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

/// `clearBucketsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4f351f509355bfc(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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
	let mut v62: R<1>;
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
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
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
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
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
					v139 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v140 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v139.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v142 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v139, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
					if ((v63 < v110)) {
						v145 = v63;
						(st.add(16) as *mut R<1>).write_unaligned(v0);
						(st.add(48) as *mut u32).write_unaligned(v31);
						(st.add(64) as *mut u32).write_unaligned(v75);
						(st.add(80) as *mut u32).write_unaligned(v110);
						(st.add(96) as *mut u32).write_unaligned(v116);
						(st.add(112) as *mut u64).write_unaligned(v117);
						(st.add(128) as *mut u64).write_unaligned(v129);
						(st.add(144) as *mut u64).write_unaligned(v132);
						(st.add(160) as *mut u64).write_unaligned(v136);
						(st.add(176) as *mut u64).write_unaligned(v138);
						(st.add(192) as *mut R<1>).write_unaligned(v140);
						(st.add(224) as *mut R<1>).write_unaligned(v142);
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

/// `clearBucketsBatchKernel`'s region 2 (Split(186, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6af572ab30a0b25(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v31: u32;
	let mut v75: u32;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v128: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: u32;
	let mut v170: R<2>;
	let mut v174: R<1>;
	let mut v62: R<1>;
	let mut v0: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v198: u32;
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v0 = R([vdupq_n_u32(u32::MAX); 1]);
	v31 = (st.add(368) as *const u32).read_unaligned();
	v75 = (st.add(384) as *const u32).read_unaligned();
	v109 = (st.add(400) as *const u32).read_unaligned();
	v115 = (st.add(416) as *const u32).read_unaligned();
	v116 = (st.add(432) as *const u64).read_unaligned();
	v128 = (st.add(448) as *const u64).read_unaligned();
	v131 = (st.add(464) as *const u64).read_unaligned();
	v135 = (st.add(480) as *const u64).read_unaligned();
	v137 = (st.add(496) as *const u64).read_unaligned();
	v139 = (st.add(512) as *const R<1>).read_unaligned();
	v141 = (st.add(544) as *const R<1>).read_unaligned();
	v144 = (st.add(576) as *const u32).read_unaligned();
	v170 = (st.add(592) as *const R<2>).read_unaligned();
	v174 = (st.add(656) as *const R<1>).read_unaligned();
	'b3: {
		v190 = and_r(v174, ceq_r(and_r(v62, splat(31u32 as u32)), splat(0u32 as u32)));
		v191 = any(&v190);
		if v191 {
			{ let a = l64(v170); let xs = words1(mvn_r(v141)); let ys = [0; 8]; let b = bits(&v190); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_and((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	(st.add(368) as *mut u32).write_unaligned(v31);
	(st.add(384) as *mut u32).write_unaligned(v75);
	(st.add(400) as *mut u32).write_unaligned(v109);
	(st.add(416) as *mut u32).write_unaligned(v115);
	(st.add(432) as *mut u64).write_unaligned(v116);
	(st.add(448) as *mut u64).write_unaligned(v128);
	(st.add(464) as *mut u64).write_unaligned(v131);
	(st.add(480) as *mut u64).write_unaligned(v135);
	(st.add(496) as *mut u64).write_unaligned(v137);
	(st.add(512) as *mut R<1>).write_unaligned(v139);
	(st.add(544) as *mut R<1>).write_unaligned(v141);
	(st.add(576) as *mut u32).write_unaligned(v144);
	return 3;
}

/// `scanFlatTreesKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbf7e7eff850f64e(cx: Cx) {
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
	let mut v49: bool;
	let mut v35: u32;
	let mut v40: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v80: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 1]);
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
	v48 = bic_r(v0, v47);
	v49 = any(&v48);
	if v49 {
		if v49 {
			if ((0u32 < v14)) {
				(v53, v54, v55, v56) = (0u32, 0u32, 0u32, 0u32);
				'l16: loop {
					v59 = v2.wrapping_add((((v53 as u64)).wrapping_mul(32u64)));
					(((v59 as u64)) as *mut u32).write_unaligned(v54);
					(((v59.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v55);
					(((v59.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v56);
					v66 = (((v59.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v67 = v54.wrapping_add(v66);
					v69 = (((v59.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v70 = v55.wrapping_add(v69);
					v72 = (((v59.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v73 = v56.wrapping_add(v72);
					if v49 {
						v80 = v53.wrapping_add(1u32);
						if v49 {
							if ((v80 < v14)) {
								(v53, v54, v55, v56) = (v80, v67, v70, v73);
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

/// `predictValuesForestKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffa5b8e1a3f72954(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ieaa06ed917ed45da(cx, st),
		1 => i0f44858567eca6af(cx, st),
		_ => 4294967295,
	}
}

