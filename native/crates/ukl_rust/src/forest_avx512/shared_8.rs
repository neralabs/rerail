//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `predictForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9336b7071187e41(cx: Cx) {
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
								v174 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v170, ((v172 as u16)), v123);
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
								v188 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v184, ((v186 as u16)), v123);
								v189 = v188;
								v192 = v189;
								break 'b38;
							} else {
								v192 = splat(0u32 as u32);
								break 'b38;
							}
						}
						'b49: {
							v193 = fla((cx.fp as u64).wrapping_add(18176), 4);
							if ((2u32 < v61)) {
								v199 = v16.wrapping_add((((2u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v201 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v203 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v199, ((v201 as u16)), v123);
								v204 = v203;
								v207 = v204;
								break 'b49;
							} else {
								v207 = splat(0u32 as u32);
								break 'b49;
							}
						}
						'b62: {
							{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = v207; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v134.0[r], v.0[r], o)); } }
							v209 = fla((cx.fp as u64).wrapping_add(18432), 4);
							if ((3u32 < v61)) {
								v215 = v16.wrapping_add((((3u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v217 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v219 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v215, ((v217 as u16)), v123);
								v220 = v219;
								v223 = v220;
								break 'b62;
							} else {
								v223 = splat(0u32 as u32);
								break 'b62;
							}
						}
						'b75: {
							{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = v223; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v134.0[r], v.0[r], o)); } }
							if ((4u32 < v61)) {
								v230 = v16.wrapping_add((((4u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v232 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v234 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v230, ((v232 as u16)), v123);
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
								v248 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v244, ((v246 as u16)), v123);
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
								v262 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v258, ((v260 as u16)), v123);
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
								v276 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v272, ((v274 as u16)), v123);
								v277 = v276;
								v280 = v277;
								break 'b96;
							} else {
								v280 = splat(0u32 as u32);
								break 'b96;
							}
						}
						v283 = bsl_r(v134, orr_r(v178, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v284 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(16 * r))));
						v285 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(16 * r))));
						v288 = bsl_r(v134, orr_r(v284, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v285.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v291 = bsl_r(v134, orr_r(v238, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v252.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v294 = bsl_r(v134, orr_r(v266, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v280.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						if ((!v127)) {
							'b101: {
								v297 = fla((cx.fp as u64).wrapping_add(19712), 4);
								if ((8u32 < v61)) {
									v304 = v16.wrapping_add((((8u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v306 = (((v17.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v308 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v304, ((v306 as u16)), v123);
									v309 = v308;
									v312 = v309;
									break 'b101;
								} else {
									v312 = splat(0u32 as u32);
									break 'b101;
								}
							}
							'b104: {
								{ let p = ((cx.fp as u64).wrapping_add(19712)) as *mut u32; let v: R<1> = v312; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v134.0[r], v.0[r], o)); } }
								if ((9u32 < v61)) {
									v319 = v16.wrapping_add((((9u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v321 = (((v17.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v323 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v319, ((v321 as u16)), v123);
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
									v337 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v333, ((v335 as u16)), v123);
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
									v351 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v347, ((v349 as u16)), v123);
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
									v365 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v361, ((v363 as u16)), v123);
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
									v379 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v375, ((v377 as u16)), v123);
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
									v393 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v389, ((v391 as u16)), v123);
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
									v407 = i2985ce3425c6b7eb(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v403, ((v405 as u16)), v123);
									v408 = v407;
									v411 = v408;
									break 'b122;
								} else {
									v411 = splat(0u32 as u32);
									break 'b122;
								}
							}
							v412 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(16 * r))));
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
					v428 = fla((cx.fp as u64).wrapping_add(23552), 4);
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v426; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
					v430 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
					v431 = v430;
					v432 = v427;
					v433 = { let v = words1(v431); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v435 = v433;
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v158; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
					v438 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
					v440 = { let v = words1(v438); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v442 = v440;
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v159; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
					v445 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
					v447 = { let v = words1(v445); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v449 = v447;
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v160; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
					v452 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
					v454 = { let v = words1(v452); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v456 = v454;
					if ((!v127)) {
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v161; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
						v462 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
						v464 = { let v = words1(v462); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v466 = v464;
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v162; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
						v469 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
						v471 = { let v = words1(v469); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v473 = v471;
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v163; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
						v476 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
						v478 = { let v = words1(v476); let l = words1(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v480 = v478;
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v164; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
						v483 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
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
			v146 = fla((cx.fp as u64).wrapping_add(18176), 4);
			{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
			v148 = fla((cx.fp as u64).wrapping_add(18432), 4);
			{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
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
												v553 = fla((cx.fp as u64).wrapping_add(19712), 4);
												{ let p = ((cx.fp as u64).wrapping_add(19712)) as *mut u32; let v: R<1> = v523; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
												v557 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(16 * r))));
												v558 = mul_r(v557, splat(2u32 as u32));
												v562 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v550, v558), 8);
												v563 = v18.wrapping_add(8u64);
												v564 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(16 * r))));
												v565 = mul_r(v564, splat(2u32 as u32));
												v569 = ld_u64((0u64.wrapping_add((v563 as u64))) as *const u8, ix_on(v550, v565), 8);
												v570 = lo::<1, 2>(v562);
												v572 = lo::<1, 2>(shr64(v562, (32u64 as u32) % 64));
												v573 = lo::<1, 2>(v569);
												v575 = lo::<1, 2>(shr64(v569, (32u64 as u32) % 64));
												v576 = and_r(v570, splat(65535u32 as u32));
												v577 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v570.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v127 {
													v580 = fla((cx.fp as u64).wrapping_add(23552), 4);
													{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v576; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
													v582 = fla((cx.fp as u64).wrapping_add(24576), 4);
													{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v141; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
													v584 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
													v585 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v584.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v589 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(0u32 as u32)), splat(1))), v138);
													v594 = orr_r(v589, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(1u32 as u32)), splat(1))), v139));
													v599 = orr_r(v594, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(2u32 as u32)), splat(1))), v140));
													v602 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v585, splat(3u32 as u32)), splat(1)));
													v603 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(16 * r))));
													v605 = orr_r(v599, and_r(v602, v603));
													v606 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
													v610 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v605.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v606, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v613 = v610;
													break 'b82;
												} else {
													if v128 {
														v631 = fla((cx.fp as u64).wrapping_add(23552), 4);
														{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v576; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
														v633 = fla((cx.fp as u64).wrapping_add(24576), 4);
														{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v141; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
														v635 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
														v636 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v635.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
														v640 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(0u32 as u32)), splat(1))), v138);
														v645 = orr_r(v640, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(1u32 as u32)), splat(1))), v139));
														v650 = orr_r(v645, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(2u32 as u32)), splat(1))), v140));
														v653 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(3u32 as u32)), splat(1)));
														v654 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(16 * r))));
														v656 = orr_r(v650, and_r(v653, v654));
														v661 = orr_r(v656, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(4u32 as u32)), splat(1))), v142));
														v666 = orr_r(v661, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(5u32 as u32)), splat(1))), v143));
														v671 = orr_r(v666, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(6u32 as u32)), splat(1))), v144));
														v676 = orr_r(v671, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v636, splat(7u32 as u32)), splat(1))), v145));
														v677 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
														v681 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v676.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v677, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
														v613 = v681;
														break 'b82;
													} else {
														v686 = add64(splat64(v16 as u64), mul64(cat_w(mul_r(v576, splat(v67 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v690 = i445bf51bda385124(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v550, v686, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v570.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v123);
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
									{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = splat(v532.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v531.0[r], v.0[r], o)); } }
									{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = splat(v532.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v531.0[r], v.0[r], o)); } }
									v535 = orr_r(v505, v531);
									v536 = bic_r(v527, v535);
									v537 = bic_r(v536, v116);
									v538 = any(&v537);
									if v538 {
										v733 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v528, splat((1i64 as i32) as u32)));
										v734 = fla((cx.fp as u64).wrapping_add(19712), 4);
										v736 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v504.0[r], v537.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(19712)) as *mut u32; let v: R<1> = v736; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
										v741 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v537, v733), 8);
										v742 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(16 * r))));
										v744 = (lo::<1, 2>(v741));
										v745 = fla((cx.fp as u64).wrapping_add(23552), 4);
										{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v744; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
										v747 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
										v748 = v747;
										v749 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(16 * r))));
										v750 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v742.0[r], v748.0[r], v749.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = v750; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
										v752 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(16 * r))));
										{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = ((lo::<1, 2>(shr64(v741, (32u64 as u32) % 64)))); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
										v757 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
										v758 = v757;
										v759 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(16 * r))));
										v760 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v752.0[r], v758.0[r], v759.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = v760; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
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
							v777 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(16 * r))));
							v778 = fla((cx.fp as u64).wrapping_add(23552), 4);
							{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v777; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v780 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
							v781 = fla((cx.fp as u64).wrapping_add(24576), 4);
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v780; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v783 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(16 * r))));
							v784 = v783;
							v785 = v784;
							v786 = (v776 as u32);
							v787 = { let v = words1(v785); let l = words1(splat(v786 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v787; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v790 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(16 * r))));
							v791 = v790;
							v792 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(16 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v792.0[r], v791.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v795 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(16 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<1> = v795; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v797 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(16 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v797; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v799 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(16 * r))));
							v800 = v799;
							v802 = { let v = words1(v800); let l = words1(splat(v786 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<1> = v802; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v805 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(16 * r))));
							v806 = v805;
							v807 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(16 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v807.0[r], v806.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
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
				v834 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(16 * r))));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v834, v830, v814); for r in 0..1 { scatter_u32((0u64.wrapping_add((v24 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v836 = add_r(v830, splat(1u32 as u32));
				v839 = add64(splat64(v24 as u64), mul64(cat_w(v836, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v840 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(16 * r))));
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
pub(super) unsafe fn ifd4003213cf4a087(cx: Cx, st: *mut u8) -> u32 {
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

