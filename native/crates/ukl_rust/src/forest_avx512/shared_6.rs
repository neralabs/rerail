//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `predictForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b5347925b77347a(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v13: R<1>;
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
	let mut v33: R<1>;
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
	let mut v100: R<1>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v89: u32;
	let mut v94: u32;
	let mut v122: bool;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v636: R<1>;
	let mut v402: bool;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v411: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: u32;
	let mut v419: R<1>;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v420: bool;
	let mut v434: bool;
	let mut v422: R<1>;
	let mut v197: u64;
	let mut v199: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: f32;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v206: R<2>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v606: R<1>;
	let mut v607: R<2>;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v212: u64;
	let mut v214: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v447: R<2>;
	let mut v452: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v471: R<1>;
	let mut v476: R<1>;
	let mut v481: R<1>;
	let mut v486: R<1>;
	let mut v490: R<1>;
	let mut v493: R<1>;
	let mut v632: R<1>;
	let mut v227: u64;
	let mut v229: u32;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v511: R<1>;
	let mut v515: R<1>;
	let mut v520: R<1>;
	let mut v525: R<1>;
	let mut v530: R<1>;
	let mut v535: R<1>;
	let mut v540: R<1>;
	let mut v545: R<1>;
	let mut v550: R<1>;
	let mut v554: R<1>;
	let mut v559: R<2>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v569: R<2>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v579: R<1>;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v241: u64;
	let mut v243: u32;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v589: R<1>;
	let mut v592: R<1>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v601: u32;
	let mut v255: u64;
	let mut v257: u32;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v281: u64;
	let mut v283: u32;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v295: u64;
	let mut v297: u32;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v309: u64;
	let mut v311: u32;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v323: u64;
	let mut v325: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v351: u64;
	let mut v353: u32;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v365: u64;
	let mut v367: u32;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v379: u64;
	let mut v381: u32;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v395: R<1>;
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
		v33 = R([vdupq_n_u32(0); 1]);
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
		v107 = bsl_r(v13, { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v108 = bsl_r(v13, { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = bsl_r(v13, { let w0 = words1(v110); let w1 = words1(splat(v111 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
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
							v159 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v155, ((v157 as u16)), v114);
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
							v173 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v169, ((v171 as u16)), v114);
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
							v187 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v183, ((v185 as u16)), v114);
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
							v201 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v197, ((v199 as u16)), v114);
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
							v216 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v212, ((v214 as u16)), v114);
							v217 = v216;
							v220 = v217;
							break 'b50;
						} else {
							v220 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						{ let v = v220; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v119, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						if ((5u32 < v62)) {
							v227 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v229 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v231 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v227, ((v229 as u16)), v114);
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
							v245 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v241, ((v243 as u16)), v114);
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
							v259 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v255, ((v257 as u16)), v114);
							v260 = v259;
							v263 = v260;
							break 'b71;
						} else {
							v263 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v265 = orr_r(v163, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v267 = orr_r(v191, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v205.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v268 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r))));
					v270 = orr_r(v268, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v235.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v272 = orr_r(v249, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v263.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					if ((!v122)) {
						'b76: {
							if ((8u32 < v62)) {
								v281 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v283 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v285 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v281, ((v283 as u16)), v114);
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
								v299 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v295, ((v297 as u16)), v114);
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
								v313 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v309, ((v311 as u16)), v114);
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
								v327 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v323, ((v325 as u16)), v114);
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
								v341 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v337, ((v339 as u16)), v114);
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
								v355 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v351, ((v353 as u16)), v114);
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
								v369 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v365, ((v367 as u16)), v114);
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
								v383 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v119, v379, ((v381 as u16)), v114);
								v384 = v383;
								v387 = v384;
								break 'b97;
							} else {
								v387 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v389 = orr_r(v289, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v303.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v391 = orr_r(v317, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v331.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v393 = orr_r(v345, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v359.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v395 = orr_r(v373, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v387.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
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
			v145 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v141.0[r], v119.0[r])));
			v149 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v112.0[r], v119.0[r])));
			v150 = add_r(v149, v108);
			(v397, v398, v399, v400, v401) = (v119, v150, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v402 = any(&v397);
				if v402 {
					v405 = clt_r(v398, v145);
					v406 = and_r(v397, v405);
					v407 = any(&v406);
					if v407 {
						v411 = mul64(cat_w(v398, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v413 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v398.0[r], v406.0[r])));
						v414 = v413;
						(v417, v418, v419) = (v406, 0u32, v414);
						'l32: loop {
							'b40: {
								v420 = any(&v417);
								if v420 {
									'b42: {
										v434 = (v418 < v64);
										if v434 {
											v439 = bsl_r(v417, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v419.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v434 { u32::MAX } else { 0 }));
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
											{ let v = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v419.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v444, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
											v452 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r))));
											v456 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v452.0[r], v444.0[r])));
											v457 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r))));
											v458 = add_r(v457, splat(1u32 as u32));
											v462 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v458.0[r], v444.0[r])));
											v463 = and_r(v456, splat(65535u32 as u32));
											v464 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v456.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v122 {
												v467 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v463.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v471 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v467, splat(0u32 as u32)), splat(1))), v133);
												v476 = orr_r(v471, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v467, splat(1u32 as u32)), splat(1))), v134));
												v481 = orr_r(v476, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v467, splat(2u32 as u32)), splat(1))), v135));
												v486 = orr_r(v481, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v467, splat(3u32 as u32)), splat(1))), v136));
												v490 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v486.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v463, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v493 = v490;
												break 'b57;
											} else {
												if v123 {
													v511 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v463.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v515 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(0u32 as u32)), splat(1))), v133);
													v520 = orr_r(v515, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(1u32 as u32)), splat(1))), v134));
													v525 = orr_r(v520, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(2u32 as u32)), splat(1))), v135));
													v530 = orr_r(v525, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(3u32 as u32)), splat(1))), v136));
													v535 = orr_r(v530, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(4u32 as u32)), splat(1))), v137));
													v540 = orr_r(v535, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(5u32 as u32)), splat(1))), v138));
													v545 = orr_r(v540, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(6u32 as u32)), splat(1))), v139));
													v550 = orr_r(v545, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(7u32 as u32)), splat(1))), v140));
													v554 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v550.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v463, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v493 = v554;
													break 'b57;
												} else {
													v559 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v463, splat(v68 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v563 = iffe0b0e71ee6c51d(cx, fp.wrapping_add(23552), v444, v559, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v456.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v114);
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
											v505 = cne_r(orr_r(v498, and_r(v501, and_r(v500, splat(1)))), R([vdupq_n_u32(0); 1]));
											v507 = ceq_r(v464, splat(2u32 as u32));
											v508 = and_r(v444, v507);
											v509 = any(&v508);
											if v509 {
												v569 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v462, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v571 = and_r(v493, splat(0xffff));
												v572 = clt_r(v571, splat(512u32 as u32));
												v573 = v572;
												v574 = and_r(v508, v573);
												v579 = lda_u32(add64(v569, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v571.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v574);
												v585 = bsl_r(v508, and_r(v572, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v579.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v571, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v505);
												v588 = v585;
												break 'b65;
											} else {
												v588 = v505;
												break 'b65;
											}
										}
										v589 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r))));
										v592 = add_r(v589, sub_r(splat(3u32 as u32), and_r(v588, splat(1))));
										v596 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v592.0[r], v444.0[r])));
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
								v425 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v423.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v426 = and_r(v406, v425);
								v427 = f32::from_bits(2143289344u32 as u32);
								v428 = bsl_r(v426, splat(v427.to_bits()), v400);
								v429 = bsl_r(v426, splat(v427.to_bits()), v401);
								v430 = orr_r(v399, v426);
								v431 = bic_r(v406, v430);
								v432 = any(&v431);
								if v432 {
									v606 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v423, splat((1i64 as i32) as u32)));
									v607 = fla((fp as u64).wrapping_add(19968), 4);
									v609 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v398.0[r], v431.0[r])));
									{ let v = v609; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v431, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v611 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r))));
									v612 = mul_r(splat(2u32 as u32), v606);
									v616 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v612.0[r], v431.0[r])));
									v617 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v611.0[r], v616.0[r], v429.0[r])));
									v618 = bsl_r(v431, v617, v429);
									v619 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(16 * r))));
									v620 = add_r(v612, splat(1u32 as u32));
									v624 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v620.0[r], v431.0[r])));
									v625 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v619.0[r], v624.0[r], v428.0[r])));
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
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(80) as *mut u32).write_unaligned(v66);
	(st.add(96) as *mut u32).write_unaligned(v105);
	(st.add(112) as *mut R<1>).write_unaligned(v107);
	(st.add(176) as *mut R<1>).write_unaligned(v108);
	(st.add(240) as *mut R<1>).write_unaligned(v116);
	(st.add(304) as *mut R<1>).write_unaligned(v117);
	(st.add(368) as *mut R<1>).write_unaligned(v119);
	(st.add(432) as *mut bool).write_unaligned(v120);
	(st.add(448) as *mut R<1>).write_unaligned(v126);
	(st.add(512) as *mut R<1>).write_unaligned(v127);
	return 1;
}

