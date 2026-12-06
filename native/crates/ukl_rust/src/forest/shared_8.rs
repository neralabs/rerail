//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `predictForest1LaneKernel`'s chunk of some lanes.
pub(super) unsafe fn id07ffed74a52883b(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: u32;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v129: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v171: u64;
	let mut v173: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v491: R<2>;
	let mut v495: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<4>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v453: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v507: bool;
	let mut v185: u64;
	let mut v187: u32;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v772: u32;
	let mut v194: R<4>;
	let mut v516: R<4>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v522: R<2>;
	let mut v523: u32;
	let mut v524: R<2>;
	let mut v200: u64;
	let mut v202: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v525: bool;
	let mut v775: u32;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: bool;
	let mut v210: R<4>;
	let mut v541: bool;
	let mut v527: R<2>;
	let mut v777: u16;
	let mut v778: R<2>;
	let mut v779: R<4>;
	let mut v781: R<2>;
	let mut v782: R<4>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: u32;
	let mut v788: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v796: R<2>;
	let mut v798: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v803: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v831: R<2>;
	let mut v834: R<4>;
	let mut v835: R<2>;
	let mut v837: R<2>;
	let mut v840: R<4>;
	let mut v841: R<2>;
	let mut v216: u64;
	let mut v218: u32;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: f32;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v823: u32;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v734: R<2>;
	let mut v735: R<4>;
	let mut v737: R<2>;
	let mut v742: R<4>;
	let mut v743: R<2>;
	let mut v745: R<2>;
	let mut v746: R<4>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v753: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v231: u64;
	let mut v233: u32;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v554: R<4>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v563: R<4>;
	let mut v564: u64;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v570: R<4>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: bool;
	let mut v581: R<4>;
	let mut v583: R<4>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v590: R<2>;
	let mut v595: R<2>;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v611: R<2>;
	let mut v614: R<2>;
	let mut v769: R<2>;
	let mut v245: u64;
	let mut v247: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v632: R<4>;
	let mut v634: R<4>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v641: R<2>;
	let mut v646: R<2>;
	let mut v651: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v657: R<2>;
	let mut v662: R<2>;
	let mut v667: R<2>;
	let mut v672: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v682: R<2>;
	let mut v687: R<4>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v697: R<4>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v707: R<2>;
	let mut v713: R<2>;
	let mut v716: R<2>;
	let mut v259: u64;
	let mut v261: u32;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: bool;
	let mut v729: u32;
	let mut v273: u64;
	let mut v275: u32;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v298: R<4>;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v320: u64;
	let mut v322: u32;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v334: u64;
	let mut v336: u32;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v342: R<2>;
	let mut v348: u64;
	let mut v350: u32;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v362: u64;
	let mut v364: u32;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v376: u64;
	let mut v378: u32;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v390: u64;
	let mut v392: u32;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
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
		v106 = bsl_r(v14, { let w0 = words2(v105); let w1 = words2(splat(v104 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v107 = bsl_r(v14, { let w0 = words2(v105); let w1 = words2(splat(v104 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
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
			v122 = bsl_r(v118, { let w0 = words2(v109); let w1 = words2(splat(v121 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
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
								v175 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v171, ((v173 as u16)), v124[0], v124[1]);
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
								v189 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v185, ((v187 as u16)), v124[0], v124[1]);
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
								v204 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v200, ((v202 as u16)), v124[0], v124[1]);
								v205 = v204;
								v208 = v205;
								break 'b49;
							} else {
								v208 = splat(0u32 as u32);
								break 'b49;
							}
						}
						'b62: {
							{ let v = v208; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v135, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v210 = fla((fp as u64).wrapping_add(18432), 4);
							if ((3u32 < v61)) {
								v216 = v16.wrapping_add((((3u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v218 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v220 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v216, ((v218 as u16)), v124[0], v124[1]);
								v221 = v220;
								v224 = v221;
								break 'b62;
							} else {
								v224 = splat(0u32 as u32);
								break 'b62;
							}
						}
						'b75: {
							{ let v = v224; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v135, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							if ((4u32 < v61)) {
								v231 = v16.wrapping_add((((4u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v233 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v235 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v231, ((v233 as u16)), v124[0], v124[1]);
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
								v249 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v245, ((v247 as u16)), v124[0], v124[1]);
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
								v263 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v259, ((v261 as u16)), v124[0], v124[1]);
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
								v277 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v273, ((v275 as u16)), v124[0], v124[1]);
								v278 = v277;
								v281 = v278;
								break 'b96;
							} else {
								v281 = splat(0u32 as u32);
								break 'b96;
							}
						}
						v284 = bsl_r(v135, orr_r(v179, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v285 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(4 * r))));
						v286 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r))));
						v289 = bsl_r(v135, orr_r(v285, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v286.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v292 = bsl_r(v135, orr_r(v239, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v253.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v295 = bsl_r(v135, orr_r(v267, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v281.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						if ((!v128)) {
							'b101: {
								v298 = fla((fp as u64).wrapping_add(19712), 4);
								if ((8u32 < v61)) {
									v305 = v16.wrapping_add((((8u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v307 = (((v17.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v309 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v305, ((v307 as u16)), v124[0], v124[1]);
									v310 = v309;
									v313 = v310;
									break 'b101;
								} else {
									v313 = splat(0u32 as u32);
									break 'b101;
								}
							}
							'b104: {
								{ let v = v313; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v135, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								if ((9u32 < v61)) {
									v320 = v16.wrapping_add((((9u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v322 = (((v17.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v324 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v320, ((v322 as u16)), v124[0], v124[1]);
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
									v338 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v334, ((v336 as u16)), v124[0], v124[1]);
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
									v352 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v348, ((v350 as u16)), v124[0], v124[1]);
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
									v366 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v362, ((v364 as u16)), v124[0], v124[1]);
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
									v380 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v376, ((v378 as u16)), v124[0], v124[1]);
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
									v394 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v390, ((v392 as u16)), v124[0], v124[1]);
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
									v408 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v135[0], v135[1], v404, ((v406 as u16)), v124[0], v124[1]);
									v409 = v408;
									v412 = v409;
									break 'b122;
								} else {
									v412 = splat(0u32 as u32);
									break 'b122;
								}
							}
							v413 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r))));
							v416 = bsl_r(v135, orr_r(v413, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v328.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v419 = bsl_r(v135, orr_r(v342, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v422 = bsl_r(v135, orr_r(v370, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v384.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v425 = bsl_r(v135, orr_r(v398, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v412.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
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
					{ let v = v427; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v431 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
					v432 = v431;
					v433 = v428;
					v434 = { let v = words2(v432); let l = words2(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v436 = v434;
					{ let v = v159; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v439 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
					v441 = { let v = words2(v439); let l = words2(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v443 = v441;
					{ let v = v160; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v446 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
					v448 = { let v = words2(v446); let l = words2(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v450 = v448;
					{ let v = v161; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v453 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
					v455 = { let v = words2(v453); let l = words2(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v457 = v455;
					if ((!v128)) {
						{ let v = v162; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v463 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
						v465 = { let v = words2(v463); let l = words2(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v467 = v465;
						{ let v = v163; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v470 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
						v472 = { let v = words2(v470); let l = words2(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v474 = v472;
						{ let v = v164; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v477 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
						v479 = { let v = words2(v477); let l = words2(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v481 = v479;
						{ let v = v165; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v484 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
						v486 = { let v = words2(v484); let l = words2(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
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
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v149 = fla((fp as u64).wrapping_add(18432), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v151 = v127;
			v152 = and_r(v118, v151);
			v153 = any(&v152);
			if v153 {
				v491 = add_r(v122, splat(1u32 as u32));
				v495 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v152, v491), 4);
				v499 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v152, v122), 4);
				v500 = add_r(v499, v107);
				(v504, v505, v506) = (v152, v500, v32);
				'l28: loop {
					v507 = any(&v504);
					if v507 {
						v510 = clt_r(v505, v495);
						v511 = and_r(v504, v510);
						v512 = any(&v511);
						if v512 {
							v516 = mul64(cat_w(v505, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
							v518 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v511, v505), 4);
							v519 = v518;
							(v522, v523, v524) = (v511, 0u32, v519);
							'l45: loop {
								'b59: {
									v525 = any(&v522);
									if v525 {
										'b63: {
											v541 = (v523 < v63);
											if v541 {
												v546 = bsl_r(v522, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v524.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v541 { u32::MAX } else { 0 }));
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
												{ let v = v524; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v551, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v558 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r))));
												v559 = mul_r(v558, splat(2u32 as u32));
												v563 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v551, v559), 8);
												v564 = v18.wrapping_add(8u64);
												v565 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r))));
												v566 = mul_r(v565, splat(2u32 as u32));
												v570 = ld_u64((0u64.wrapping_add((v564 as u64))) as *const u8, ix_on(v551, v566), 8);
												v571 = lo::<2, 4>(v563);
												v573 = lo::<2, 4>(shr64(v563, (32u64 as u32) % 64));
												v574 = lo::<2, 4>(v570);
												v576 = lo::<2, 4>(shr64(v570, (32u64 as u32) % 64));
												v577 = and_r(v571, splat(65535u32 as u32));
												v578 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v571.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v128 {
													v581 = fla((fp as u64).wrapping_add(23552), 4);
													{ let v = v577; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v551, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v583 = fla((fp as u64).wrapping_add(24576), 4);
													{ let v = v142; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v551, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v585 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
													v586 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v585.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v590 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v586, splat(0u32 as u32)), splat(1))), v139);
													v595 = orr_r(v590, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v586, splat(1u32 as u32)), splat(1))), v140));
													v600 = orr_r(v595, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v586, splat(2u32 as u32)), splat(1))), v141));
													v603 = sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v586, splat(3u32 as u32)), splat(1)));
													v604 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r))));
													v606 = orr_r(v600, and_r(v603, v604));
													v607 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
													v611 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v606.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v607, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v614 = v611;
													break 'b82;
												} else {
													if v129 {
														v632 = fla((fp as u64).wrapping_add(23552), 4);
														{ let v = v577; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v551, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v634 = fla((fp as u64).wrapping_add(24576), 4);
														{ let v = v142; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v551, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v636 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
														v637 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v636.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
														v641 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v637, splat(0u32 as u32)), splat(1))), v139);
														v646 = orr_r(v641, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v637, splat(1u32 as u32)), splat(1))), v140));
														v651 = orr_r(v646, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v637, splat(2u32 as u32)), splat(1))), v141));
														v654 = sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v637, splat(3u32 as u32)), splat(1)));
														v655 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r))));
														v657 = orr_r(v651, and_r(v654, v655));
														v662 = orr_r(v657, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v637, splat(4u32 as u32)), splat(1))), v143));
														v667 = orr_r(v662, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v637, splat(5u32 as u32)), splat(1))), v144));
														v672 = orr_r(v667, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v637, splat(6u32 as u32)), splat(1))), v145));
														v677 = orr_r(v672, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v637, splat(7u32 as u32)), splat(1))), v146));
														v678 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
														v682 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v677.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v678, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
														v614 = v682;
														break 'b82;
													} else {
														v687 = add64(splat64(v16 as u64), mul64(cat_w(mul_r(v577, splat(v67 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v691 = { let c0: R<2> = and_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v571.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)); i10cd3d73d290fcb0(cx, fp.wrapping_add(23552), v551[0], v551[1], v687[0], v687[1], v687[2], v687[3], c0[0], c0[1], v124[0], v124[1]) };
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
												v626 = cne_r(orr_r(v619, and_r(v622, and_r(v621, splat(1)))), R([vdupq_n_u32(0); 2]));
												v628 = ceq_r(v578, splat(2u32 as u32));
												v629 = and_r(v551, v628);
												v630 = any(&v629);
												if v630 {
													v697 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v573, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v699 = and_r(v614, splat(0xffff));
													v700 = clt_r(v699, splat(512u32 as u32));
													v701 = v700;
													v702 = and_r(v629, v701);
													v707 = lda_u32(add64(v697, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v699.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v702);
													v713 = bsl_r(v629, and_r(v700, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v707.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v699, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v626);
													v716 = v713;
													break 'b90;
												} else {
													v716 = v626;
													break 'b90;
												}
											}
											v718 = sub_r(R([vdupq_n_u32(0); 2]), and_r(v716, splat(1)));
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
									v531 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v529.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v532 = and_r(v528, v531);
									v533 = f32::from_bits(2143289344u32 as u32);
									{ let v = splat(v533.to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v532, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									{ let v = splat(v533.to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v532, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v536 = orr_r(v506, v532);
									v537 = bic_r(v528, v536);
									v538 = bic_r(v537, v117);
									v539 = any(&v538);
									if v539 {
										v734 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v529, splat((1i64 as i32) as u32)));
										v735 = fla((fp as u64).wrapping_add(19712), 4);
										v737 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v538, v505), 4);
										{ let v = v737; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v538, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v742 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v538, v734), 8);
										v743 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r))));
										v745 = (lo::<2, 4>(v742));
										v746 = fla((fp as u64).wrapping_add(23552), 4);
										{ let v = v745; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v538, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v748 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
										v749 = v748;
										v750 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(4 * r))));
										v751 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v743.0[r], v749.0[r], v750.0[r])));
										{ let v = v751; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v538, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v753 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r))));
										{ let v = ((lo::<2, 4>(shr64(v742, (32u64 as u32) % 64)))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v538, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v758 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
										v759 = v758;
										v760 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r))));
										v761 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v753.0[r], v759.0[r], v760.0[r])));
										{ let v = v761; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v538, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
							v778 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(4 * r))));
							v779 = fla((fp as u64).wrapping_add(23552), 4);
							{ let v = v778; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v781 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
							v782 = fla((fp as u64).wrapping_add(24576), 4);
							{ let v = v781; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v784 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r))));
							v785 = v784;
							v786 = v785;
							v787 = (v777 as u32);
							v788 = { let v = words2(v786); let l = words2(splat(v787 as u32)); let b = bits(&v118); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							{ let v = v788; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v791 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r))));
							v792 = v791;
							v793 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v793.0[r], v792.0[r]))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v796 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = v796; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v798 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = v798; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v800 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r))));
							v801 = v800;
							v803 = { let v = words2(v801); let l = words2(splat(v787 as u32)); let b = bits(&v118); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							{ let v = v803; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v806 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r))));
							v807 = v806;
							v808 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v808.0[r], v807.0[r]))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
				v834 = add64(splat64(v24 as u64), mul64(cat_w(v831, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v835 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(4 * r))));
				{ let i = words2(v831); stj_u32(v815, v835, |j| ((0u64.wrapping_add((v24 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v837 = add_r(v831, splat(1u32 as u32));
				v840 = add64(splat64(v24 as u64), mul64(cat_w(v837, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v841 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r))));
				{ let i = words2(v837); stj_u32(v815, v841, |j| ((0u64.wrapping_add((v24 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn id3ec0df854e6d4b8(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<2>;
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
	let mut v42: R<2>;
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
	let mut v105: R<2>;
	let mut v106: u32;
	let mut v107: R<2>;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: u32;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v131: bool;
	let mut v132: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v518: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v304: R<4>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: u32;
	let mut v312: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v313: bool;
	let mut v327: bool;
	let mut v315: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: f32;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v250: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v488: R<2>;
	let mut v489: R<4>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v340: R<4>;
	let mut v345: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v364: R<2>;
	let mut v369: R<2>;
	let mut v374: R<2>;
	let mut v379: R<2>;
	let mut v383: R<2>;
	let mut v430: R<2>;
	let mut v385: R<2>;
	let mut v389: R<2>;
	let mut v394: R<2>;
	let mut v399: R<2>;
	let mut v404: R<2>;
	let mut v409: R<2>;
	let mut v414: R<2>;
	let mut v419: R<2>;
	let mut v424: R<2>;
	let mut v428: R<2>;
	let mut v514: R<2>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v451: R<4>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v461: R<2>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v471: R<2>;
	let mut v474: R<2>;
	let mut v478: R<2>;
	let mut v481: R<2>;
	let mut v483: u32;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	'b5: {
		v19 = k;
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
		v42 = R([vdupq_n_u32(0); 2]);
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
		v112 = bsl_r(v19, { let w0 = words2(v111); let w1 = words2(splat(v110 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v113 = bsl_r(v19, { let w0 = words2(v111); let w1 = words2(splat(v110 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = bsl_r(v19, { let w0 = words2(v115); let w1 = words2(splat(v116 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v119 = sub_r(v115, mul_r(v117, splat(v116 as u32)));
		v121 = add_r(mul_r(v119, splat(v67 as u32)), v117);
		v123 = (((v21.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v124 = clt_r(v115, splat(v65 as u32));
		v126 = and_r(v124, clt_r(v119, splat(v123 as u32)));
		v127 = v126;
		v128 = and_r(v19, v127);
		v129 = any(&v128);
		if v129 {
			'b15: {
				v131 = (v69 <= 8u32);
				v132 = fla((fp as u64).wrapping_add(19200), 4);
				if ((0u32 < v69)) {
					v141 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(0u64), v119[0], v119[1]);
					v144 = v141;
					break 'b15;
				} else {
					v144 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				{ let v = v144; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v128, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				if ((1u32 < v69)) {
					v149 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(32u64), v119[0], v119[1]);
					v152 = v149;
					break 'b21;
				} else {
					v152 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v156 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(64u64), v119[0], v119[1]);
					v159 = v156;
					break 'b24;
				} else {
					v159 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v163 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(96u64), v119[0], v119[1]);
					v166 = v163;
					break 'b27;
				} else {
					v166 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v170 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(128u64), v119[0], v119[1]);
					v173 = v170;
					break 'b30;
				} else {
					v173 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v177 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(160u64), v119[0], v119[1]);
					v180 = v177;
					break 'b33;
				} else {
					v180 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v184 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(192u64), v119[0], v119[1]);
					v187 = v184;
					break 'b36;
				} else {
					v187 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v191 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(224u64), v119[0], v119[1]);
					v194 = v191;
					break 'b39;
				} else {
					v194 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v195 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r))));
				v197 = orr_r(v195, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v152.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v199 = orr_r(v159, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v166.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v201 = orr_r(v173, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v180.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v203 = orr_r(v187, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				if ((!v131)) {
					'b45: {
						if ((8u32 < v69)) {
							v225 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(256u64), v119[0], v119[1]);
							v228 = v225;
							break 'b45;
						} else {
							v228 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v232 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(288u64), v119[0], v119[1]);
							v235 = v232;
							break 'b51;
						} else {
							v235 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v239 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(320u64), v119[0], v119[1]);
							v242 = v239;
							break 'b57;
						} else {
							v242 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v246 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(352u64), v119[0], v119[1]);
							v249 = v246;
							break 'b65;
						} else {
							v249 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						v250 = fla((fp as u64).wrapping_add(24320), 4);
						if ((12u32 < v69)) {
							v254 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(384u64), v119[0], v119[1]);
							v257 = v254;
							break 'b74;
						} else {
							v257 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						{ let v = v257; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v128, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						if ((13u32 < v69)) {
							v262 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(416u64), v119[0], v119[1]);
							v265 = v262;
							break 'b82;
						} else {
							v265 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v269 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(448u64), v119[0], v119[1]);
							v272 = v269;
							break 'b88;
						} else {
							v272 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v276 = i66cf9dbff1180a05(cx, fp.wrapping_add(26624), v128[0], v128[1], v21.wrapping_add(480u64), v119[0], v119[1]);
							v279 = v276;
							break 'b93;
						} else {
							v279 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v281 = orr_r(v228, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v235.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v283 = orr_r(v242, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v249.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v284 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r))));
					v286 = orr_r(v284, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v265.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v288 = orr_r(v272, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v279.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(v209, v210, v211, v212) = (v281, v283, v286, v288);
					break 'b44;
				} else {
					(v209, v210, v211, v212) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v213 = add_r(v117, splat(1u32 as u32));
			v217 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v128, v213), 4);
			v221 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v128, v117), 4);
			v222 = add_r(v221, v113);
			(v290, v291, v292, v293, v294) = (v128, v222, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v295 = any(&v290);
				if v295 {
					v298 = clt_r(v291, v217);
					v299 = and_r(v290, v298);
					v300 = any(&v299);
					if v300 {
						v304 = mul64(cat_w(v291, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v306 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v299, v291), 4);
						v307 = v306;
						(v310, v311, v312) = (v299, 0u32, v307);
						'l56: loop {
							'b64: {
								v313 = any(&v310);
								if v313 {
									'b66: {
										v327 = (v311 < v71);
										if v327 {
											v332 = bsl_r(v310, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v312.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v327 { u32::MAX } else { 0 }));
											v335 = v332;
											break 'b66;
										} else {
											v335 = splat(if v327 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v336 = v335;
									v337 = and_r(v310, v336);
									v338 = any(&v337);
									if v338 {
										'b81: {
											v340 = fla((fp as u64).wrapping_add(24320), 4);
											{ let v = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v312.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v337, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v345 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r))));
											v349 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v337, v345), 4);
											v350 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r))));
											v351 = add_r(v350, splat(1u32 as u32));
											v355 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v337, v351), 4);
											v356 = and_r(v349, splat(65535u32 as u32));
											v357 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v349.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v131 {
												v360 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v364 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v360, splat(0u32 as u32)), splat(1))), v197);
												v369 = orr_r(v364, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v360, splat(1u32 as u32)), splat(1))), v199));
												v374 = orr_r(v369, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v360, splat(2u32 as u32)), splat(1))), v201));
												v379 = orr_r(v374, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v360, splat(3u32 as u32)), splat(1))), v203));
												v383 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v379.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v356, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v430 = v383;
												break 'b81;
											} else {
												v385 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v389 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v385, splat(0u32 as u32)), splat(1))), v197);
												v394 = orr_r(v389, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v385, splat(1u32 as u32)), splat(1))), v199));
												v399 = orr_r(v394, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v385, splat(2u32 as u32)), splat(1))), v201));
												v404 = orr_r(v399, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v385, splat(3u32 as u32)), splat(1))), v203));
												v409 = orr_r(v404, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v385, splat(4u32 as u32)), splat(1))), v209));
												v414 = orr_r(v409, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v385, splat(5u32 as u32)), splat(1))), v210));
												v419 = orr_r(v414, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v385, splat(6u32 as u32)), splat(1))), v211));
												v424 = orr_r(v419, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v385, splat(7u32 as u32)), splat(1))), v212));
												v428 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v424.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v356, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v430 = v428;
												break 'b81;
											}
										}
										'b87: {
											v431 = ceq_r(v357, splat(1u32 as u32));
											v432 = clt_r(v430, v355);
											v433 = and_r(v431, splat(1));
											v435 = and_r(v433, and_r(v432, splat(1)));
											v436 = ceq_r(v357, splat(0u32 as u32));
											v437 = ceq_r(v430, v355);
											v438 = and_r(v436, splat(1));
											v442 = cne_r(orr_r(v435, and_r(v438, and_r(v437, splat(1)))), R([vdupq_n_u32(0); 2]));
											v444 = ceq_r(v357, splat(2u32 as u32));
											v445 = and_r(v337, v444);
											v446 = any(&v445);
											if v446 {
												v451 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v355, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v453 = and_r(v430, splat(0xffff));
												v454 = clt_r(v453, splat(512u32 as u32));
												v455 = v454;
												v456 = and_r(v445, v455);
												v461 = lda_u32(add64(v451, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v453.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v456);
												v467 = bsl_r(v445, and_r(v454, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v461.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v453, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v442);
												v470 = v467;
												break 'b87;
											} else {
												v470 = v442;
												break 'b87;
											}
										}
										v471 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r))));
										v474 = add_r(v471, sub_r(splat(3u32 as u32), and_r(v470, splat(1))));
										v478 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v337, v474), 4);
										v481 = bsl_r(v337, v478, v312);
										if v338 {
											v483 = v311.wrapping_add(1u32);
											(v310, v311, v312) = (v337, v483, v481);
											continue 'l56;
										} else {
											v315 = v481;
											break 'b64;
										}
									} else {
										v315 = v312;
										break 'b64;
									}
								} else {
									v315 = v312;
									break 'b64;
								}
							}
							'b73: {
								v316 = v315;
								v318 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v316.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v319 = and_r(v299, v318);
								v320 = f32::from_bits(2143289344u32 as u32);
								v321 = bsl_r(v319, splat(v320.to_bits()), v293);
								v322 = bsl_r(v319, splat(v320.to_bits()), v294);
								v323 = orr_r(v292, v319);
								v324 = bic_r(v299, v323);
								v325 = any(&v324);
								if v325 {
									v488 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v316, splat((1i64 as i32) as u32)));
									v489 = fla((fp as u64).wrapping_add(24320), 4);
									v491 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v324, v291), 4);
									{ let v = v491; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v324, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v493 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r))));
									v494 = mul_r(splat(2u32 as u32), v488);
									v498 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v324, v494), 4);
									v499 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v493.0[r], v498.0[r], v322.0[r])));
									v500 = bsl_r(v324, v499, v322);
									v501 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r))));
									v502 = add_r(v494, splat(1u32 as u32));
									v506 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v324, v502), 4);
									v507 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v501.0[r], v506.0[r], v321.0[r])));
									v508 = bsl_r(v324, v507, v321);
									(v511, v512) = (v508, v500);
									break 'b73;
								} else {
									(v511, v512) = (v321, v322);
									break 'b73;
								}
							}
							if v325 {
								v514 = add_r(v291, splat(v73 as u32));
								(v290, v291, v292, v293, v294) = (v324, v514, v323, v511, v512);
								continue 'l46;
							} else {
								(v136, v137) = (v512, v511);
								break 'b14;
							}
						}
					} else {
						(v136, v137) = (v294, v293);
						break 'b14;
					}
				} else {
					(v136, v137) = (v294, v293);
					break 'b14;
				}
			}
		} else {
			(v136, v137) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v518 = mul_r(splat((2i64 as i32) as u32), v107);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(v518), splat64(4u64 as u64))), v19, v136);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v518, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v19, v137);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(16) as *mut R<2>).write_unaligned(v19);
	(st.add(48) as *mut u32).write_unaligned(v73);
	(st.add(64) as *mut u32).write_unaligned(v110);
	(st.add(80) as *mut R<2>).write_unaligned(v112);
	(st.add(112) as *mut R<2>).write_unaligned(v113);
	(st.add(144) as *mut R<2>).write_unaligned(v121);
	(st.add(176) as *mut R<2>).write_unaligned(v126);
	(st.add(208) as *mut R<2>).write_unaligned(v128);
	(st.add(240) as *mut bool).write_unaligned(v129);
	(st.add(256) as *mut R<2>).write_unaligned(v136);
	(st.add(288) as *mut R<2>).write_unaligned(v137);
	return 1;
}

