//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `predictForest1LaneKernel`'s chunk of every lane.
pub(super) unsafe fn i0f7b2b885221ae0e(cx: Cx) {
	let mut v14: R<2>;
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
	let mut v32: R<2>;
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
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v88: u32;
	let mut v93: u32;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v128: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v170: u64;
	let mut v172: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v490: R<2>;
	let mut v494: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<4>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v506: bool;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v480: R<2>;
	let mut v483: R<2>;
	let mut v485: R<2>;
	let mut v487: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v771: u32;
	let mut v193: R<4>;
	let mut v515: R<4>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v521: R<2>;
	let mut v522: u32;
	let mut v523: R<2>;
	let mut v199: u64;
	let mut v201: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v524: bool;
	let mut v774: u32;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: bool;
	let mut v209: R<4>;
	let mut v540: bool;
	let mut v526: R<2>;
	let mut v776: u16;
	let mut v777: R<2>;
	let mut v778: R<4>;
	let mut v780: R<2>;
	let mut v781: R<4>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: u32;
	let mut v787: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v795: R<2>;
	let mut v797: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v802: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v830: R<2>;
	let mut v833: R<4>;
	let mut v834: R<2>;
	let mut v836: R<2>;
	let mut v839: R<4>;
	let mut v840: R<2>;
	let mut v215: u64;
	let mut v217: u32;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v545: R<2>;
	let mut v548: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: f32;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v822: u32;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v733: R<2>;
	let mut v734: R<4>;
	let mut v736: R<2>;
	let mut v741: R<4>;
	let mut v742: R<2>;
	let mut v744: R<2>;
	let mut v745: R<4>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v752: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v230: u64;
	let mut v232: u32;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v553: R<4>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v562: R<4>;
	let mut v563: u64;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v569: R<4>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: bool;
	let mut v580: R<4>;
	let mut v582: R<4>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v589: R<2>;
	let mut v594: R<2>;
	let mut v599: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v610: R<2>;
	let mut v613: R<2>;
	let mut v768: R<2>;
	let mut v244: u64;
	let mut v246: u32;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v625: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v631: R<4>;
	let mut v633: R<4>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v640: R<2>;
	let mut v645: R<2>;
	let mut v650: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v656: R<2>;
	let mut v661: R<2>;
	let mut v666: R<2>;
	let mut v671: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v681: R<2>;
	let mut v686: R<4>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v696: R<4>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v706: R<2>;
	let mut v712: R<2>;
	let mut v715: R<2>;
	let mut v258: u64;
	let mut v260: u32;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: bool;
	let mut v728: u32;
	let mut v272: u64;
	let mut v274: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v297: R<4>;
	let mut v304: u64;
	let mut v306: u32;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v319: u64;
	let mut v321: u32;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v333: u64;
	let mut v335: u32;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v347: u64;
	let mut v349: u32;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v361: u64;
	let mut v363: u32;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v369: R<2>;
	let mut v375: u64;
	let mut v377: u32;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v383: R<2>;
	let mut v389: u64;
	let mut v391: u32;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v397: R<2>;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v424: R<2>;
	'b5: {
		v14 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v32 = R([vdupq_n_u32(0); 2]);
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
		v106 = { let w0 = words2(v105); let w1 = words2(splat(v104 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v107 = { let w0 = words2(v105); let w1 = words2(splat(v104 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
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
			v121 = bsl_r(v117, { let w0 = words2(v109); let w1 = words2(splat(v120 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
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
								v174 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v170, ((v172 as u16)), v123);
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
								v188 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v184, ((v186 as u16)), v123);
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
								v203 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v199, ((v201 as u16)), v123);
								v204 = v203;
								v207 = v204;
								break 'b49;
							} else {
								v207 = splat(0u32 as u32);
								break 'b49;
							}
						}
						'b62: {
							{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<2> = v207; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v134.0[r], v.0[r], o)); } }
							v209 = fla((cx.fp as u64).wrapping_add(18432), 4);
							if ((3u32 < v61)) {
								v215 = v16.wrapping_add((((3u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v217 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v219 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v215, ((v217 as u16)), v123);
								v220 = v219;
								v223 = v220;
								break 'b62;
							} else {
								v223 = splat(0u32 as u32);
								break 'b62;
							}
						}
						'b75: {
							{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<2> = v223; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v134.0[r], v.0[r], o)); } }
							if ((4u32 < v61)) {
								v230 = v16.wrapping_add((((4u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v232 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v234 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v230, ((v232 as u16)), v123);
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
								v248 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v244, ((v246 as u16)), v123);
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
								v262 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v258, ((v260 as u16)), v123);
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
								v276 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v272, ((v274 as u16)), v123);
								v277 = v276;
								v280 = v277;
								break 'b96;
							} else {
								v280 = splat(0u32 as u32);
								break 'b96;
							}
						}
						v283 = bsl_r(v134, orr_r(v178, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v284 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(4 * r))));
						v285 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(4 * r))));
						v288 = bsl_r(v134, orr_r(v284, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v285.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v291 = bsl_r(v134, orr_r(v238, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v252.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v294 = bsl_r(v134, orr_r(v266, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v280.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						if ((!v127)) {
							'b101: {
								v297 = fla((cx.fp as u64).wrapping_add(19712), 4);
								if ((8u32 < v61)) {
									v304 = v16.wrapping_add((((8u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v306 = (((v17.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v308 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v304, ((v306 as u16)), v123);
									v309 = v308;
									v312 = v309;
									break 'b101;
								} else {
									v312 = splat(0u32 as u32);
									break 'b101;
								}
							}
							'b104: {
								{ let p = ((cx.fp as u64).wrapping_add(19712)) as *mut u32; let v: R<2> = v312; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v134.0[r], v.0[r], o)); } }
								if ((9u32 < v61)) {
									v319 = v16.wrapping_add((((9u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v321 = (((v17.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v323 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v319, ((v321 as u16)), v123);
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
									v337 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v333, ((v335 as u16)), v123);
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
									v351 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v347, ((v349 as u16)), v123);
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
									v365 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v361, ((v363 as u16)), v123);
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
									v379 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v375, ((v377 as u16)), v123);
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
									v393 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v389, ((v391 as u16)), v123);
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
									v407 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v134, v403, ((v405 as u16)), v123);
									v408 = v407;
									v411 = v408;
									break 'b122;
								} else {
									v411 = splat(0u32 as u32);
									break 'b122;
								}
							}
							v412 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(4 * r))));
							v415 = bsl_r(v134, orr_r(v412, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v327.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v418 = bsl_r(v134, orr_r(v341, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v355.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v421 = bsl_r(v134, orr_r(v369, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v383.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v424 = bsl_r(v134, orr_r(v397, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v411.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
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
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = v426; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
					v430 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
					v431 = v430;
					v432 = v427;
					v433 = { let v = words2(v431); let l = words2(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v435 = v433;
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = v158; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
					v438 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
					v440 = { let v = words2(v438); let l = words2(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v442 = v440;
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = v159; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
					v445 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
					v447 = { let v = words2(v445); let l = words2(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v449 = v447;
					{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = v160; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
					v452 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
					v454 = { let v = words2(v452); let l = words2(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v456 = v454;
					if ((!v127)) {
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = v161; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
						v462 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
						v464 = { let v = words2(v462); let l = words2(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v466 = v464;
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = v162; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
						v469 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
						v471 = { let v = words2(v469); let l = words2(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v473 = v471;
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = v163; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
						v476 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
						v478 = { let v = words2(v476); let l = words2(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v480 = v478;
						{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = v164; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
						v483 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
						v485 = { let v = words2(v483); let l = words2(v432); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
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
			{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<2> = splat(f32::from_bits(0u32).to_bits()); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
			v148 = fla((cx.fp as u64).wrapping_add(18432), 4);
			{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<2> = splat(f32::from_bits(0u32).to_bits()); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
			v150 = v126;
			v151 = and_r(v117, v150);
			v152 = any(&v151);
			if v152 {
				v490 = add_r(v121, splat(1u32 as u32));
				v494 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v151, v490), 4);
				v498 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v151, v121), 4);
				v499 = add_r(v498, v107);
				(v503, v504, v505) = (v151, v499, v32);
				'l28: loop {
					v506 = any(&v503);
					if v506 {
						v509 = clt_r(v504, v494);
						v510 = and_r(v503, v509);
						v511 = any(&v510);
						if v511 {
							v515 = mul64(cat_w(v504, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
							v517 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v510, v504), 4);
							v518 = v517;
							(v521, v522, v523) = (v510, 0u32, v518);
							'l45: loop {
								'b59: {
									v524 = any(&v521);
									if v524 {
										'b63: {
											v540 = (v522 < v63);
											if v540 {
												v545 = bsl_r(v521, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v523.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v540 { u32::MAX } else { 0 }));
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
												{ let p = ((cx.fp as u64).wrapping_add(19712)) as *mut u32; let v: R<2> = v523; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
												v557 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(4 * r))));
												v558 = mul_r(v557, splat(2u32 as u32));
												v562 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v550, v558), 8);
												v563 = v18.wrapping_add(8u64);
												v564 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(4 * r))));
												v565 = mul_r(v564, splat(2u32 as u32));
												v569 = ld_u64((0u64.wrapping_add((v563 as u64))) as *const u8, ix_on(v550, v565), 8);
												v570 = lo::<2, 4>(v562);
												v572 = lo::<2, 4>(shr64(v562, (32u64 as u32) % 64));
												v573 = lo::<2, 4>(v569);
												v575 = lo::<2, 4>(shr64(v569, (32u64 as u32) % 64));
												v576 = and_r(v570, splat(65535u32 as u32));
												v577 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v570.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v127 {
													v580 = fla((cx.fp as u64).wrapping_add(23552), 4);
													{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = v576; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
													v582 = fla((cx.fp as u64).wrapping_add(24576), 4);
													{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<2> = v141; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
													v584 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
													v585 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v584.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v589 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v585, splat(0u32 as u32)), splat(1))), v138);
													v594 = orr_r(v589, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v585, splat(1u32 as u32)), splat(1))), v139));
													v599 = orr_r(v594, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v585, splat(2u32 as u32)), splat(1))), v140));
													v602 = sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v585, splat(3u32 as u32)), splat(1)));
													v603 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(4 * r))));
													v605 = orr_r(v599, and_r(v602, v603));
													v606 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
													v610 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v605.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v606, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v613 = v610;
													break 'b82;
												} else {
													if v128 {
														v631 = fla((cx.fp as u64).wrapping_add(23552), 4);
														{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = v576; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
														v633 = fla((cx.fp as u64).wrapping_add(24576), 4);
														{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<2> = v141; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v550.0[r], v.0[r], o)); } }
														v635 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
														v636 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v635.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
														v640 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v636, splat(0u32 as u32)), splat(1))), v138);
														v645 = orr_r(v640, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v636, splat(1u32 as u32)), splat(1))), v139));
														v650 = orr_r(v645, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v636, splat(2u32 as u32)), splat(1))), v140));
														v653 = sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v636, splat(3u32 as u32)), splat(1)));
														v654 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(4 * r))));
														v656 = orr_r(v650, and_r(v653, v654));
														v661 = orr_r(v656, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v636, splat(4u32 as u32)), splat(1))), v142));
														v666 = orr_r(v661, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v636, splat(5u32 as u32)), splat(1))), v143));
														v671 = orr_r(v666, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v636, splat(6u32 as u32)), splat(1))), v144));
														v676 = orr_r(v671, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v636, splat(7u32 as u32)), splat(1))), v145));
														v677 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
														v681 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v676.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v677, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
														v613 = v681;
														break 'b82;
													} else {
														v686 = add64(splat64(v16 as u64), mul64(cat_w(mul_r(v576, splat(v67 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v690 = i50178e4c936261ab(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v550, v686, and_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v570.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v123);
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
												v625 = cne_r(orr_r(v618, and_r(v621, and_r(v620, splat(1)))), R([vdupq_n_u32(0); 2]));
												v627 = ceq_r(v577, splat(2u32 as u32));
												v628 = and_r(v550, v627);
												v629 = any(&v628);
												if v629 {
													v696 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v572, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v698 = and_r(v613, splat(0xffff));
													v699 = clt_r(v698, splat(512u32 as u32));
													v700 = v699;
													v701 = and_r(v628, v700);
													v706 = lda_u32(add64(v696, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v698.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v701);
													v712 = bsl_r(v628, and_r(v699, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v706.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v698, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v625);
													v715 = v712;
													break 'b90;
												} else {
													v715 = v625;
													break 'b90;
												}
											}
											v717 = sub_r(R([vdupq_n_u32(0); 2]), and_r(v715, splat(1)));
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
									v530 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v528.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v531 = and_r(v527, v530);
									v532 = f32::from_bits(2143289344u32 as u32);
									{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<2> = splat(v532.to_bits()); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v531.0[r], v.0[r], o)); } }
									{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<2> = splat(v532.to_bits()); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v531.0[r], v.0[r], o)); } }
									v535 = orr_r(v505, v531);
									v536 = bic_r(v527, v535);
									v537 = bic_r(v536, v116);
									v538 = any(&v537);
									if v538 {
										v733 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v528, splat((1i64 as i32) as u32)));
										v734 = fla((cx.fp as u64).wrapping_add(19712), 4);
										v736 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v537, v504), 4);
										{ let p = ((cx.fp as u64).wrapping_add(19712)) as *mut u32; let v: R<2> = v736; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
										v741 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v537, v733), 8);
										v742 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(4 * r))));
										v744 = (lo::<2, 4>(v741));
										v745 = fla((cx.fp as u64).wrapping_add(23552), 4);
										{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = v744; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
										v747 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
										v748 = v747;
										v749 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(4 * r))));
										v750 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v742.0[r], v748.0[r], v749.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<2> = v750; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
										v752 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19712)) as *const u32).add(4 * r))));
										{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = ((lo::<2, 4>(shr64(v741, (32u64 as u32) % 64)))); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
										v757 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
										v758 = v757;
										v759 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(4 * r))));
										v760 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v752.0[r], v758.0[r], v759.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<2> = v760; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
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
							v777 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(4 * r))));
							v778 = fla((cx.fp as u64).wrapping_add(23552), 4);
							{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = v777; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v780 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
							v781 = fla((cx.fp as u64).wrapping_add(24576), 4);
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<2> = v780; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v783 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(4 * r))));
							v784 = v783;
							v785 = v784;
							v786 = (v776 as u32);
							v787 = { let v = words2(v785); let l = words2(splat(v786 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<2> = v787; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v790 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(4 * r))));
							v791 = v790;
							v792 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(4 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(18176)) as *mut u32; let v: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v792.0[r], v791.0[r]))); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v795 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(4 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(23552)) as *mut u32; let v: R<2> = v795; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v797 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(23552)) as *const u32).add(4 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<2> = v797; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v799 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(4 * r))));
							v800 = v799;
							v802 = { let v = words2(v800); let l = words2(splat(v786 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(24576)) as *mut u32; let v: R<2> = v802; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
							v805 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24576)) as *const u32).add(4 * r))));
							v806 = v805;
							v807 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(4 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(18432)) as *mut u32; let v: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v807.0[r], v806.0[r]))); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v117.0[r], v.0[r], o)); } }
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
				v833 = add64(splat64(v24 as u64), mul64(cat_w(v830, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v834 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18176)) as *const u32).add(4 * r))));
				{ let i = words2(v830); stj_u32(v814, v834, |j| ((0u64.wrapping_add((v24 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v836 = add_r(v830, splat(1u32 as u32));
				v839 = add64(splat64(v24 as u64), mul64(cat_w(v836, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v840 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(18432)) as *const u32).add(4 * r))));
				{ let i = words2(v836); stj_u32(v814, v840, |j| ((0u64.wrapping_add((v24 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

/// `markCodesKernel`'s chunk of some lanes.
pub(super) unsafe fn i12a7b073193f24ca(cx: Cx, k: R<2>) {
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
		v53 = ld_u32((0u64.wrapping_add((v3 as u64))) as *const u8, ix_on(v47, v43), 4);
		v55 = clt_r(v53, splat(v12 as u32));
		v56 = bic_r(v47, v55);
		v57 = bsl_r(v56, splat(v12 as u32), v53);
		{ let i = words2(v57); stj_u32(v47, splat(1u32 as u32), |j| ((0u64.wrapping_add((v4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i1301b11448e0c4ce(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let mut v1: R<2>;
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
	let mut v58: R<2>;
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
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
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
						v116 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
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
					{ let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words2(v95); let ys = [0; 8]; let b = bits(&v100); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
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
					{ let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words2(v96); let ys = [0; 8]; let b = bits(&v140); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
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
					{ let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words2(v97); let ys = [0; 8]; let b = bits(&v149); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(16) as *mut R<2>).write_unaligned(v1);
			(st.add(48) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `rowBucketOf`, called.
#[inline]
pub(super) unsafe fn i1c8324eaf245ec36(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>) -> R<2> {
	let mut v10: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: i64;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v142: R<2>;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v139: R<2>;
	let mut v146: bool;
	let mut v140: R<2>;
	let mut v152: bool;
	let mut v148: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v150: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v170: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: u32;
	'b3: {
		v10 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v27 = lda_u32(add64(a0, splat64(0u64 as u64)), v10);
		v29 = ceq_r(v27, splat(2u32 as u32));
		v30 = and_r(v10, v29);
		v31 = any(&v30);
		if v31 {
			v34 = lda_u32(add64(a0, splat64(8u64 as u64)), v30);
			v35 = add_r(v34, a5);
			v39 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v35), 4);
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
					v69 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v57, v65), 4);
					v71 = lda_u32(add64(a0, splat64(16u64 as u64)), v57);
					v72 = add64(a0, splat64(12u64 as u64));
					v73 = lda_u32(v72, v57);
					v75 = clt_r(v69, v73);
					v76 = bic_r(v57, v75);
					v77 = lda_u32(v72, v76);
					v79 = add_r(v71, bsl_r(v76, v77, v69));
					v83 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v57, v79), 4);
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
						v130 = add64(splat64(a3 as u64), mul64(cat_w(v127, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
						v132 = lda_u32(add64(a0, splat64(12u64 as u64)), v120);
						v134 = lda_u32(add64(a0, splat64(20u64 as u64)), v120);
						v135 = v116;
						v136 = v130;
						(v142, v143, v144, v145) = (v120, 0u32, splat(0u32 as u32), v132);
						'l14: loop {
							'b20: {
								v146 = any(&v142);
								if v146 {
									'b21: {
										v152 = (v143 < 32u32);
										if v152 {
											v156 = bsl_r(v142, clt_r(v144, v145), splat(if v152 { u32::MAX } else { 0 }));
											v159 = v156;
											break 'b21;
										} else {
											v159 = splat(if v152 { u32::MAX } else { 0 });
											break 'b21;
										}
									}
									v160 = v159;
									v161 = and_r(v142, v160);
									v162 = any(&v161);
									if v162 {
										v165 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v144, v145).0[r], vdupq_n_s32(-1))));
										v166 = v136;
										v170 = lda_u64(add64(v166, mul64(cat_w(v165, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v161);
										v173 = lt64s(v170, v135);
										v174 = and_r(v161, v173);
										v175 = bic_r(v161, v173);
										v177 = bsl_r(v174, add_r(v165, splat(1u32 as u32)), v144);
										v178 = bsl_r(v175, v165, v145);
										if v162 {
											v181 = v143.wrapping_add(1u32);
											(v142, v143, v144, v145) = (v161, v181, v177, v178);
											continue 'l14;
										} else {
											v148 = v177;
											break 'b20;
										}
									} else {
										v148 = v144;
										break 'b20;
									}
								} else {
									v148 = v144;
									break 'b20;
								}
							}
							v150 = bsl_r(v120, add_r(v134, v148), v122);
							v139 = v150;
							break 'b15;
						}
					} else {
						v139 = v122;
						break 'b15;
					}
				}
				v140 = bsl_r(v90, v139, v89);
				v61 = v140;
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

/// `copyContinuationBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i1d0ce5dc8f6999e2(cx: Cx, k: R<2>) {
	let mut v0: R<2>;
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
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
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
					v89 = mul64(cat_w(v87, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64));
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
				v102 = cat_w(v101, R([vdupq_n_u32(0); 2]));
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

/// `predictForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i23f60c1a19241d53(cx: Cx, st: *mut u8) -> u32 {
	let mut v13: R<2>;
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
	let mut v33: R<2>;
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
	let mut v100: R<2>;
	let mut v101: u32;
	let mut v102: R<2>;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v89: u32;
	let mut v94: u32;
	let mut v121: bool;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v635: R<2>;
	let mut v401: bool;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v410: R<4>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v417: u32;
	let mut v418: R<2>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v419: bool;
	let mut v433: bool;
	let mut v421: R<2>;
	let mut v196: u64;
	let mut v198: u32;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: f32;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v205: R<4>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v605: R<2>;
	let mut v606: R<4>;
	let mut v608: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v446: R<4>;
	let mut v451: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v470: R<2>;
	let mut v475: R<2>;
	let mut v480: R<2>;
	let mut v485: R<2>;
	let mut v489: R<2>;
	let mut v492: R<2>;
	let mut v631: R<2>;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v510: R<2>;
	let mut v514: R<2>;
	let mut v519: R<2>;
	let mut v524: R<2>;
	let mut v529: R<2>;
	let mut v534: R<2>;
	let mut v539: R<2>;
	let mut v544: R<2>;
	let mut v549: R<2>;
	let mut v553: R<2>;
	let mut v558: R<4>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v568: R<4>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v578: R<2>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v595: R<2>;
	let mut v598: R<2>;
	let mut v600: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v280: u64;
	let mut v282: u32;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v294: u64;
	let mut v296: u32;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v308: u64;
	let mut v310: u32;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v322: u64;
	let mut v324: u32;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v336: u64;
	let mut v338: u32;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v350: u64;
	let mut v352: u32;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v364: u64;
	let mut v366: u32;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v378: u64;
	let mut v380: u32;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v394: R<2>;
	'b5: {
		v13 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v33 = R([vdupq_n_u32(0); 2]);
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
		v107 = { let w0 = words2(v106); let w1 = words2(splat(v105 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v108 = { let w0 = words2(v106); let w1 = words2(splat(v105 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = { let w0 = words2(v110); let w1 = words2(splat(v111 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v114 = sub_r(v110, mul_r(v112, splat(v111 as u32)));
		v116 = add_r(mul_r(v114, splat(v60 as u32)), v112);
		v117 = clt_r(v110, splat(v58 as u32));
		v118 = v117;
		v119 = any(&v118);
		if v119 {
			'b17: {
				v121 = (v62 <= 8u32);
				v122 = (v62 <= 16u32);
				if v122 {
					'b20: {
						if ((0u32 < v62)) {
							v154 = v15.wrapping_add((((0u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v156 = (((v16.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v158 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v154, ((v156 as u16)), v114);
							v159 = v158;
							v162 = v159;
							break 'b20;
						} else {
							v162 = splat(0u32 as u32);
							break 'b20;
						}
					}
					'b27: {
						if ((1u32 < v62)) {
							v168 = v15.wrapping_add((((1u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v170 = (((v16.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v172 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v168, ((v170 as u16)), v114);
							v173 = v172;
							v176 = v173;
							break 'b27;
						} else {
							v176 = splat(0u32 as u32);
							break 'b27;
						}
					}
					'b33: {
						if ((2u32 < v62)) {
							v182 = v15.wrapping_add((((2u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v184 = (((v16.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v186 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v182, ((v184 as u16)), v114);
							v187 = v186;
							v190 = v187;
							break 'b33;
						} else {
							v190 = splat(0u32 as u32);
							break 'b33;
						}
					}
					'b41: {
						if ((3u32 < v62)) {
							v196 = v15.wrapping_add((((3u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v198 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v200 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v196, ((v198 as u16)), v114);
							v201 = v200;
							v204 = v201;
							break 'b41;
						} else {
							v204 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						v205 = fla((cx.fp as u64).wrapping_add(19968), 4);
						if ((4u32 < v62)) {
							v211 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v213 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v215 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v211, ((v213 as u16)), v114);
							v216 = v215;
							v219 = v216;
							break 'b50;
						} else {
							v219 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<2> = v219; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v118.0[r], v.0[r], o)); } }
						if ((5u32 < v62)) {
							v226 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v228 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v230 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v226, ((v228 as u16)), v114);
							v231 = v230;
							v234 = v231;
							break 'b60;
						} else {
							v234 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b66: {
						if ((6u32 < v62)) {
							v240 = v15.wrapping_add((((6u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v242 = (((v16.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v244 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v240, ((v242 as u16)), v114);
							v245 = v244;
							v248 = v245;
							break 'b66;
						} else {
							v248 = splat(0u32 as u32);
							break 'b66;
						}
					}
					'b71: {
						if ((7u32 < v62)) {
							v254 = v15.wrapping_add((((7u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v256 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v258 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v254, ((v256 as u16)), v114);
							v259 = v258;
							v262 = v259;
							break 'b71;
						} else {
							v262 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v264 = orr_r(v162, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v266 = orr_r(v190, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v204.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v267 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(4 * r))));
					v269 = orr_r(v267, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v271 = orr_r(v248, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					if ((!v121)) {
						'b76: {
							if ((8u32 < v62)) {
								v280 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v282 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v284 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v280, ((v282 as u16)), v114);
								v285 = v284;
								v288 = v285;
								break 'b76;
							} else {
								v288 = splat(0u32 as u32);
								break 'b76;
							}
						}
						'b79: {
							if ((9u32 < v62)) {
								v294 = v15.wrapping_add((((9u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v296 = (((v16.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v298 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v294, ((v296 as u16)), v114);
								v299 = v298;
								v302 = v299;
								break 'b79;
							} else {
								v302 = splat(0u32 as u32);
								break 'b79;
							}
						}
						'b82: {
							if ((10u32 < v62)) {
								v308 = v15.wrapping_add((((10u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v310 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v312 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v308, ((v310 as u16)), v114);
								v313 = v312;
								v316 = v313;
								break 'b82;
							} else {
								v316 = splat(0u32 as u32);
								break 'b82;
							}
						}
						'b85: {
							if ((11u32 < v62)) {
								v322 = v15.wrapping_add((((11u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v324 = (((v16.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v326 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v322, ((v324 as u16)), v114);
								v327 = v326;
								v330 = v327;
								break 'b85;
							} else {
								v330 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b88: {
							if ((12u32 < v62)) {
								v336 = v15.wrapping_add((((12u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v338 = (((v16.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v340 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v336, ((v338 as u16)), v114);
								v341 = v340;
								v344 = v341;
								break 'b88;
							} else {
								v344 = splat(0u32 as u32);
								break 'b88;
							}
						}
						'b91: {
							if ((13u32 < v62)) {
								v350 = v15.wrapping_add((((13u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v352 = (((v16.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v354 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v350, ((v352 as u16)), v114);
								v355 = v354;
								v358 = v355;
								break 'b91;
							} else {
								v358 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b94: {
							if ((14u32 < v62)) {
								v364 = v15.wrapping_add((((14u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v366 = (((v16.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v368 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v364, ((v366 as u16)), v114);
								v369 = v368;
								v372 = v369;
								break 'b94;
							} else {
								v372 = splat(0u32 as u32);
								break 'b94;
							}
						}
						'b97: {
							if ((15u32 < v62)) {
								v378 = v15.wrapping_add((((15u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v380 = (((v16.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v382 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v118, v378, ((v380 as u16)), v114);
								v383 = v382;
								v386 = v383;
								break 'b97;
							} else {
								v386 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v388 = orr_r(v288, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v302.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v390 = orr_r(v316, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v330.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v392 = orr_r(v344, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v358.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v394 = orr_r(v372, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v386.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						(v132, v133, v134, v135, v136, v137, v138, v139) = (v264, v266, v269, v271, v388, v390, v392, v394);
						break 'b17;
					} else {
						(v132, v133, v134, v135, v136, v137, v138, v139) = (v264, v266, v269, v271, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v132, v133, v134, v135, v136, v137, v138, v139) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b17;
				}
			}
			v140 = add_r(v112, splat(1u32 as u32));
			v144 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v118, v140), 4);
			v148 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v118, v112), 4);
			v149 = add_r(v148, v108);
			(v396, v397, v398, v399, v400) = (v118, v149, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v401 = any(&v396);
				if v401 {
					v404 = clt_r(v397, v144);
					v405 = and_r(v396, v404);
					v406 = any(&v405);
					if v406 {
						v410 = mul64(cat_w(v397, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v412 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v405, v397), 4);
						v413 = v412;
						(v416, v417, v418) = (v405, 0u32, v413);
						'l32: loop {
							'b40: {
								v419 = any(&v416);
								if v419 {
									'b42: {
										v433 = (v417 < v64);
										if v433 {
											v438 = bsl_r(v416, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v418.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v433 { u32::MAX } else { 0 }));
											v441 = v438;
											break 'b42;
										} else {
											v441 = splat(if v433 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									v442 = v441;
									v443 = and_r(v416, v442);
									v444 = any(&v443);
									if v444 {
										'b57: {
											v446 = fla((cx.fp as u64).wrapping_add(19968), 4);
											{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v418.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v443.0[r], v.0[r], o)); } }
											v451 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(4 * r))));
											v455 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v443, v451), 4);
											v456 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(4 * r))));
											v457 = add_r(v456, splat(1u32 as u32));
											v461 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v443, v457), 4);
											v462 = and_r(v455, splat(65535u32 as u32));
											v463 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v455.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v121 {
												v466 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v462.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v470 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v466, splat(0u32 as u32)), splat(1))), v132);
												v475 = orr_r(v470, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v466, splat(1u32 as u32)), splat(1))), v133));
												v480 = orr_r(v475, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v466, splat(2u32 as u32)), splat(1))), v134));
												v485 = orr_r(v480, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v466, splat(3u32 as u32)), splat(1))), v135));
												v489 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v485.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v462, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v492 = v489;
												break 'b57;
											} else {
												if v122 {
													v510 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v462.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v514 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(0u32 as u32)), splat(1))), v132);
													v519 = orr_r(v514, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(1u32 as u32)), splat(1))), v133));
													v524 = orr_r(v519, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(2u32 as u32)), splat(1))), v134));
													v529 = orr_r(v524, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(3u32 as u32)), splat(1))), v135));
													v534 = orr_r(v529, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(4u32 as u32)), splat(1))), v136));
													v539 = orr_r(v534, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(5u32 as u32)), splat(1))), v137));
													v544 = orr_r(v539, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(6u32 as u32)), splat(1))), v138));
													v549 = orr_r(v544, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(7u32 as u32)), splat(1))), v139));
													v553 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v549.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v462, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v492 = v553;
													break 'b57;
												} else {
													v558 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v462, splat(v68 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v562 = i50178e4c936261ab(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v443, v558, and_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v455.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v114);
													v563 = v562;
													v492 = v563;
													break 'b57;
												}
											}
										}
										'b65: {
											v493 = ceq_r(v463, splat(1u32 as u32));
											v494 = clt_r(v492, v461);
											v495 = and_r(v493, splat(1));
											v497 = and_r(v495, and_r(v494, splat(1)));
											v498 = ceq_r(v463, splat(0u32 as u32));
											v499 = ceq_r(v492, v461);
											v500 = and_r(v498, splat(1));
											v504 = cne_r(orr_r(v497, and_r(v500, and_r(v499, splat(1)))), R([vdupq_n_u32(0); 2]));
											v506 = ceq_r(v463, splat(2u32 as u32));
											v507 = and_r(v443, v506);
											v508 = any(&v507);
											if v508 {
												v568 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v461, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v570 = and_r(v492, splat(0xffff));
												v571 = clt_r(v570, splat(512u32 as u32));
												v572 = v571;
												v573 = and_r(v507, v572);
												v578 = lda_u32(add64(v568, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v570.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v573);
												v584 = bsl_r(v507, and_r(v571, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v578.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v570, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v504);
												v587 = v584;
												break 'b65;
											} else {
												v587 = v504;
												break 'b65;
											}
										}
										v588 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(4 * r))));
										v591 = add_r(v588, sub_r(splat(3u32 as u32), and_r(v587, splat(1))));
										v595 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v443, v591), 4);
										v598 = bsl_r(v443, v595, v418);
										if v444 {
											v600 = v417.wrapping_add(1u32);
											(v416, v417, v418) = (v443, v600, v598);
											continue 'l32;
										} else {
											v421 = v598;
											break 'b40;
										}
									} else {
										v421 = v418;
										break 'b40;
									}
								} else {
									v421 = v418;
									break 'b40;
								}
							}
							'b49: {
								v422 = v421;
								v424 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v422.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v425 = and_r(v405, v424);
								v426 = f32::from_bits(2143289344u32 as u32);
								v427 = bsl_r(v425, splat(v426.to_bits()), v399);
								v428 = bsl_r(v425, splat(v426.to_bits()), v400);
								v429 = orr_r(v398, v425);
								v430 = bic_r(v405, v429);
								v431 = any(&v430);
								if v431 {
									v605 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v422, splat((1i64 as i32) as u32)));
									v606 = fla((cx.fp as u64).wrapping_add(19968), 4);
									v608 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v430, v397), 4);
									{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<2> = v608; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v430.0[r], v.0[r], o)); } }
									v610 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(4 * r))));
									v611 = mul_r(splat(2u32 as u32), v605);
									v615 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v430, v611), 4);
									v616 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v610.0[r], v615.0[r], v428.0[r])));
									v617 = bsl_r(v430, v616, v428);
									v618 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(4 * r))));
									v619 = add_r(v611, splat(1u32 as u32));
									v623 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v430, v619), 4);
									v624 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v618.0[r], v623.0[r], v427.0[r])));
									v625 = bsl_r(v430, v624, v427);
									(v628, v629) = (v625, v617);
									break 'b49;
								} else {
									(v628, v629) = (v427, v428);
									break 'b49;
								}
							}
							if v431 {
								v631 = add_r(v397, splat(v66 as u32));
								(v396, v397, v398, v399, v400) = (v430, v631, v429, v628, v629);
								continue 'l21;
							} else {
								(v125, v126) = (v629, v628);
								break 'b14;
							}
						}
					} else {
						(v125, v126) = (v400, v399);
						break 'b14;
					}
				} else {
					(v125, v126) = (v400, v399);
					break 'b14;
				}
			}
		} else {
			(v125, v126) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b22: {
		if ((v66 != 1u32)) {
			v635 = mul_r(splat((2i64 as i32) as u32), v102);
			staf_u32(add64(splat64(v24 as u64), mul64(sx64(v635), splat64(4u64 as u64))), v125);
			staf_u32(add64(splat64(v24 as u64), mul64(sx64(add_r(v635, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v126);
			break 'b22;
		} else {
			break 'b22;
		}
	}
	(st.add(320) as *mut u32).write_unaligned(v66);
	(st.add(336) as *mut u32).write_unaligned(v105);
	(st.add(352) as *mut R<2>).write_unaligned(v107);
	(st.add(384) as *mut R<2>).write_unaligned(v108);
	(st.add(416) as *mut R<2>).write_unaligned(v116);
	(st.add(448) as *mut R<2>).write_unaligned(v117);
	(st.add(480) as *mut R<2>).write_unaligned(v118);
	(st.add(512) as *mut bool).write_unaligned(v119);
	(st.add(528) as *mut R<2>).write_unaligned(v125);
	(st.add(560) as *mut R<2>).write_unaligned(v126);
	return 1;
}

/// `rootWeightsBatchKernel`'s region 1 (Split(153, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i25f228ef823505df(cx: Cx, st: *mut u8) -> u32 {
	let mut v79: u64;
	let mut v58: R<2>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v155: R<2>;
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

/// `clearBucketsBatchKernel`'s region 3 (Split(197, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i2681eb86964458ff(cx: Cx, st: *mut u8) -> u32 {
	let mut v31: u32;
	let mut v75: u32;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v128: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: u32;
	let mut v0: R<2>;
	let mut v198: u32;
	v0 = R([vdupq_n_u32(u32::MAX); 2]);
	v31 = (st.add(368) as *const u32).read_unaligned();
	v75 = (st.add(384) as *const u32).read_unaligned();
	v109 = (st.add(400) as *const u32).read_unaligned();
	v115 = (st.add(416) as *const u32).read_unaligned();
	v116 = (st.add(432) as *const u64).read_unaligned();
	v128 = (st.add(448) as *const u64).read_unaligned();
	v131 = (st.add(464) as *const u64).read_unaligned();
	v135 = (st.add(480) as *const u64).read_unaligned();
	v137 = (st.add(496) as *const u64).read_unaligned();
	v139 = (st.add(512) as *const R<2>).read_unaligned();
	v141 = (st.add(544) as *const R<2>).read_unaligned();
	v144 = (st.add(576) as *const u32).read_unaligned();
	v198 = v144.wrapping_add(v75);
	if ((v198 < v109)) {
		v144 = v198;
		(st.add(368) as *mut u32).write_unaligned(v31);
		(st.add(384) as *mut u32).write_unaligned(v75);
		(st.add(400) as *mut u32).write_unaligned(v109);
		(st.add(416) as *mut u32).write_unaligned(v115);
		(st.add(432) as *mut u64).write_unaligned(v116);
		(st.add(448) as *mut u64).write_unaligned(v128);
		(st.add(464) as *mut u64).write_unaligned(v131);
		(st.add(480) as *mut u64).write_unaligned(v135);
		(st.add(496) as *mut u64).write_unaligned(v137);
		(st.add(512) as *mut R<2>).write_unaligned(v139);
		(st.add(544) as *mut R<2>).write_unaligned(v141);
		(st.add(576) as *mut u32).write_unaligned(v144);
		return 1;
	} else {
		return 4294967295;
	}
}

/// `predictValuesForestKernel`'s chunk of some lanes: its next region.
pub(super) unsafe fn i2767deb547477ecc(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => if0b9e3165e895824(cx, k, st),
		1 => i7267daac09214baa(cx, k, st),
		_ => 4294967295,
	}
}

/// `numericBucketsKernel`'s chunk of some lanes.
pub(super) unsafe fn i2d1ac2dbfc769a89(cx: Cx, k: R<2>) {
	let mut v2: R<2>;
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
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v56: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v74: R<2>;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v71: R<2>;
	let mut v78: bool;
	let mut v84: bool;
	let mut v80: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v82: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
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
			v56 = cat_w(v49, R([vdupq_n_u32(0); 2]));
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
								v97 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v76, v77).0[r], vdupq_n_s32(-1))));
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
		stj_u32(v53, v71, |j| ((0u64.wrapping_add((v6 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
		return;
	} else {
		return;
	}
}

