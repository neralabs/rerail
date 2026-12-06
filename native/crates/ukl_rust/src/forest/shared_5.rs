//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `predictForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i91ce7ffd369018e2(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v89: u32;
	let mut v94: u32;
	let mut v122: bool;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v636: R<2>;
	let mut v402: bool;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v411: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v418: u32;
	let mut v419: R<2>;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v420: bool;
	let mut v434: bool;
	let mut v422: R<2>;
	let mut v197: u64;
	let mut v199: u32;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: f32;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v206: R<4>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v606: R<2>;
	let mut v607: R<4>;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v212: u64;
	let mut v214: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v447: R<4>;
	let mut v452: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v471: R<2>;
	let mut v476: R<2>;
	let mut v481: R<2>;
	let mut v486: R<2>;
	let mut v490: R<2>;
	let mut v493: R<2>;
	let mut v632: R<2>;
	let mut v227: u64;
	let mut v229: u32;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: bool;
	let mut v511: R<2>;
	let mut v515: R<2>;
	let mut v520: R<2>;
	let mut v525: R<2>;
	let mut v530: R<2>;
	let mut v535: R<2>;
	let mut v540: R<2>;
	let mut v545: R<2>;
	let mut v550: R<2>;
	let mut v554: R<2>;
	let mut v559: R<4>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v569: R<4>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v579: R<2>;
	let mut v585: R<2>;
	let mut v588: R<2>;
	let mut v241: u64;
	let mut v243: u32;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v589: R<2>;
	let mut v592: R<2>;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v601: u32;
	let mut v255: u64;
	let mut v257: u32;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v281: u64;
	let mut v283: u32;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v295: u64;
	let mut v297: u32;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v309: u64;
	let mut v311: u32;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v323: u64;
	let mut v325: u32;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v351: u64;
	let mut v353: u32;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v359: R<2>;
	let mut v365: u64;
	let mut v367: u32;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v373: R<2>;
	let mut v379: u64;
	let mut v381: u32;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v395: R<2>;
	'b5: {
		v13 = k;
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
		v107 = bsl_r(v13, { let w0 = words2(v106); let w1 = words2(splat(v105 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v108 = bsl_r(v13, { let w0 = words2(v106); let w1 = words2(splat(v105 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = bsl_r(v13, { let w0 = words2(v110); let w1 = words2(splat(v111 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v114 = sub_r(v110, mul_r(v112, splat(v111 as u32)));
		v116 = add_r(mul_r(v114, splat(v60 as u32)), v112);
		v117 = clt_r(v110, splat(v58 as u32));
		v118 = v117;
		v119 = and_r(v13, v118);
		v120 = any(&v119);
		if v120 {
			'b17: {
				v122 = (v62 <= 8u32);
				v123 = (v62 <= 16u32);
				if v123 {
					'b20: {
						if ((0u32 < v62)) {
							v155 = v15.wrapping_add((((0u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v157 = (((v16.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v159 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v155, ((v157 as u16)), v114[0], v114[1]);
							v160 = v159;
							v163 = v160;
							break 'b20;
						} else {
							v163 = splat(0u32 as u32);
							break 'b20;
						}
					}
					'b27: {
						if ((1u32 < v62)) {
							v169 = v15.wrapping_add((((1u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v171 = (((v16.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v173 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v169, ((v171 as u16)), v114[0], v114[1]);
							v174 = v173;
							v177 = v174;
							break 'b27;
						} else {
							v177 = splat(0u32 as u32);
							break 'b27;
						}
					}
					'b33: {
						if ((2u32 < v62)) {
							v183 = v15.wrapping_add((((2u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v185 = (((v16.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v187 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v183, ((v185 as u16)), v114[0], v114[1]);
							v188 = v187;
							v191 = v188;
							break 'b33;
						} else {
							v191 = splat(0u32 as u32);
							break 'b33;
						}
					}
					'b41: {
						if ((3u32 < v62)) {
							v197 = v15.wrapping_add((((3u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v199 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v201 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v197, ((v199 as u16)), v114[0], v114[1]);
							v202 = v201;
							v205 = v202;
							break 'b41;
						} else {
							v205 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						v206 = fla((fp as u64).wrapping_add(19968), 4);
						if ((4u32 < v62)) {
							v212 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v214 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v216 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v212, ((v214 as u16)), v114[0], v114[1]);
							v217 = v216;
							v220 = v217;
							break 'b50;
						} else {
							v220 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						{ let v = v220; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v119, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						if ((5u32 < v62)) {
							v227 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v229 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v231 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v227, ((v229 as u16)), v114[0], v114[1]);
							v232 = v231;
							v235 = v232;
							break 'b60;
						} else {
							v235 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b66: {
						if ((6u32 < v62)) {
							v241 = v15.wrapping_add((((6u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v243 = (((v16.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v245 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v241, ((v243 as u16)), v114[0], v114[1]);
							v246 = v245;
							v249 = v246;
							break 'b66;
						} else {
							v249 = splat(0u32 as u32);
							break 'b66;
						}
					}
					'b71: {
						if ((7u32 < v62)) {
							v255 = v15.wrapping_add((((7u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v257 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v259 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v255, ((v257 as u16)), v114[0], v114[1]);
							v260 = v259;
							v263 = v260;
							break 'b71;
						} else {
							v263 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v265 = orr_r(v163, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v267 = orr_r(v191, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v205.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v268 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r))));
					v270 = orr_r(v268, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v235.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v272 = orr_r(v249, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v263.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					if ((!v122)) {
						'b76: {
							if ((8u32 < v62)) {
								v281 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v283 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v285 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v281, ((v283 as u16)), v114[0], v114[1]);
								v286 = v285;
								v289 = v286;
								break 'b76;
							} else {
								v289 = splat(0u32 as u32);
								break 'b76;
							}
						}
						'b79: {
							if ((9u32 < v62)) {
								v295 = v15.wrapping_add((((9u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v297 = (((v16.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v299 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v295, ((v297 as u16)), v114[0], v114[1]);
								v300 = v299;
								v303 = v300;
								break 'b79;
							} else {
								v303 = splat(0u32 as u32);
								break 'b79;
							}
						}
						'b82: {
							if ((10u32 < v62)) {
								v309 = v15.wrapping_add((((10u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v311 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v313 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v309, ((v311 as u16)), v114[0], v114[1]);
								v314 = v313;
								v317 = v314;
								break 'b82;
							} else {
								v317 = splat(0u32 as u32);
								break 'b82;
							}
						}
						'b85: {
							if ((11u32 < v62)) {
								v323 = v15.wrapping_add((((11u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v325 = (((v16.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v327 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v323, ((v325 as u16)), v114[0], v114[1]);
								v328 = v327;
								v331 = v328;
								break 'b85;
							} else {
								v331 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b88: {
							if ((12u32 < v62)) {
								v337 = v15.wrapping_add((((12u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v339 = (((v16.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v341 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v337, ((v339 as u16)), v114[0], v114[1]);
								v342 = v341;
								v345 = v342;
								break 'b88;
							} else {
								v345 = splat(0u32 as u32);
								break 'b88;
							}
						}
						'b91: {
							if ((13u32 < v62)) {
								v351 = v15.wrapping_add((((13u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v353 = (((v16.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v355 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v351, ((v353 as u16)), v114[0], v114[1]);
								v356 = v355;
								v359 = v356;
								break 'b91;
							} else {
								v359 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b94: {
							if ((14u32 < v62)) {
								v365 = v15.wrapping_add((((14u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v367 = (((v16.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v369 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v365, ((v367 as u16)), v114[0], v114[1]);
								v370 = v369;
								v373 = v370;
								break 'b94;
							} else {
								v373 = splat(0u32 as u32);
								break 'b94;
							}
						}
						'b97: {
							if ((15u32 < v62)) {
								v379 = v15.wrapping_add((((15u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v381 = (((v16.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v383 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v119[0], v119[1], v379, ((v381 as u16)), v114[0], v114[1]);
								v384 = v383;
								v387 = v384;
								break 'b97;
							} else {
								v387 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v389 = orr_r(v289, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v303.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v391 = orr_r(v317, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v331.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v393 = orr_r(v345, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v359.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v395 = orr_r(v373, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v387.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						(v133, v134, v135, v136, v137, v138, v139, v140) = (v265, v267, v270, v272, v389, v391, v393, v395);
						break 'b17;
					} else {
						(v133, v134, v135, v136, v137, v138, v139, v140) = (v265, v267, v270, v272, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v133, v134, v135, v136, v137, v138, v139, v140) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b17;
				}
			}
			v141 = add_r(v112, splat(1u32 as u32));
			v145 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v119, v141), 4);
			v149 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v119, v112), 4);
			v150 = add_r(v149, v108);
			(v397, v398, v399, v400, v401) = (v119, v150, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v402 = any(&v397);
				if v402 {
					v405 = clt_r(v398, v145);
					v406 = and_r(v397, v405);
					v407 = any(&v406);
					if v407 {
						v411 = mul64(cat_w(v398, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v413 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v406, v398), 4);
						v414 = v413;
						(v417, v418, v419) = (v406, 0u32, v414);
						'l32: loop {
							'b40: {
								v420 = any(&v417);
								if v420 {
									'b42: {
										v434 = (v418 < v64);
										if v434 {
											v439 = bsl_r(v417, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v419.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v434 { u32::MAX } else { 0 }));
											v442 = v439;
											break 'b42;
										} else {
											v442 = splat(if v434 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									v443 = v442;
									v444 = and_r(v417, v443);
									v445 = any(&v444);
									if v445 {
										'b57: {
											v447 = fla((fp as u64).wrapping_add(19968), 4);
											{ let v = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v419.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v444, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v452 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r))));
											v456 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v444, v452), 4);
											v457 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r))));
											v458 = add_r(v457, splat(1u32 as u32));
											v462 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v444, v458), 4);
											v463 = and_r(v456, splat(65535u32 as u32));
											v464 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v456.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v122 {
												v467 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v463.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v471 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v467, splat(0u32 as u32)), splat(1))), v133);
												v476 = orr_r(v471, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v467, splat(1u32 as u32)), splat(1))), v134));
												v481 = orr_r(v476, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v467, splat(2u32 as u32)), splat(1))), v135));
												v486 = orr_r(v481, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v467, splat(3u32 as u32)), splat(1))), v136));
												v490 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v486.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v463, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v493 = v490;
												break 'b57;
											} else {
												if v123 {
													v511 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v463.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v515 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(0u32 as u32)), splat(1))), v133);
													v520 = orr_r(v515, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(1u32 as u32)), splat(1))), v134));
													v525 = orr_r(v520, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(2u32 as u32)), splat(1))), v135));
													v530 = orr_r(v525, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(3u32 as u32)), splat(1))), v136));
													v535 = orr_r(v530, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(4u32 as u32)), splat(1))), v137));
													v540 = orr_r(v535, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(5u32 as u32)), splat(1))), v138));
													v545 = orr_r(v540, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(6u32 as u32)), splat(1))), v139));
													v550 = orr_r(v545, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(7u32 as u32)), splat(1))), v140));
													v554 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v550.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v463, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v493 = v554;
													break 'b57;
												} else {
													v559 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v463, splat(v68 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v563 = { let c0: R<2> = and_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v456.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)); i10cd3d73d290fcb0(cx, fp.wrapping_add(23552), v444[0], v444[1], v559[0], v559[1], v559[2], v559[3], c0[0], c0[1], v114[0], v114[1]) };
													v564 = v563;
													v493 = v564;
													break 'b57;
												}
											}
										}
										'b65: {
											v494 = ceq_r(v464, splat(1u32 as u32));
											v495 = clt_r(v493, v462);
											v496 = and_r(v494, splat(1));
											v498 = and_r(v496, and_r(v495, splat(1)));
											v499 = ceq_r(v464, splat(0u32 as u32));
											v500 = ceq_r(v493, v462);
											v501 = and_r(v499, splat(1));
											v505 = cne_r(orr_r(v498, and_r(v501, and_r(v500, splat(1)))), R([vdupq_n_u32(0); 2]));
											v507 = ceq_r(v464, splat(2u32 as u32));
											v508 = and_r(v444, v507);
											v509 = any(&v508);
											if v509 {
												v569 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v462, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v571 = and_r(v493, splat(0xffff));
												v572 = clt_r(v571, splat(512u32 as u32));
												v573 = v572;
												v574 = and_r(v508, v573);
												v579 = lda_u32(add64(v569, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v571.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v574);
												v585 = bsl_r(v508, and_r(v572, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v579.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v571, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v505);
												v588 = v585;
												break 'b65;
											} else {
												v588 = v505;
												break 'b65;
											}
										}
										v589 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r))));
										v592 = add_r(v589, sub_r(splat(3u32 as u32), and_r(v588, splat(1))));
										v596 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v444, v592), 4);
										v599 = bsl_r(v444, v596, v419);
										if v445 {
											v601 = v418.wrapping_add(1u32);
											(v417, v418, v419) = (v444, v601, v599);
											continue 'l32;
										} else {
											v422 = v599;
											break 'b40;
										}
									} else {
										v422 = v419;
										break 'b40;
									}
								} else {
									v422 = v419;
									break 'b40;
								}
							}
							'b49: {
								v423 = v422;
								v425 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v423.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v426 = and_r(v406, v425);
								v427 = f32::from_bits(2143289344u32 as u32);
								v428 = bsl_r(v426, splat(v427.to_bits()), v400);
								v429 = bsl_r(v426, splat(v427.to_bits()), v401);
								v430 = orr_r(v399, v426);
								v431 = bic_r(v406, v430);
								v432 = any(&v431);
								if v432 {
									v606 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v423, splat((1i64 as i32) as u32)));
									v607 = fla((fp as u64).wrapping_add(19968), 4);
									v609 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v431, v398), 4);
									{ let v = v609; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v431, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v611 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r))));
									v612 = mul_r(splat(2u32 as u32), v606);
									v616 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v431, v612), 4);
									v617 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v611.0[r], v616.0[r], v429.0[r])));
									v618 = bsl_r(v431, v617, v429);
									v619 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r))));
									v620 = add_r(v612, splat(1u32 as u32));
									v624 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v431, v620), 4);
									v625 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v619.0[r], v624.0[r], v428.0[r])));
									v626 = bsl_r(v431, v625, v428);
									(v629, v630) = (v626, v618);
									break 'b49;
								} else {
									(v629, v630) = (v428, v429);
									break 'b49;
								}
							}
							if v432 {
								v632 = add_r(v398, splat(v66 as u32));
								(v397, v398, v399, v400, v401) = (v431, v632, v430, v629, v630);
								continue 'l21;
							} else {
								(v126, v127) = (v630, v629);
								break 'b14;
							}
						}
					} else {
						(v126, v127) = (v401, v400);
						break 'b14;
					}
				} else {
					(v126, v127) = (v401, v400);
					break 'b14;
				}
			}
		} else {
			(v126, v127) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b22: {
		if ((v66 != 1u32)) {
			v636 = mul_r(splat((2i64 as i32) as u32), v102);
			sta_u32(add64(splat64(v24 as u64), mul64(sx64(v636), splat64(4u64 as u64))), v13, v126);
			sta_u32(add64(splat64(v24 as u64), mul64(sx64(add_r(v636, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v13, v127);
			break 'b22;
		} else {
			break 'b22;
		}
	}
	(st.add(16) as *mut R<2>).write_unaligned(v13);
	(st.add(48) as *mut u32).write_unaligned(v66);
	(st.add(64) as *mut u32).write_unaligned(v105);
	(st.add(80) as *mut R<2>).write_unaligned(v107);
	(st.add(112) as *mut R<2>).write_unaligned(v108);
	(st.add(144) as *mut R<2>).write_unaligned(v116);
	(st.add(176) as *mut R<2>).write_unaligned(v117);
	(st.add(208) as *mut R<2>).write_unaligned(v119);
	(st.add(240) as *mut bool).write_unaligned(v120);
	(st.add(256) as *mut R<2>).write_unaligned(v126);
	(st.add(288) as *mut R<2>).write_unaligned(v127);
	return 1;
}

/// `clearBucketsBatchKernel`'s region 1 (Join(27)) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i9d2261b378489b82(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: u32;
	let mut v0: R<2>;
	let mut v62: R<2>;
	let mut v148: u16;
	let mut v149: u32;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v158: u64;
	let mut v165: u64;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	v0 = R([vdupq_n_u32(u32::MAX); 2]);
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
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
	'b3: {
		v148 = (((v137.wrapping_add((((v144 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
		v149 = (v148 as u32);
		v151 = ceq_r(v62, splat(0u32 as u32));
		v152 = any(&v151);
		if v152 {
			v158 = v131.wrapping_add((((v148 as u64)).wrapping_mul(12u64)));
			core::ptr::copy((v116 as u64) as *const u8, (v158 as u64) as *mut u8, 12);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v165 = v135.wrapping_add((((v149.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
		v166 = clt_r(v62, splat(v115 as u32));
		v167 = v166;
		v170 = add64(splat64(v165 as u64), mul64(cat_w(v139, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v171 = ld_u32(base_on(&v167, 0u64.wrapping_add((v165 as u64))), ix_on(v167, v139), 4);
		v174 = and_r(v166, cne_r(and_r(v171, v141), splat(0u32 as u32)));
		v175 = v174;
		v176 = any(&v175);
		if v176 {
			v179 = add_r(splat(v149.wrapping_mul(v115) as u32), v62);
			cpy(at(0u64.wrapping_add((v128 as u64)), v179, 12), [(v116 as u64); 8], &v175, 12);
			break 'b6;
		} else {
			break 'b6;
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
	(st.add(512) as *mut R<2>).write_unaligned(v139);
	(st.add(544) as *mut R<2>).write_unaligned(v141);
	(st.add(576) as *mut u32).write_unaligned(v144);
	(st.add(592) as *mut R<4>).write_unaligned(v170);
	(st.add(656) as *mut R<2>).write_unaligned(v174);
	return 2;
}

/// `clearBucketsBatchKernel`'s chunk of some lanes: its next region.
pub(super) unsafe fn i9da91f85a18fc69e(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i7d7fbc597471afa9(cx, k, st),
		1 => icd78b219a4c18bc4(cx, k, st),
		2 => i18b9680979126974(cx, k, st),
		3 => i246647067453ef04(cx, k, st),
		_ => 4294967295,
	}
}

/// `decompressRowsKernel`'s chunk of some lanes.
pub(super) unsafe fn i9dbe94d5e51b2e39(cx: Cx, k: R<2>) {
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
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v97: u32;
	let mut v100: u64;
	let mut v108: u64;
	let mut v102: R<2>;
	let mut v103: u32;
	let mut v106: u64;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: u32;
	let mut v115: u32;
	let mut v122: u32;
	let mut v117: R<2>;
	let mut v118: u32;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v129: u32;
	let mut v136: u32;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v138: u64;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: u32;
	let mut v162: R<4>;
	let mut v164: i64;
	let mut v165: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v187: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v197: R<4>;
	let mut v203: R<4>;
	let mut v206: R<4>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v215: R<4>;
	let mut v213: R<4>;
	let mut v217: R<2>;
	let mut v218: u64;
	let mut v219: R<4>;
	let mut v222: R<2>;
	let mut v223: u32;
	let mut v225: u64;
	let mut v226: i32;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v247: R<4>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v263: R<2>;
	let mut v278: R<2>;
	let mut v284: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v267: u64;
	let mut v271: R<2>;
	let mut v273: f32;
	let mut v285: R<2>;
	let mut v288: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v299: R<4>;
	let mut v303: R<2>;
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
		v94 = fla((fp as u64).wrapping_add(12288), 4);
		{ let v = splat(v93 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v7, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v96 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
		v97 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v97 >= 64u32)) {
			v100 = ((-1i64 as i32) as u64);
			v108 = v100;
			break 'b15;
		} else {
			v102 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
			v103 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v106 = 1u64.wrapping_shl(((v103 as u64)) as u32).wrapping_sub(1u64);
			v108 = v106;
			break 'b15;
		}
	}
	'b18: {
		v109 = (v38 as u32);
		{ let v = splat(v109 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v7, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v111 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
		v112 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v122 = v115;
			break 'b18;
		} else {
			v117 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
			v118 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v120 = 1u32.wrapping_shl(v118 as u32).wrapping_sub(1u32);
			v122 = v120;
			break 'b18;
		}
	}
	'b21: {
		{ let v = splat(((v36 as u32)) as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v7, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v125 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
		v126 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v126 >= 32u32)) {
			v129 = ((-1i64 as i32) as u32);
			v136 = v129;
			break 'b21;
		} else {
			v131 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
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
					{ let v = v141; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v157 = fla((fp as u64).wrapping_add(12800), 4);
					{ let v = splat(v34 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v159 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
					v160 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
					v161 = (((fp as u64).wrapping_add(12800).wrapping_add(first(&v152) as u64 * 4)) as *const u32).read_unaligned();
					v162 = fla((fp as u64).wrapping_add(17920), 4);
					{ let v = v159; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v164 = (v93 as i64);
					v165 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r))));
					v167 = mul64(splat64(v164 as u64), cat_w(v165, R([vdupq_n_u32(0); 2])));
					v169 = lo::<2, 4>(sar64(v167, ((6i64 as i64) as u32) % 64));
					v173 = lo::<2, 4>(sub64(v167, cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2]))));
					v175 = cge_r(v169, splat(v161 as u32));
					v176 = and_r(v152, v175);
					v177 = bic_r(v152, v176);
					v178 = any(&v177);
					if v178 {
						v182 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v173));
						v183 = sub_r(splat(v93 as u32), v182);
						v187 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v177, v169), 8);
						v189 = shrv64(v187, and_r(lo::<2, 4>(cat_w(v173, R([vdupq_n_u32(0); 2]))), splat(63)));
						v191 = cgt_r(v183, splat(0u32 as u32));
						v192 = and_r(v177, v191);
						v193 = add_r(v169, splat(1u32 as u32));
						v197 = ld_u64(base_on(&v192, 0u64.wrapping_add((v9 as u64))), ix_on(v192, v193), 8);
						v203 = bsl_w(v177, and_r(bsl_w(v192, orr_r(v189, shlv64(v197, and_r(lo::<2, 4>(cat_w(v182, R([vdupq_n_u32(0); 2]))), splat(63)))), v189), splat64(v108 as u64)), splat64(0u64 as u64));
						v206 = v203;
						break 'b29;
					} else {
						v206 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v109 == 0u32)) {
						v209 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
						v210 = cat_w(v209, R([vdupq_n_u32(0); 2]));
						v215 = v210;
						break 'b32;
					} else {
						v213 = and_r(v206, splat64(((v122 as u64)) as u64));
						v215 = v213;
						break 'b32;
					}
				}
				'b35: {
					v217 = bsl_r(v152, (lo::<2, 4>(v215)), v142);
					v218 = (v38 as u64);
					v219 = shr64(v206, (v218 as u32) % 64);
					v222 = lo::<2, 4>(and_r(v219, splat64(((v136 as u64)) as u64)));
					v223 = (v42 as u32);
					{ let v = splat(v44.to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v225 = (v10 as u64);
					v226 = (v223 as i32);
					if ((v226 == (0i64 as i32))) {
						v229 = { let w0 = words2(v222); regs2(core::array::from_fn(|j| (((w0[j] as u32)) as f32).to_bits())) };
						v230 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r))));
						v231 = R(core::array::from_fn::<_, 2, _>(|r| vfmulq_f32_bits(v229.0[r], v230.0[r])));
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
								v271 = ld_u32((0u64.wrapping_add((v267 as u64))) as *const u8, ix_on(v152, v222), 4);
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
					{ let v = v217; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = v236; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = and_r(v239, splat(1)); stj_u8(v152, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v247 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v152, 12);
					v250 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v252 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v254 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
					v255 = bsl_r(v152, v250, v145);
					v256 = bsl_r(v152, v252, v146);
					v257 = bsl_r(v152, v254, v147);
					if ((v46 != 0u32)) {
						v278 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v152, v255), 4);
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
				v288 = add64(splat64(v12 as u64), mul64(cat_w(v285, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let v = ({ let w0 = words2(v256); regs2(core::array::from_fn(|j| (-(f32::from_bits(w0[j] as u32))).to_bits())) }); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v256; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v152, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v292 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
				v293 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
				v294 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v292.0[r], v284.0[r], v293.0[r])));
				{ let i = words2(v285); stj_u32(v152, v294, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v296 = add_r(v285, splat(1u32 as u32));
				v299 = add64(splat64(v12 as u64), mul64(cat_w(v296, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let i = words2(v296); stj_u32(v152, R(core::array::from_fn::<_, 2, _>(|r| vfmulq_f32_bits(v256.0[r], v284.0[r]))), |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

/// `countFlatTreesBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn ia7c15f51825b1814(cx: Cx, k: R<2>) {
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