/// `markCodesKernel`'s chunk of some lanes.
pub(super) unsafe fn idc60c4f01d53157b(cx: Cx, k: R<2>) {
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

/// `countFlatTreesBatchKernel`'s chunk of every lane.
pub(super) unsafe fn ideb6488096bbecbf(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<2>;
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
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: bool;
	let mut v126: u64;
	let mut v138: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v149: bool;
	let mut v153: u64;
	let mut v154: i16;
	let mut v159: u64;
	let mut v160: i16;
	let mut v193: u64;
	let mut v195: u32;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v205: u32;
	let mut v206: u32;
	let mut v165: u64;
	let mut v166: i32;
	let mut v167: u64;
	let mut v168: i32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v213: u8;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u8;
	let mut v217: u32;
	let mut v173: u64;
	let mut v174: i32;
	let mut v175: u64;
	let mut v176: i32;
	let mut v226: u64;
	let mut v230: i16;
	let mut v234: u32;
	let mut v181: u64;
	let mut v182: i32;
	let mut v183: u64;
	let mut v184: i32;
	let mut v220: bool;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v248: u32;
	let mut v352: u64;
	let mut v353: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v244: u32;
	let mut v253: u32;
	let mut v256: u32;
	let mut v357: u64;
	let mut v358: i16;
	let mut v373: bool;
	let mut v374: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v365: u64;
	let mut v366: i16;
	let mut v367: u32;
	let mut v369: u32;
	let mut v263: i16;
	let mut v278: bool;
	let mut v279: u32;
	let mut v376: u32;
	let mut v377: i16;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v428: u64;
	let mut v432: u64;
	let mut v437: u32;
	let mut v439: u32;
	let mut v270: u64;
	let mut v271: i16;
	let mut v272: u32;
	let mut v274: u32;
	let mut v391: u64;
	let mut v392: i16;
	let mut v281: u32;
	let mut v282: i16;
	let mut v284: u32;
	let mut v287: u64;
	let mut v288: u64;
	let mut v290: u64;
	let mut v291: u32;
	let mut v333: u64;
	let mut v337: u64;
	let mut v342: u32;
	let mut v344: u32;
	let mut v397: u64;
	let mut v398: i16;
	let mut v296: u64;
	let mut v297: i16;
	let mut v403: u64;
	let mut v404: i32;
	let mut v405: u64;
	let mut v406: i32;
	let mut v302: u64;
	let mut v303: i16;
	let mut v411: u64;
	let mut v412: i32;
	let mut v413: u64;
	let mut v414: i32;
	let mut v308: u64;
	let mut v309: i32;
	let mut v310: u64;
	let mut v311: i32;
	let mut v419: u64;
	let mut v420: i32;
	let mut v421: u64;
	let mut v422: i32;
	let mut v316: u64;
	let mut v317: i32;
	let mut v318: u64;
	let mut v319: i32;
	let mut v324: u64;
	let mut v325: i32;
	let mut v326: u64;
	let mut v327: i32;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 2]);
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
						v131 = (((v120.wrapping_add(0u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v132 = (v131 > 0u32);
						v135 = v132;
						break 'b25;
					} else {
						v135 = v122;
						break 'b25;
					}
				}
				'b30: {
					if v135 {
						v138 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v141 = v11.wrapping_add((((v138 as u64)).wrapping_mul(40u64)));
						v142 = (fp as u64).wrapping_add(18432);
						core::ptr::copy((v141 as u64) as *const u8, (v142 as u64) as *mut u8, 40);
						v144 = (fp as u64).wrapping_add(18464);
						v145 = (((v144 as u64)) as *const u32).read_unaligned();
						if ((v145 == 0u32)) {
							v149 = false;
							break 'b30;
						} else {
							v153 = (fp as u64).wrapping_add(18436);
							v154 = (((v153 as u64)) as *const i16).read_unaligned();
							if ((((v154 as i32)) < (0i64 as i32))) {
								v149 = false;
								break 'b30;
							} else {
								v159 = (fp as u64).wrapping_add(18438);
								v160 = (((v159 as u64)) as *const i16).read_unaligned();
								if ((((v160 as i32)) < (0i64 as i32))) {
									v149 = false;
									break 'b30;
								} else {
									v165 = (fp as u64).wrapping_add(18448);
									v166 = (((v165 as u64)) as *const i32).read_unaligned();
									v167 = (fp as u64).wrapping_add(18460);
									v168 = (((v167 as u64)) as *const i32).read_unaligned();
									if ((v166.wrapping_add(v168) == (0i64 as i32))) {
										v149 = false;
										break 'b30;
									} else {
										v173 = (fp as u64).wrapping_add(18440);
										v174 = (((v173 as u64)) as *const i32).read_unaligned();
										v175 = (fp as u64).wrapping_add(18452);
										v176 = (((v175 as u64)) as *const i32).read_unaligned();
										if ((v174.wrapping_add(v176) == (0i64 as i32))) {
											v149 = false;
											break 'b30;
										} else {
											v181 = (fp as u64).wrapping_add(18444);
											v182 = (((v181 as u64)) as *const i32).read_unaligned();
											v183 = (fp as u64).wrapping_add(18456);
											v184 = (((v183 as u64)) as *const i32).read_unaligned();
											if ((v182.wrapping_add(v184) == (0i64 as i32))) {
												v149 = false;
												break 'b30;
											} else {
												v149 = true;
												break 'b30;
											}
										}
									}
								}
							}
						}
					} else {
						v149 = v135;
						break 'b30;
					}
				}
				if ((!v149)) {
					(((v85 as u64)) as *mut u32).write_unaligned(1u32);
					(((v93 as u64)) as *mut u32).write_unaligned(2147483648u32);
					break 'b24;
				} else {
					v193 = v20.wrapping_add(0u64);
					v195 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					(((v193 as u64)) as *mut u32).write_unaligned(v195);
					(((v21.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(((v22.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(v202, v203, v204, v205, v206) = (1u32, 0u32, 0u32, 0u32, 0u32);
					'l37: loop {
						'b50: {
							'b55: {
								v207 = v202.wrapping_sub(1u32);
								v208 = (v207 as u64);
								v211 = (((v20.wrapping_add(v208.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
								v213 = (((v21.wrapping_add(v208) as u64)) as *const u8).read_unaligned();
								v214 = (v213 as u32);
								v215 = v22.wrapping_add(v208);
								v216 = (((v215 as u64)) as *const u8).read_unaligned();
								v217 = (v216 as u32);
								if ((v217 == 0u32)) {
									v226 = (v211 as u64);
									v230 = (((v11.wrapping_add(v226.wrapping_mul(40u64)).wrapping_add(4u64) as u64)) as *const i16).read_unaligned();
									v234 = (((v8.wrapping_add((((v230 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v234 & 65535u32)) == 65535u32)) {
										(v220, v221, v222, v223, v224) = (false, v203, v205, v204, v206);
										break 'b50;
									} else {
										'b58: {
											v248 = v203.wrapping_add(1u32);
											if ((((v234.wrapping_shr(24u32 as u32) & 255u32)) == 2u32)) {
												v253 = v204.wrapping_add(1u32);
												v256 = v253;
												break 'b58;
											} else {
												v256 = v204;
												break 'b58;
											}
										}
										'b72: {
											(((v215 as u64)) as *mut u8).write_unaligned(1u8);
											v259 = v12.wrapping_add(v226.wrapping_mul(4u64));
											v260 = v214.wrapping_add(1u32);
											if ((v260 < v121)) {
												v263 = (((v259 as u64)) as *const i16).read_unaligned();
												if ((((v263 as i32)) >= (0i64 as i32))) {
													v270 = v120.wrapping_add((((v260 as u64)).wrapping_mul(8u64)));
													v271 = (((v259 as u64)) as *const i16).read_unaligned();
													v272 = (v271 as u32);
													v274 = (((v270.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v272 < v274)) {
														v281 = (((v270 as u64)) as *const u32).read_unaligned();
														v282 = (((v259 as u64)) as *const i16).read_unaligned();
														v284 = v281.wrapping_add(((v282 as u32)));
														v287 = v11.wrapping_add((((v284 as u64)).wrapping_mul(40u64)));
														v288 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v287 as u64) as *const u8, (v288 as u64) as *mut u8, 40);
														v290 = (fp as u64).wrapping_add(18464);
														v291 = (((v290 as u64)) as *const u32).read_unaligned();
														if ((v291 == 0u32)) {
															(v278, v279) = (false, v284);
															break 'b72;
														} else {
															v296 = (fp as u64).wrapping_add(18436);
															v297 = (((v296 as u64)) as *const i16).read_unaligned();
															if ((((v297 as i32)) < (0i64 as i32))) {
																(v278, v279) = (false, v284);
																break 'b72;
															} else {
																v302 = (fp as u64).wrapping_add(18438);
																v303 = (((v302 as u64)) as *const i16).read_unaligned();
																if ((((v303 as i32)) < (0i64 as i32))) {
																	(v278, v279) = (false, v284);
																	break 'b72;
																} else {
																	v308 = (fp as u64).wrapping_add(18448);
																	v309 = (((v308 as u64)) as *const i32).read_unaligned();
																	v310 = (fp as u64).wrapping_add(18460);
																	v311 = (((v310 as u64)) as *const i32).read_unaligned();
																	if ((v309.wrapping_add(v311) == (0i64 as i32))) {
																		(v278, v279) = (false, v284);
																		break 'b72;
																	} else {
																		v316 = (fp as u64).wrapping_add(18440);
																		v317 = (((v316 as u64)) as *const i32).read_unaligned();
																		v318 = (fp as u64).wrapping_add(18452);
																		v319 = (((v318 as u64)) as *const i32).read_unaligned();
																		if ((v317.wrapping_add(v319) == (0i64 as i32))) {
																			(v278, v279) = (false, v284);
																			break 'b72;
																		} else {
																			v324 = (fp as u64).wrapping_add(18444);
																			v325 = (((v324 as u64)) as *const i32).read_unaligned();
																			v326 = (fp as u64).wrapping_add(18456);
																			v327 = (((v326 as u64)) as *const i32).read_unaligned();
																			if ((v325.wrapping_add(v327) == (0i64 as i32))) {
																				(v278, v279) = (false, v284);
																				break 'b72;
																			} else {
																				(v278, v279) = (true, v284);
																				break 'b72;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v278, v279) = (false, 0u32);
														break 'b72;
													}
												} else {
													(v278, v279) = (false, 0u32);
													break 'b72;
												}
											} else {
												(v278, v279) = (false, 0u32);
												break 'b72;
											}
										}
										if v278 {
											v333 = (v202 as u64);
											(((v20.wrapping_add(v333.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v279);
											v337 = v21.wrapping_add(v333);
											(((v337 as u64)) as *mut u8).write_unaligned(((v260 as u8)));
											(((v22.wrapping_add(v333) as u64)) as *mut u8).write_unaligned(0u8);
											v342 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v342, v248, v256, v205, v206);
											break 'b55;
										} else {
											v344 = v205.wrapping_add(1u32);
											if ((v260 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v260);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v206);
												break 'b55;
											}
										}
									}
								} else {
									if ((v217 == 1u32)) {
										'b61: {
											(((v215 as u64)) as *mut u8).write_unaligned(2u8);
											v352 = v12.wrapping_add((((v211 as u64)).wrapping_mul(4u64)));
											v353 = v214.wrapping_add(1u32);
											if ((v353 < v121)) {
												v357 = v352.wrapping_add(2u64);
												v358 = (((v357 as u64)) as *const i16).read_unaligned();
												if ((((v358 as i32)) >= (0i64 as i32))) {
													v365 = v120.wrapping_add((((v353 as u64)).wrapping_mul(8u64)));
													v366 = (((v357 as u64)) as *const i16).read_unaligned();
													v367 = (v366 as u32);
													v369 = (((v365.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v367 < v369)) {
														v376 = (((v365 as u64)) as *const u32).read_unaligned();
														v377 = (((v357 as u64)) as *const i16).read_unaligned();
														v379 = v376.wrapping_add(((v377 as u32)));
														v382 = v11.wrapping_add((((v379 as u64)).wrapping_mul(40u64)));
														v383 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v382 as u64) as *const u8, (v383 as u64) as *mut u8, 40);
														v385 = (fp as u64).wrapping_add(18464);
														v386 = (((v385 as u64)) as *const u32).read_unaligned();
														if ((v386 == 0u32)) {
															(v373, v374) = (false, v379);
															break 'b61;
														} else {
															v391 = (fp as u64).wrapping_add(18436);
															v392 = (((v391 as u64)) as *const i16).read_unaligned();
															if ((((v392 as i32)) < (0i64 as i32))) {
																(v373, v374) = (false, v379);
																break 'b61;
															} else {
																v397 = (fp as u64).wrapping_add(18438);
																v398 = (((v397 as u64)) as *const i16).read_unaligned();
																if ((((v398 as i32)) < (0i64 as i32))) {
																	(v373, v374) = (false, v379);
																	break 'b61;
																} else {
																	v403 = (fp as u64).wrapping_add(18448);
																	v404 = (((v403 as u64)) as *const i32).read_unaligned();
																	v405 = (fp as u64).wrapping_add(18460);
																	v406 = (((v405 as u64)) as *const i32).read_unaligned();
																	if ((v404.wrapping_add(v406) == (0i64 as i32))) {
																		(v373, v374) = (false, v379);
																		break 'b61;
																	} else {
																		v411 = (fp as u64).wrapping_add(18440);
																		v412 = (((v411 as u64)) as *const i32).read_unaligned();
																		v413 = (fp as u64).wrapping_add(18452);
																		v414 = (((v413 as u64)) as *const i32).read_unaligned();
																		if ((v412.wrapping_add(v414) == (0i64 as i32))) {
																			(v373, v374) = (false, v379);
																			break 'b61;
																		} else {
																			v419 = (fp as u64).wrapping_add(18444);
																			v420 = (((v419 as u64)) as *const i32).read_unaligned();
																			v421 = (fp as u64).wrapping_add(18456);
																			v422 = (((v421 as u64)) as *const i32).read_unaligned();
																			if ((v420.wrapping_add(v422) == (0i64 as i32))) {
																				(v373, v374) = (false, v379);
																				break 'b61;
																			} else {
																				(v373, v374) = (true, v379);
																				break 'b61;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v373, v374) = (false, 0u32);
														break 'b61;
													}
												} else {
													(v373, v374) = (false, 0u32);
													break 'b61;
												}
											} else {
												(v373, v374) = (false, 0u32);
												break 'b61;
											}
										}
										if v373 {
											v428 = (v202 as u64);
											(((v20.wrapping_add(v428.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v374);
											v432 = v21.wrapping_add(v428);
											(((v432 as u64)) as *mut u8).write_unaligned(((v353 as u8)));
											(((v22.wrapping_add(v428) as u64)) as *mut u8).write_unaligned(0u8);
											v437 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v437, v203, v204, v205, v206);
											break 'b55;
										} else {
											v439 = v205.wrapping_add(1u32);
											if ((v353 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v353);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v206);
												break 'b55;
											}
										}
									} else {
										(v240, v241, v242, v243, v244) = (v207, v203, v204, v205, v206);
										break 'b55;
									}
								}
							}
							if ((v240 > 0u32)) {
								(v202, v203, v204, v205, v206) = (v240, v241, v242, v243, v244);
								continue 'l37;
							} else {
								(v220, v221, v222, v223, v224) = (true, v241, v243, v242, v244);
								break 'b50;
							}
						}
						if v220 {
							(((v81 as u64)) as *mut u32).write_unaligned(v221);
							(((v85 as u64)) as *mut u32).write_unaligned(v222);
							(((v89 as u64)) as *mut u32).write_unaligned(v223);
							(((v93 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v224)));
							break 'b24;
						} else {
							break 'b24;
						}
					}
				}
			} else {
				break 'b24;
			}
		}
		v126 = v13.wrapping_add(v75.wrapping_mul(32u64));
		core::ptr::copy((v78 as u64) as *const u8, (v126 as u64) as *mut u8, 32);
		return;
	}
}

/// `scanFlatTreesKernel`'s chunk of every lane.
pub(super) unsafe fn ided249145db94b22(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<2>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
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
		v0 = R([vdupq_n_u32(u32::MAX); 2]);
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

/// `predictValuesForestKernel`'s region 1 (Split(529, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn ie19e0cbe3f9d515b(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v19: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v538: R<2>;
	let mut v543: R<2>;
	let mut v550: R<4>;
	let mut v573: R<2>;
	let mut v554: u32;
	let mut v555: R<2>;
	let mut v574: R<2>;
	let mut v579: R<2>;
	let mut v582: R<4>;
	let mut v583: R<2>;
	let mut v558: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v591: u32;
	v19 = R([vdupq_n_u32(u32::MAX); 2]);
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v73 = (st.add(320) as *const u32).read_unaligned();
	v110 = (st.add(336) as *const u32).read_unaligned();
	v112 = (st.add(352) as *const R<2>).read_unaligned();
	v113 = (st.add(384) as *const R<2>).read_unaligned();
	v121 = (st.add(416) as *const R<2>).read_unaligned();
	v126 = (st.add(448) as *const R<2>).read_unaligned();
	v127 = (st.add(480) as *const R<2>).read_unaligned();
	v128 = (st.add(512) as *const bool).read_unaligned();
	v135 = (st.add(528) as *const R<2>).read_unaligned();
	v136 = (st.add(560) as *const R<2>).read_unaligned();
	if ((v73 == 1u32)) {
		if v128 {
			v538 = mul_r(splat(2u32 as u32), v121);
			{ let i = words2(v538); stj_u32(v127, v135, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v543 = add_r(v538, splat(1u32 as u32));
			{ let i = words2(v543); stj_u32(v127, v136, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v535 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v536 = any(&v535);
		if v536 {
			'b11: {
				v550 = fla((fp as u64).wrapping_add(19200), 4);
				{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v535, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				if v536 {
					if ((0u32 < v73)) {
						(v554, v555) = (0u32, splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v558 = mul_r(splat(2u32 as u32), add_r(splat(v554.wrapping_mul(v110) as u32), v112));
							v562 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v535, v558), 4);
							v563 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v555.0[r], v562.0[r])));
							v564 = add_r(v558, splat(1u32 as u32));
							v568 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v535, v564), 4);
							v569 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v569.0[r], v568.0[r]))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v535, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							if v536 {
								v591 = v554.wrapping_add(1u32);
								if v536 {
									if ((v591 < v73)) {
										(v554, v555) = (v591, v563);
										continue 'l12;
									} else {
										v573 = v563;
										break 'b11;
									}
								} else {
									v573 = v563;
									break 'b11;
								}
							} else {
								v573 = v563;
								break 'b11;
							}
						}
					} else {
						v573 = splat(f32::from_bits(0u32).to_bits());
						break 'b11;
					}
				} else {
					v573 = splat(f32::from_bits(0u32).to_bits());
					break 'b11;
				}
			}
			v574 = mul_r(splat(2u32 as u32), v121);
			{ let i = words2(v574); stj_u32(v535, v573, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v579 = add_r(v574, splat(1u32 as u32));
			v582 = add64(splat64(v32 as u64), mul64(cat_w(v579, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v583 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r))));
			{ let i = words2(v579); stj_u32(v535, v583, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `clearBucketsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn ieb5a7fc96f5ae9ac(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v62: R<2>;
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
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 2]);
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
					v100 = any(&v99);
					if v100 {
						(((v9.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v109 = (((v5.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v109 == 0u32)) {
					return 4294967295;
				} else {
					v115 = (((v2.wrapping_add(v81).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v116 = (fp as u64).wrapping_add(12032);
					core::ptr::write_bytes((v116 as u64) as *mut u8, 0, 12);
					core::ptr::write_bytes((v116 as u64) as *mut u8, 0, 8);
					(((v116 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v120 = (fp as u64).wrapping_add(12036);
					(((v120 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v122 = (fp as u64).wrapping_add(12040);
					(((v122 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v124 = v76.wrapping_mul(v29);
					v128 = v6.wrapping_add((((v124.wrapping_mul(v27) as u64)).wrapping_mul(12u64)));
					v129 = (v124 as u64);
					v131 = v7.wrapping_add(v129.wrapping_mul(12u64));
					v135 = v8.wrapping_add((((v124.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
					v137 = v4.wrapping_add(v129.wrapping_mul(2u64));
					v138 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v139 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v138.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v141 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v138, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
					if ((v63 < v109)) {
						v144 = v63;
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
			}
		}
	}
}