/// `markCodesKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95f0aef673703b02(cx: Cx) {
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
		v52 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v46.0[r])));
		v54 = clt_r(v52, splat(v12 as u32));
		v55 = bic_r(v46, v54);
		v56 = bsl_r(v55, splat(v12 as u32), v52);
		{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(1u32 as u32), v56, v46); for r in 0..1 { scatter_u32((0u64.wrapping_add((v4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `numericBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia001cc1bb06c6626(cx: Cx, k: R<1>) {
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
								v97 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v76, v77).0[r], vdupq_n_s32(-1))));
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

/// `predictForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6a9c6d5116133a4(cx: Cx, k: R<1>) {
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
								v175 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v171, ((v173 as u16)), v124);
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
								v189 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v185, ((v187 as u16)), v124);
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
								v204 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v200, ((v202 as u16)), v124);
								v205 = v204;
								v208 = v205;
								break 'b49;
							} else {
								v208 = splat(0u32 as u32);
								break 'b49;
							}
						}
						'b62: {
							{ let v = v208; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v135, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v210 = fla((fp as u64).wrapping_add(18432), 4);
							if ((3u32 < v61)) {
								v216 = v16.wrapping_add((((3u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v218 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v220 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v216, ((v218 as u16)), v124);
								v221 = v220;
								v224 = v221;
								break 'b62;
							} else {
								v224 = splat(0u32 as u32);
								break 'b62;
							}
						}
						'b75: {
							{ let v = v224; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v135, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							if ((4u32 < v61)) {
								v231 = v16.wrapping_add((((4u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v233 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v235 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v231, ((v233 as u16)), v124);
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
								v249 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v245, ((v247 as u16)), v124);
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
								v263 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v259, ((v261 as u16)), v124);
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
								v277 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v273, ((v275 as u16)), v124);
								v278 = v277;
								v281 = v278;
								break 'b96;
							} else {
								v281 = splat(0u32 as u32);
								break 'b96;
							}
						}
						v284 = bsl_r(v135, orr_r(v179, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v285 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r))));
						v286 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r))));
						v289 = bsl_r(v135, orr_r(v285, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v286.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v292 = bsl_r(v135, orr_r(v239, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v253.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v295 = bsl_r(v135, orr_r(v267, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v281.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						if ((!v128)) {
							'b101: {
								v298 = fla((fp as u64).wrapping_add(19712), 4);
								if ((8u32 < v61)) {
									v305 = v16.wrapping_add((((8u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v307 = (((v17.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v309 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v305, ((v307 as u16)), v124);
									v310 = v309;
									v313 = v310;
									break 'b101;
								} else {
									v313 = splat(0u32 as u32);
									break 'b101;
								}
							}
							'b104: {
								{ let v = v313; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v135, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								if ((9u32 < v61)) {
									v320 = v16.wrapping_add((((9u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v322 = (((v17.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v324 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v320, ((v322 as u16)), v124);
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
									v338 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v334, ((v336 as u16)), v124);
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
									v352 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v348, ((v350 as u16)), v124);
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
									v366 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v362, ((v364 as u16)), v124);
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
									v380 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v376, ((v378 as u16)), v124);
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
									v394 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v390, ((v392 as u16)), v124);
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
									v408 = i0a688b5862f988e2(cx, fp.wrapping_add(23552), v135, v404, ((v406 as u16)), v124);
									v409 = v408;
									v412 = v409;
									break 'b122;
								} else {
									v412 = splat(0u32 as u32);
									break 'b122;
								}
							}
							v413 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r))));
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
					{ let v = v427; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v431 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
					v432 = v431;
					v433 = v428;
					v434 = { let v = words1(v432); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v436 = v434;
					{ let v = v159; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v439 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
					v441 = { let v = words1(v439); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v443 = v441;
					{ let v = v160; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v446 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
					v448 = { let v = words1(v446); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v450 = v448;
					{ let v = v161; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v453 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
					v455 = { let v = words1(v453); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v457 = v455;
					if ((!v128)) {
						{ let v = v162; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v463 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
						v465 = { let v = words1(v463); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v467 = v465;
						{ let v = v163; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v470 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
						v472 = { let v = words1(v470); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v474 = v472;
						{ let v = v164; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v477 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
						v479 = { let v = words1(v477); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v481 = v479;
						{ let v = v165; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v484 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
						v486 = { let v = words1(v484); let l = words1(v433); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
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
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v149 = fla((fp as u64).wrapping_add(18432), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
												{ let v = v524; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v551, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
												v558 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r))));
												v559 = mul_r(v558, splat(2u32 as u32));
												v563 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v551, v559), 8);
												v564 = v18.wrapping_add(8u64);
												v565 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r))));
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
													{ let v = v577; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v551, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
													v583 = fla((fp as u64).wrapping_add(24576), 4);
													{ let v = v142; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v551, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
													v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
													v586 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v585.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v590 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v586, splat(0u32 as u32)), splat(1))), v139);
													v595 = orr_r(v590, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v586, splat(1u32 as u32)), splat(1))), v140));
													v600 = orr_r(v595, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v586, splat(2u32 as u32)), splat(1))), v141));
													v603 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v586, splat(3u32 as u32)), splat(1)));
													v604 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r))));
													v606 = orr_r(v600, and_r(v603, v604));
													v607 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
													v611 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v606.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v607, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v614 = v611;
													break 'b82;
												} else {
													if v129 {
														v632 = fla((fp as u64).wrapping_add(23552), 4);
														{ let v = v577; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v551, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v634 = fla((fp as u64).wrapping_add(24576), 4);
														{ let v = v142; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v551, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v636 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
														v637 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v636.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
														v641 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(0u32 as u32)), splat(1))), v139);
														v646 = orr_r(v641, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(1u32 as u32)), splat(1))), v140));
														v651 = orr_r(v646, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(2u32 as u32)), splat(1))), v141));
														v654 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(3u32 as u32)), splat(1)));
														v655 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r))));
														v657 = orr_r(v651, and_r(v654, v655));
														v662 = orr_r(v657, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(4u32 as u32)), splat(1))), v143));
														v667 = orr_r(v662, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(5u32 as u32)), splat(1))), v144));
														v672 = orr_r(v667, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(6u32 as u32)), splat(1))), v145));
														v677 = orr_r(v672, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v637, splat(7u32 as u32)), splat(1))), v146));
														v678 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
														v682 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v677.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v678, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
														v614 = v682;
														break 'b82;
													} else {
														v687 = add64(splat64(v16 as u64), mul64(cat_w(mul_r(v577, splat(v67 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v691 = iffe0b0e71ee6c51d(cx, fp.wrapping_add(23552), v551, v687, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v571.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v124);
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
									{ let v = splat(v533.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v532, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									{ let v = splat(v533.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v532, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v536 = orr_r(v506, v532);
									v537 = bic_r(v528, v536);
									v538 = bic_r(v537, v117);
									v539 = any(&v538);
									if v539 {
										v734 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v529, splat((1i64 as i32) as u32)));
										v735 = fla((fp as u64).wrapping_add(19712), 4);
										v737 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v505.0[r], v538.0[r])));
										{ let v = v737; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v538, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v742 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v538, v734), 8);
										v743 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r))));
										v745 = (lo::<1, 2>(v742));
										v746 = fla((fp as u64).wrapping_add(23552), 4);
										{ let v = v745; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v538, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v748 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
										v749 = v748;
										v750 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r))));
										v751 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v743.0[r], v749.0[r], v750.0[r])));
										{ let v = v751; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v538, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v753 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(16 * r))));
										{ let v = ((lo::<1, 2>(shr64(v742, (32u64 as u32) % 64)))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v538, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v758 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
										v759 = v758;
										v760 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r))));
										v761 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v753.0[r], v759.0[r], v760.0[r])));
										{ let v = v761; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v538, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
							v778 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r))));
							v779 = fla((fp as u64).wrapping_add(23552), 4);
							{ let v = v778; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v781 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
							v782 = fla((fp as u64).wrapping_add(24576), 4);
							{ let v = v781; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v784 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r))));
							v785 = v784;
							v786 = v785;
							v787 = (v777 as u32);
							v788 = { let v = words1(v786); let l = words1(splat(v787 as u32)); let b = bits(&v118); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v788; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v791 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r))));
							v792 = v791;
							v793 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v793.0[r], v792.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v796 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = v796; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v798 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(23552)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = v798; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v800 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r))));
							v801 = v800;
							v803 = { let v = words1(v801); let l = words1(splat(v787 as u32)); let b = bits(&v118); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v803; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v806 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r))));
							v807 = v806;
							v808 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v808.0[r], v807.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
				v835 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18176)).wrapping_add(0) as *const u32).add(16 * r))));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v835, v831, v815); for r in 0..1 { scatter_u32((0u64.wrapping_add((v24 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v837 = add_r(v831, splat(1u32 as u32));
				v840 = add64(splat64(v24 as u64), mul64(cat_w(v837, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v841 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(16 * r))));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v841, v837, v815); for r in 0..1 { scatter_u32((0u64.wrapping_add((v24 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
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

/// `rowBucketOf`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba914ccc28f47c9e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a5: R<1>) -> R<1> {
	let a1: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v10: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: i64;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v142: R<1>;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v139: R<1>;
	let mut v146: bool;
	let mut v140: R<1>;
	let mut v152: bool;
	let mut v148: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v150: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v181: u32;
	'b3: {
		v10 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v27 = lda_u32(add64(a0, splat64(0u64 as u64)), v10);
		v29 = ceq_r(v27, splat(2u32 as u32));
		v30 = and_r(v10, v29);
		v31 = any(&v30);
		if v31 {
			v34 = lda_u32(add64(a0, splat64(8u64 as u64)), v30);
			v35 = add_r(v34, a5);
			v39 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v35.0[r], v30.0[r])));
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
					v69 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v65.0[r], v57.0[r])));
					v71 = lda_u32(add64(a0, splat64(16u64 as u64)), v57);
					v72 = add64(a0, splat64(12u64 as u64));
					v73 = lda_u32(v72, v57);
					v75 = clt_r(v69, v73);
					v76 = bic_r(v57, v75);
					v77 = lda_u32(v72, v76);
					v79 = add_r(v71, bsl_r(v76, v77, v69));
					v83 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a4 as u64))) as *const u32, v79.0[r], v57.0[r])));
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
						v130 = add64(splat64(a3 as u64), mul64(cat_w(v127, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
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
										v165 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v144, v145).0[r], vdupq_n_s32(-1))));
										v166 = v136;
										v170 = lda_u64(add64(v166, mul64(cat_w(v165, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v161);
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

/// `clearBucketsBatchKernel`'s region 1 (Join(27)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5f73a8bc99a9919(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v0: R<1>;
	let mut v62: R<1>;
	let mut v148: u16;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v158: u64;
	let mut v165: u64;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	v0 = R([vdupq_n_u32(u32::MAX); 1]);
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v31 = (st.add(560) as *const u32).read_unaligned();
	v75 = (st.add(576) as *const u32).read_unaligned();
	v109 = (st.add(592) as *const u32).read_unaligned();
	v115 = (st.add(608) as *const u32).read_unaligned();
	v116 = (st.add(624) as *const u64).read_unaligned();
	v128 = (st.add(640) as *const u64).read_unaligned();
	v131 = (st.add(656) as *const u64).read_unaligned();
	v135 = (st.add(672) as *const u64).read_unaligned();
	v137 = (st.add(688) as *const u64).read_unaligned();
	v139 = (st.add(704) as *const R<1>).read_unaligned();
	v141 = (st.add(768) as *const R<1>).read_unaligned();
	v144 = (st.add(832) as *const u32).read_unaligned();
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
		v170 = add64(splat64(v165 as u64), mul64(cat_w(v139, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v171 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v165 as u64))) as *const u32, v139.0[r], v167.0[r])));
		v174 = and_r(v166, cne_r(and_r(v171, v141), splat(0u32 as u32)));
		v175 = v174;
		v176 = any(&v175);
		if v176 {
			v179 = add_r(splat(v149.wrapping_mul(v115) as u32), v62);
			cpy(at(0u64.wrapping_add((v128 as u64)), v179, 12), [(v116 as u64); 16], &v175, 12);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	(st.add(560) as *mut u32).write_unaligned(v31);
	(st.add(576) as *mut u32).write_unaligned(v75);
	(st.add(592) as *mut u32).write_unaligned(v109);
	(st.add(608) as *mut u32).write_unaligned(v115);
	(st.add(624) as *mut u64).write_unaligned(v116);
	(st.add(640) as *mut u64).write_unaligned(v128);
	(st.add(656) as *mut u64).write_unaligned(v131);
	(st.add(672) as *mut u64).write_unaligned(v135);
	(st.add(688) as *mut u64).write_unaligned(v137);
	(st.add(704) as *mut R<1>).write_unaligned(v139);
	(st.add(768) as *mut R<1>).write_unaligned(v141);
	(st.add(832) as *mut u32).write_unaligned(v144);
	(st.add(848) as *mut R<2>).write_unaligned(v170);
	(st.add(976) as *mut R<1>).write_unaligned(v174);
	return 2;
}

