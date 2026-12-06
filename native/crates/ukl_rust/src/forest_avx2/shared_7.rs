//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `predictForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddd3deb1e5e06c58(cx: Cx, k: R<1>) {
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
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: u32;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v129: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v171: u64;
	let mut v173: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v491: R<1>;
	let mut v495: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<2>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v507: bool;
	let mut v185: u64;
	let mut v187: u32;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v463: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v772: u32;
	let mut v194: R<2>;
	let mut v516: R<2>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v522: R<1>;
	let mut v523: u32;
	let mut v524: R<1>;
	let mut v200: u64;
	let mut v202: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v525: bool;
	let mut v775: u32;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v210: R<2>;
	let mut v541: bool;
	let mut v527: R<1>;
	let mut v777: u16;
	let mut v778: R<1>;
	let mut v779: R<2>;
	let mut v781: R<1>;
	let mut v782: R<2>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: u32;
	let mut v788: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v796: R<1>;
	let mut v798: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v831: R<1>;
	let mut v834: R<2>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v840: R<2>;
	let mut v841: R<1>;
	let mut v216: u64;
	let mut v218: u32;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: f32;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v823: u32;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v734: R<1>;
	let mut v735: R<2>;
	let mut v737: R<1>;
	let mut v742: R<2>;
	let mut v743: R<1>;
	let mut v745: R<1>;
	let mut v746: R<2>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v753: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v231: u64;
	let mut v233: u32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v554: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v563: R<2>;
	let mut v564: u64;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v570: R<2>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: bool;
	let mut v581: R<2>;
	let mut v583: R<2>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v590: R<1>;
	let mut v595: R<1>;
	let mut v600: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v769: R<1>;
	let mut v245: u64;
	let mut v247: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v641: R<1>;
	let mut v646: R<1>;
	let mut v651: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v657: R<1>;
	let mut v662: R<1>;
	let mut v667: R<1>;
	let mut v672: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v682: R<1>;
	let mut v687: R<2>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v697: R<2>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v707: R<1>;
	let mut v713: R<1>;
	let mut v716: R<1>;
	let mut v259: u64;
	let mut v261: u32;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v729: u32;
	let mut v273: u64;
	let mut v275: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v298: R<2>;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v320: u64;
	let mut v322: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v334: u64;
	let mut v336: u32;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v342: R<1>;
	let mut v348: u64;
	let mut v350: u32;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v356: R<1>;
	let mut v362: u64;
	let mut v364: u32;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v376: u64;
	let mut v378: u32;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v390: u64;
	let mut v392: u32;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	'b5: {
		v14 = k;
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
		v106 = bsl_r(v14, { let w0 = words1(v105); let w1 = words1(splat(v104 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v107 = bsl_r(v14, { let w0 = words1(v105); let w1 = words1(splat(v104 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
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
	v117 = and_r(v14, v116);
	v118 = bic_r(v14, v117);
	v119 = any(&v118);
	if v119 {
		'b19: {
			v121 = v57.checked_div(v59).unwrap_or(0);
			v122 = bsl_r(v118, { let w0 = words1(v109); let w1 = words1(splat(v121 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v124 = sub_r(v109, mul_r(v122, splat(v121 as u32)));
			v126 = add_r(mul_r(v124, splat(v59 as u32)), v122);
			v127 = clt_r(v109, splat(v57 as u32));
			v128 = (v61 <= 8u32);
			v129 = (v61 <= 16u32);
			if v129 {
				'b22: {
					v134 = and_r(v127, ceq_r(v107, splat(0u32 as u32)));
					v135 = and_r(v118, v134);
					v136 = any(&v135);
					if v136 {
						'b25: {
							if ((0u32 < v61)) {
								v171 = v16.wrapping_add((((0u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v173 = (((v17.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v175 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v171, ((v173 as u16)), v124);
								v176 = v175;
								v179 = v176;
								break 'b25;
							} else {
								v179 = splat(0u32 as u32);
								break 'b25;
							}
						}
						'b38: {
							if ((1u32 < v61)) {
								v185 = v16.wrapping_add((((1u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v187 = (((v17.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v189 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v185, ((v187 as u16)), v124);
								v190 = v189;
								v193 = v190;
								break 'b38;
							} else {
								v193 = splat(0u32 as u32);
								break 'b38;
							}
						}
						'b49: {
							v194 = fla((fp as u64).wrapping_add(18176), 4);
							if ((2u32 < v61)) {
								v200 = v16.wrapping_add((((2u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v202 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v204 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v200, ((v202 as u16)), v124);
								v205 = v204;
								v208 = v205;
								break 'b49;
							} else {
								v208 = splat(0u32 as u32);
								break 'b49;
							}
						}
						'b62: {
							{ let v = v208; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v135, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v210 = fla((fp as u64).wrapping_add(18432), 4);
							if ((3u32 < v61)) {
								v216 = v16.wrapping_add((((3u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v218 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v220 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v216, ((v218 as u16)), v124);
								v221 = v220;
								v224 = v221;
								break 'b62;
							} else {
								v224 = splat(0u32 as u32);
								break 'b62;
							}
						}
						'b75: {
							{ let v = v224; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v135, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							if ((4u32 < v61)) {
								v231 = v16.wrapping_add((((4u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v233 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v235 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v231, ((v233 as u16)), v124);
								v236 = v235;
								v239 = v236;
								break 'b75;
							} else {
								v239 = splat(0u32 as u32);
								break 'b75;
							}
						}
						'b85: {
							if ((5u32 < v61)) {
								v245 = v16.wrapping_add((((5u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v247 = (((v17.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v249 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v245, ((v247 as u16)), v124);
								v250 = v249;
								v253 = v250;
								break 'b85;
							} else {
								v253 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b91: {
							if ((6u32 < v61)) {
								v259 = v16.wrapping_add((((6u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v261 = (((v17.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v263 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v259, ((v261 as u16)), v124);
								v264 = v263;
								v267 = v264;
								break 'b91;
							} else {
								v267 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b96: {
							if ((7u32 < v61)) {
								v273 = v16.wrapping_add((((7u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v275 = (((v17.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v277 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v273, ((v275 as u16)), v124);
								v278 = v277;
								v281 = v278;
								break 'b96;
							} else {
								v281 = splat(0u32 as u32);
								break 'b96;
							}
						}
						v284 = bsl_r(v135, orr_r(v179, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v285 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r))));
						v286 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r))));
						v289 = bsl_r(v135, orr_r(v285, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v286.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v292 = bsl_r(v135, orr_r(v239, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v253.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v295 = bsl_r(v135, orr_r(v267, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v281.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						if ((!v128)) {
							'b101: {
								v298 = fla((fp as u64).wrapping_add(19712), 4);
								if ((8u32 < v61)) {
									v305 = v16.wrapping_add((((8u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v307 = (((v17.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v309 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v305, ((v307 as u16)), v124);
									v310 = v309;
									v313 = v310;
									break 'b101;
								} else {
									v313 = splat(0u32 as u32);
									break 'b101;
								}
							}
							'b104: {
								{ let v = v313; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v135, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								if ((9u32 < v61)) {
									v320 = v16.wrapping_add((((9u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v322 = (((v17.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v324 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v320, ((v322 as u16)), v124);
									v325 = v324;
									v328 = v325;
									break 'b104;
								} else {
									v328 = splat(0u32 as u32);
									break 'b104;
								}
							}
							'b107: {
								if ((10u32 < v61)) {
									v334 = v16.wrapping_add((((10u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v336 = (((v17.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v338 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v334, ((v336 as u16)), v124);
									v339 = v338;
									v342 = v339;
									break 'b107;
								} else {
									v342 = splat(0u32 as u32);
									break 'b107;
								}
							}
							'b110: {
								if ((11u32 < v61)) {
									v348 = v16.wrapping_add((((11u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v350 = (((v17.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v352 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v348, ((v350 as u16)), v124);
									v353 = v352;
									v356 = v353;
									break 'b110;
								} else {
									v356 = splat(0u32 as u32);
									break 'b110;
								}
							}
							'b113: {
								if ((12u32 < v61)) {
									v362 = v16.wrapping_add((((12u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v364 = (((v17.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v366 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v362, ((v364 as u16)), v124);
									v367 = v366;
									v370 = v367;
									break 'b113;
								} else {
									v370 = splat(0u32 as u32);
									break 'b113;
								}
							}
							'b116: {
								if ((13u32 < v61)) {
									v376 = v16.wrapping_add((((13u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v378 = (((v17.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v380 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v376, ((v378 as u16)), v124);
									v381 = v380;
									v384 = v381;
									break 'b116;
								} else {
									v384 = splat(0u32 as u32);
									break 'b116;
								}
							}
							'b119: {
								if ((14u32 < v61)) {
									v390 = v16.wrapping_add((((14u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v392 = (((v17.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
									v394 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v390, ((v392 as u16)), v124);
									v395 = v394;
									v398 = v395;
									break 'b119;
								} else {
									v398 = splat(0u32 as u32);
									break 'b119;
								}
							}
							'b122: {
								if ((15u32 < v61)) {
									v404 = v16.wrapping_add((((15u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v406 = (((v17.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
									v408 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v135, v404, ((v406 as u16)), v124);
									v409 = v408;
									v412 = v409;
									break 'b122;
								} else {
									v412 = splat(0u32 as u32);
									break 'b122;
								}
							}
							v413 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r))));
							v416 = bsl_r(v135, orr_r(v413, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v328.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v419 = bsl_r(v135, orr_r(v342, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v422 = bsl_r(v135, orr_r(v370, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v384.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v425 = bsl_r(v135, orr_r(v398, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v412.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							(v158, v159, v160, v161, v162, v163, v164, v165) = (v284, v289, v292, v295, v416, v419, v422, v425);
							break 'b22;
						} else {
							(v158, v159, v160, v161, v162, v163, v164, v165) = (v284, v289, v292, v295, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b22;
						}
					} else {
						(v158, v159, v160, v161, v162, v163, v164, v165) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b22;
					}
				}
				if ((v65 > 1u32)) {
					v427 = v158;
					v428 = and_r(v106, splat(0xffff));
					v429 = fla((fp as u64).wrapping_add(23552), 4);
					{ let v = v427; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v431 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
					v432 = v431;
					v433 = v428;
					v434 = { let v = words1(v432); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v436 = v434;
					{ let v = v159; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v439 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
					v441 = { let v = words1(v439); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v443 = v441;
					{ let v = v160; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v446 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
					v448 = { let v = words1(v446); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v450 = v448;
					{ let v = v161; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v453 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
					v455 = { let v = words1(v453); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v457 = v455;
					if ((!v128)) {
						{ let v = v162; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v463 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
						v465 = { let v = words1(v463); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v467 = v465;
						{ let v = v163; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v470 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
						v472 = { let v = words1(v470); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v474 = v472;
						{ let v = v164; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v477 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
						v479 = { let v = words1(v477); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v481 = v479;
						{ let v = v165; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v484 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
						v486 = { let v = words1(v484); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v488 = v486;
						(v139, v140, v141, v142, v143, v144, v145, v146) = (v436, v443, v450, v457, v467, v474, v481, v488);
						break 'b19;
					} else {
						(v139, v140, v141, v142, v143, v144, v145, v146) = (v436, v443, v450, v457, v162, v163, v164, v165);
						break 'b19;
					}
				} else {
					(v139, v140, v141, v142, v143, v144, v145, v146) = (v158, v159, v160, v161, v162, v163, v164, v165);
					break 'b19;
				}
			} else {
				(v139, v140, v141, v142, v143, v144, v145, v146) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b29: {
			v147 = fla((fp as u64).wrapping_add(18176), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v149 = fla((fp as u64).wrapping_add(18432), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v151 = v127;
			v152 = and_r(v118, v151);
			v153 = any(&v152);
			if v153 {
				v491 = add_r(v122, splat(1u32 as u32));
				v495 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v491.0[r], v152.0[r])));
				v499 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v122.0[r], v152.0[r])));
				v500 = add_r(v499, v107);
				(v504, v505, v506) = (v152, v500, v32);
				'l28: loop {
					v507 = any(&v504);
					if v507 {
						v510 = clt_r(v505, v495);
						v511 = and_r(v504, v510);
						v512 = any(&v511);
						if v512 {
							v516 = mul64(cat_w(v505, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v518 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v505.0[r], v511.0[r])));
							v519 = v518;
							(v522, v523, v524) = (v511, 0u32, v519);
							'l45: loop {
								'b59: {
									v525 = any(&v522);
									if v525 {
										'b63: {
											v541 = (v523 < v63);
											if v541 {
												v546 = bsl_r(v522, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v524.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v541 { u32::MAX } else { 0 }));
												v549 = v546;
												break 'b63;
											} else {
												v549 = splat(if v541 { u32::MAX } else { 0 });
												break 'b63;
											}
										}
										v550 = v549;
										v551 = and_r(v522, v550);
										v552 = any(&v551);
										if v552 {
											'b82: {
												v554 = fla((fp as u64).wrapping_add(19712), 4);
												{ let v = v524; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v551, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
												v558 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r))));
												v559 = mul_r(v558, splat(2u32 as u32));
												v563 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v551, v559), 8);
												v564 = v18.wrapping_add(8u64);
												v565 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r))));
												v566 = mul_r(v565, splat(2u32 as u32));
												v570 = ld_u64((0u64.wrapping_add((v564 as u64))) as *const u8, ix_on(v551, v566), 8);
												v571 = lo::<1, 2>(v563);
												v573 = lo::<1, 2>(shr64(v563, (32u64 as u32) % 64));
												v574 = lo::<1, 2>(v570);
												v576 = lo::<1, 2>(shr64(v570, (32u64 as u32) % 64));
												v577 = and_r(v571, splat(65535u32 as u32));
												v578 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v571.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v128 {
													v581 = fla((fp as u64).wrapping_add(23552), 4);
													{ let v = v577; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v551, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
													v583 = fla((fp as u64).wrapping_add(24576), 4);
													{ let v = v142; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v551, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
													v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
													v586 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v585.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v590 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v586, splat(0u32 as u32)), splat(1))), v139);
													v595 = orr_r(v590, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v586, splat(1u32 as u32)), splat(1))), v140));
													v600 = orr_r(v595, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v586, splat(2u32 as u32)), splat(1))), v141));
													v603 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v586, splat(3u32 as u32)), splat(1)));
													v604 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r))));
													v606 = orr_r(v600, and_r(v603, v604));
													v607 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
													v611 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v606.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v607, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v614 = v611;
													break 'b82;
												} else {
													if v129 {
														v632 = fla((fp as u64).wrapping_add(23552), 4);
														{ let v = v577; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v551, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v634 = fla((fp as u64).wrapping_add(24576), 4);
														{ let v = v142; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v551, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v636 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
														v637 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v636.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
														v641 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(0u32 as u32)), splat(1))), v139);
														v646 = orr_r(v641, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(1u32 as u32)), splat(1))), v140));
														v651 = orr_r(v646, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(2u32 as u32)), splat(1))), v141));
														v654 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(3u32 as u32)), splat(1)));
														v655 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r))));
														v657 = orr_r(v651, and_r(v654, v655));
														v662 = orr_r(v657, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(4u32 as u32)), splat(1))), v143));
														v667 = orr_r(v662, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(5u32 as u32)), splat(1))), v144));
														v672 = orr_r(v667, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(6u32 as u32)), splat(1))), v145));
														v677 = orr_r(v672, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(7u32 as u32)), splat(1))), v146));
														v678 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
														v682 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v677.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v678, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
														v614 = v682;
														break 'b82;
													} else {
														v687 = add64(splat64(v16 as u64), mul64(cat_w(mul_r(v577, splat(v67 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v691 = i26b0281e6bbe8f25(cx, fp.wrapping_add(23552), v551, v687, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v571.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v124);
														v692 = v691;
														v614 = v692;
														break 'b82;
													}
												}
											}
											'b90: {
												v615 = ceq_r(v578, splat(1u32 as u32));
												v616 = clt_r(v614, v573);
												v617 = and_r(v615, splat(1));
												v619 = and_r(v617, and_r(v616, splat(1)));
												v620 = ceq_r(v578, splat(0u32 as u32));
												v621 = ceq_r(v614, v573);
												v622 = and_r(v620, splat(1));
												v626 = cne_r(orr_r(v619, and_r(v622, and_r(v621, splat(1)))), R([vdupq_n_u32(0); 1]));
												v628 = ceq_r(v578, splat(2u32 as u32));
												v629 = and_r(v551, v628);
												v630 = any(&v629);
												if v630 {
													v697 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v573, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v699 = and_r(v614, splat(0xffff));
													v700 = clt_r(v699, splat(512u32 as u32));
													v701 = v700;
													v702 = and_r(v629, v701);
													v707 = lda_u32(add64(v697, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v699.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v702);
													v713 = bsl_r(v629, and_r(v700, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v707.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v699, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v626);
													v716 = v713;
													break 'b90;
												} else {
													v716 = v626;
													break 'b90;
												}
											}
											v718 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v716, splat(1)));
											v719 = and_r(v718, v574);
											v725 = bsl_r(v551, orr_r(v719, and_r(mvn_r(v718), v576)), v524);
											v726 = bic_r(v551, v117);
											v727 = any(&v726);
											if v727 {
												v729 = v523.wrapping_add(1u32);
												(v522, v523, v524) = (v726, v729, v725);
												continue 'l45;
											} else {
												v527 = v725;
												break 'b59;
											}
										} else {
											v527 = v524;
											break 'b59;
										}
									} else {
										v527 = v524;
										break 'b59;
									}
								}
								'b72: {
									v528 = bic_r(v511, v117);
									v529 = v527;
									v531 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v529.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v532 = and_r(v528, v531);
									v533 = f32::from_bits(2143289344u32 as u32);
									{ let v = splat(v533.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v532, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									{ let v = splat(v533.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v532, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v536 = orr_r(v506, v532);
									v537 = bic_r(v528, v536);
									v538 = bic_r(v537, v117);
									v539 = any(&v538);
									if v539 {
										v734 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v529, splat((1i64 as i32) as u32)));
										v735 = fla((fp as u64).wrapping_add(19712), 4);
										v737 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v505.0[r], v538.0[r])));
										{ let v = v737; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v538, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v742 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v538, v734), 8);
										v743 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r))));
										v745 = (lo::<1, 2>(v742));
										v746 = fla((fp as u64).wrapping_add(23552), 4);
										{ let v = v745; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v538, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v748 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
										v749 = v748;
										v750 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r))));
										v751 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v743.0[r], v749.0[r], v750.0[r])));
										{ let v = v751; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v538, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v753 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(8 * r))));
										{ let v = ((lo::<1, 2>(shr64(v742, (32u64 as u32) % 64)))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v538, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v758 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
										v759 = v758;
										v760 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r))));
										v761 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v753.0[r], v759.0[r], v760.0[r])));
										{ let v = v761; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v538, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										break 'b72;
									} else {
										break 'b72;
									}
								}
								v765 = bic_r(v511, v536);
								v766 = bic_r(v765, v117);
								v767 = any(&v766);
								if v767 {
									v769 = add_r(v505, splat(v65 as u32));
									(v504, v505, v506) = (v766, v769, v536);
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
		if v119 {
			'b48: {
				v772 = v65.wrapping_shr(1u32 as u32);
				if v119 {
					if ((v772 > 0u32)) {
						v775 = v772;
						'l52: loop {
							v777 = (v775.wrapping_mul(v104) as u16);
							v778 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r))));
							v779 = fla((fp as u64).wrapping_add(23552), 4);
							{ let v = v778; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v781 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
							v782 = fla((fp as u64).wrapping_add(24576), 4);
							{ let v = v781; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v784 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r))));
							v785 = v784;
							v786 = v785;
							v787 = (v777 as u32);
							v788 = { let v = words1(v786); let l = words1(splat(v787 as u32)); let b = bits(&v118); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v788; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v791 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r))));
							v792 = v791;
							v793 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v793.0[r], v792.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v796 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r))));
							{ let v = v796; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v798 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(8 * r))));
							{ let v = v798; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v800 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r))));
							v801 = v800;
							v803 = { let v = words1(v801); let l = words1(splat(v787 as u32)); let b = bits(&v118); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v803; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v806 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r))));
							v807 = v806;
							v808 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v808.0[r], v807.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							if v119 {
								v823 = v775.wrapping_shr(1u32 as u32);
								if v119 {
									if ((v823 > 0u32)) {
										v775 = v823;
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
			v814 = and_r(v127, ceq_r(v107, splat(0u32 as u32)));
			v815 = and_r(v118, v814);
			v816 = any(&v815);
			if v816 {
				v831 = mul_r(splat(2u32 as u32), v126);
				v834 = add64(splat64(v24 as u64), mul64(cat_w(v831, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v835 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(8 * r))));
				{ let i = words1(v831); stj_u32(v815, v835, |j| ((0u64.wrapping_add((v24 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v837 = add_r(v831, splat(1u32 as u32));
				v840 = add64(splat64(v24 as u64), mul64(cat_w(v837, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v841 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(8 * r))));
				{ let i = words1(v837); stj_u32(v815, v841, |j| ((0u64.wrapping_add((v24 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

/// `decompressRowsKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie53b8fb4c1225b60(cx: Cx) {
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
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v97: u32;
	let mut v100: u64;
	let mut v108: u64;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v106: u64;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v115: u32;
	let mut v122: u32;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v126: u32;
	let mut v129: u32;
	let mut v136: u32;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v164: i64;
	let mut v165: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v197: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v215: R<2>;
	let mut v213: R<2>;
	let mut v217: R<1>;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v225: u64;
	let mut v226: i32;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v247: R<2>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v263: R<1>;
	let mut v278: R<1>;
	let mut v284: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v267: u64;
	let mut v271: R<1>;
	let mut v273: f32;
	let mut v285: R<1>;
	let mut v288: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v299: R<2>;
	let mut v303: R<1>;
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
		v94 = fla((fp as u64).wrapping_add(12288), 4);
		{ let v = splat(v93 as u32); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), v.0[r]); } }
		v96 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
		v97 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v97 >= 64u32)) {
			v100 = ((-1i64 as i32) as u64);
			v108 = v100;
			break 'b15;
		} else {
			v102 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
			v103 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v106 = 1u64.wrapping_shl(((v103 as u64)) as u32).wrapping_sub(1u64);
			v108 = v106;
			break 'b15;
		}
	}
	'b18: {
		v109 = (v38 as u32);
		{ let v = splat(v109 as u32); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), v.0[r]); } }
		v111 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
		v112 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v122 = v115;
			break 'b18;
		} else {
			v117 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
			v118 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v120 = 1u32.wrapping_shl(v118 as u32).wrapping_sub(1u32);
			v122 = v120;
			break 'b18;
		}
	}
	'b21: {
		{ let v = splat(((v36 as u32)) as u32); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), v.0[r]); } }
		v125 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
		v126 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v126 >= 32u32)) {
			v129 = ((-1i64 as i32) as u32);
			v136 = v129;
			break 'b21;
		} else {
			v131 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
			v132 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v134 = 1u32.wrapping_shl(v132 as u32).wrapping_sub(1u32);
			v136 = v134;
			break 'b21;
		}
	}
	v138 = 1u64.wrapping_shl(((v91 as u64)) as u32);
	(v140, v141, v142, v143, v144, v145, v146, v147) = (v7, v77, splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }), splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }));
	'l22: loop {
		v148 = any(&v140);
		if v148 {
			v151 = clt_r(v141, splat(v40 as u32));
			v152 = and_r(v140, v151);
			v153 = any(&v152);
			if v153 {
				'b29: {
					{ let v = v141; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v157 = fla((fp as u64).wrapping_add(12800), 4);
					{ let v = splat(v34 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v159 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
					v160 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r))));
					v161 = (((fp as u64).wrapping_add(12800).wrapping_add(first(&v152) as u64 * 4)) as *const u32).read_unaligned();
					v162 = fla((fp as u64).wrapping_add(17920), 4);
					{ let v = v159; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v164 = (v93 as i64);
					v165 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(8 * r))));
					v167 = mul64(splat64(v164 as u64), cat_w(v165, R([vdupq_n_u32(0); 1])));
					v169 = lo::<1, 2>(sar64(v167, ((6i64 as i64) as u32) % 64));
					v173 = lo::<1, 2>(sub64(v167, cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1]))));
					v175 = cge_r(v169, splat(v161 as u32));
					v176 = and_r(v152, v175);
					v177 = bic_r(v152, v176);
					v178 = any(&v177);
					if v178 {
						v182 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v173));
						v183 = sub_r(splat(v93 as u32), v182);
						v187 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v177, v169), 8);
						v189 = shrv64(v187, and_r(lo::<1, 2>(cat_w(v173, R([vdupq_n_u32(0); 1]))), splat(63)));
						v191 = cgt_r(v183, splat(0u32 as u32));
						v192 = and_r(v177, v191);
						v193 = add_r(v169, splat(1u32 as u32));
						v197 = ld_u64(base_on(&v192, 0u64.wrapping_add((v9 as u64))), ix_on(v192, v193), 8);
						v203 = bsl_w(v177, and_r(bsl_w(v192, orr_r(v189, shlv64(v197, and_r(lo::<1, 2>(cat_w(v182, R([vdupq_n_u32(0); 1]))), splat(63)))), v189), splat64(v108 as u64)), splat64(0u64 as u64));
						v206 = v203;
						break 'b29;
					} else {
						v206 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v109 == 0u32)) {
						v209 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
						v210 = cat_w(v209, R([vdupq_n_u32(0); 1]));
						v215 = v210;
						break 'b32;
					} else {
						v213 = and_r(v206, splat64(((v122 as u64)) as u64));
						v215 = v213;
						break 'b32;
					}
				}
				'b35: {
					v217 = bsl_r(v152, (lo::<1, 2>(v215)), v142);
					v218 = (v38 as u64);
					v219 = shr64(v206, (v218 as u32) % 64);
					v222 = lo::<1, 2>(and_r(v219, splat64(((v136 as u64)) as u64)));
					v223 = (v42 as u32);
					{ let v = splat(v44.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v225 = (v10 as u64);
					v226 = (v223 as i32);
					if ((v226 == (0i64 as i32))) {
						v229 = { let w0 = words1(v222); regs1(core::array::from_fn(|j| (((w0[j] as u32)) as f32).to_bits())) };
						v230 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(8 * r))));
						v231 = R(core::array::from_fn::<_, 1, _>(|r| vfmulq_f32_bits(v229.0[r], v230.0[r])));
						v235 = v231;
						break 'b35;
					} else {
						if ((v226 == (2i64 as i32))) {
							v263 = v222;
							v235 = v263;
							break 'b35;
						} else {
							if ((v226 == (1i64 as i32))) {
								v267 = (v225 as u64);
								v271 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v267 as u64))) as *const u32, v222.0[r], v152.0[r])));
								v235 = v271;
								break 'b35;
							} else {
								v273 = f32::from_bits(2139095040u32 as u32);
								v235 = splat(v273.to_bits());
								break 'b35;
							}
						}
					}
				}
				'b42: {
					v236 = bsl_r(v152, v235, v143);
					v239 = bsl_r(v152, ne64(and_r(v206, splat64(v138 as u64)), splat64(0u64 as u64)), v144);
					v240 = fla((fp as u64).wrapping_add(16896), 4);
					{ let v = v217; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					{ let v = v236; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					{ let v = and_r(v239, splat(1)); stj_u8(v152, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v247 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v152, 12);
					v250 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r))));
					v252 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r))));
					v254 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
					v255 = bsl_r(v152, v250, v145);
					v256 = bsl_r(v152, v252, v146);
					v257 = bsl_r(v152, v254, v147);
					if ((v46 != 0u32)) {
						v278 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v11 as u64))) as *const u32, v255.0[r], v152.0[r])));
						v284 = v278;
						break 'b42;
					} else {
						v280 = v257;
						v281 = bic_r(v152, v280);
						v282 = bsl_r(v281, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(1065353216u32).to_bits()));
						v284 = v282;
						break 'b42;
					}
				}
				v285 = mul_r(splat(2u32 as u32), v141);
				v288 = add64(splat64(v12 as u64), mul64(cat_w(v285, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let v = ({ let w0 = words1(v256); regs1(core::array::from_fn(|j| (-(f32::from_bits(w0[j] as u32))).to_bits())) }); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				{ let v = v256; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v292 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r))));
				v293 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r))));
				v294 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v292.0[r], v284.0[r], v293.0[r])));
				{ let i = words1(v285); stj_u32(v152, v294, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v296 = add_r(v285, splat(1u32 as u32));
				v299 = add64(splat64(v12 as u64), mul64(cat_w(v296, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v296); stj_u32(v152, R(core::array::from_fn::<_, 1, _>(|r| vfmulq_f32_bits(v256.0[r], v284.0[r]))), |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if v153 {
					v303 = add_r(v141, splat(v88 as u32));
					(v140, v141, v142, v143, v144, v145, v146, v147) = (v152, v303, v217, v236, v239, v255, v256, v257);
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