/// `predictForestKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6c2b51122aa9cb3(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i46ae2038e9a9b958(cx, st),
		1 => if0c14e4bfa98e906(cx, st),
		_ => 4294967295,
	}
}

/// `clearBucketsBatchKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic715adb9321657a0(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i3106f6a357f36917(cx, k, st),
		1 => i05ed2143155c30f1(cx, k, st),
		2 => if6c0198862d1e7b9(cx, k, st),
		3 => i13f8a58204d85a1d(cx, k, st),
		_ => 4294967295,
	}
}

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic75d6536962950c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u16;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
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
		v13 = mul_r(a1, a2);
		v14 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-5))));
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = a1;
		v22 = { let w0 = words1(v17); let w1 = words1(and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(v17, v23), splat(0xffff));
		v29 = ceq_r(v26, splat((0i64 as i32) as u32));
		v30 = and_r(v1, v29);
		v31 = bic_r(v1, v29);
		v32 = any(&v30);
		if v32 {
			v37 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v30.0[r])));
			v38 = v23;
			v40 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v37.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))));
			v42 = cge_r(v38, splat(32u32 as u32));
			v43 = bic_r(v30, v42);
			v48 = and_r(and_r(v40, bsl_r(v43, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v38.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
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
			v57 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v31.0[r])));
			v58 = v23;
			v60 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))));
			v62 = cge_r(v58, splat(32u32 as u32));
			v63 = bic_r(v31, v62);
			v69 = and_r(and_r(v60, bsl_r(v63, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v70 = add_r(v14, splat(1u32 as u32));
			v74 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v70.0[r], v31.0[r])));
			v75 = v26;
			v76 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v74.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32)))));
			v78 = cge_r(v75, splat(32u32 as u32));
			v79 = bic_r(v31, v78);
			v87 = bsl_r(v31, and_r(orr_r(v69, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v76, bsl_r(v79, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v75.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31))))))), splat(0xffff)), v51);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v51;
			break 'b6;
		}
	}
	return v90;
}

/// `predictForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice15713a7278231f(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i8b5347925b77347a(cx, k, st),
		1 => ie115da34d864ccce(cx, k, st),
		_ => 4294967295,
	}
}

