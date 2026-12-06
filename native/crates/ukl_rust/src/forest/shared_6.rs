//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `predictForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i8e27df122ebbc8ed(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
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
							v159 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v155, ((v157 as u16)), v114);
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
							v173 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v169, ((v171 as u16)), v114);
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
							v187 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v183, ((v185 as u16)), v114);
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
							v201 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v197, ((v199 as u16)), v114);
							v202 = v201;
							v205 = v202;
							break 'b41;
						} else {
							v205 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						v206 = fla((cx.fp as u64).wrapping_add(19968), 4);
						if ((4u32 < v62)) {
							v212 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v214 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v216 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v212, ((v214 as u16)), v114);
							v217 = v216;
							v220 = v217;
							break 'b50;
						} else {
							v220 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<2> = v220; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v119.0[r], v.0[r], o)); } }
						if ((5u32 < v62)) {
							v227 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v229 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v231 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v227, ((v229 as u16)), v114);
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
							v245 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v241, ((v243 as u16)), v114);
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
							v259 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v255, ((v257 as u16)), v114);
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
					v268 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(4 * r))));
					v270 = orr_r(v268, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v235.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v272 = orr_r(v249, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v263.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					if ((!v122)) {
						'b76: {
							if ((8u32 < v62)) {
								v281 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v283 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v285 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v281, ((v283 as u16)), v114);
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
								v299 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v295, ((v297 as u16)), v114);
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
								v313 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v309, ((v311 as u16)), v114);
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
								v327 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v323, ((v325 as u16)), v114);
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
								v341 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v337, ((v339 as u16)), v114);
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
								v355 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v351, ((v353 as u16)), v114);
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
								v369 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v365, ((v367 as u16)), v114);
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
								v383 = i905115927f9cab6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v379, ((v381 as u16)), v114);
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
											v447 = fla((cx.fp as u64).wrapping_add(19968), 4);
											{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v419.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v444.0[r], v.0[r], o)); } }
											v452 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(4 * r))));
											v456 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v444, v452), 4);
											v457 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(4 * r))));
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
													v563 = i50178e4c936261ab(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v444, v559, and_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v456.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v114);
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
										v589 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(4 * r))));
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
									v607 = fla((cx.fp as u64).wrapping_add(19968), 4);
									v609 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v431, v398), 4);
									{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<2> = v609; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v431.0[r], v.0[r], o)); } }
									v611 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(4 * r))));
									v612 = mul_r(splat(2u32 as u32), v606);
									v616 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v431, v612), 4);
									v617 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v611.0[r], v616.0[r], v429.0[r])));
									v618 = bsl_r(v431, v617, v429);
									v619 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(4 * r))));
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

/// `extract16BitRange32`, called.
#[inline]
pub(super) unsafe fn i905115927f9cab6b(cx: Cx, k: R<2>, a0: u64, a1: u16, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u16;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: i32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	'b3: {
		v1 = k;
		v11 = 0u16;
		v13 = mul_r(splat(((a1 as u32)) as u32), a2);
		v14 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-5))));
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = (a1 as i32);
		v22 = { let w0 = words2(splat(v17 as u32)); let w1 = words2(and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(splat(v17 as u32), v23), splat(0xffff));
		v29 = ceq_r(v26, splat((0i64 as i32) as u32));
		v30 = and_r(v1, v29);
		v31 = bic_r(v1, v29);
		v32 = any(&v30);
		if v32 {
			v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v14), 4);
			v38 = v23;
			v40 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v37.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))));
			v42 = cge_r(v38, splat(32u32 as u32));
			v43 = bic_r(v30, v42);
			v48 = and_r(and_r(v40, bsl_r(v43, sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v38.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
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
			v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v14), 4);
			v58 = v23;
			v60 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))));
			v62 = cge_r(v58, splat(32u32 as u32));
			v63 = bic_r(v31, v62);
			v69 = and_r(and_r(v60, bsl_r(v63, sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v70 = add_r(v14, splat(1u32 as u32));
			v74 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v70), 4);
			v75 = v26;
			v76 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v74.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32)))));
			v78 = cge_r(v75, splat(32u32 as u32));
			v79 = bic_r(v31, v78);
			v87 = bsl_r(v31, and_r(orr_r(v69, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v76, bsl_r(v79, sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v75.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31))))))), splat(0xffff)), v51);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v51;
			break 'b6;
		}
	}
	return v90;
}

/// `rowBucketOf`, called.
#[inline]
pub(super) unsafe fn i9390f9b960938a0f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>) -> R<2> {
	let mut v10: R<2>;
	let mut v25: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: i64;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: u32;
	let mut v100: bool;
	let mut v103: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v110: u32;
	let mut v111: R<4>;
	let mut v112: i64;
	let mut v115: R<2>;
	let mut v116: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v125: bool;
	let mut v121: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v123: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v143: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: u32;
	'b3: {
		v10 = k;
		v25 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((v25 == 2u32)) {
			v29 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = add_r(splat(v29 as u32), a5);
			v34 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v10, v30), 4);
			v36 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v38 = clt_r(v34, splat(v36 as u32));
			v39 = bic_r(v10, v38);
			v41 = (((base_on(&v39, (a0.wrapping_add(24u64) as u64)) as u64)) as *const u32).read_unaligned();
			v42 = bsl_r(v39, splat(v41 as u32), v34);
			v46 = v42;
			break 'b3;
		} else {
			if ((v25 == 1u32)) {
				v49 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v50 = add_r(splat(v49 as u32), a5);
				v54 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v10, v50), 4);
				v56 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v57 = a0.wrapping_add(12u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v60 = clt_r(v54, splat(v58 as u32));
				v61 = bic_r(v10, v60);
				v62 = (((base_on(&v61, (v57 as u64)) as u64)) as *const u32).read_unaligned();
				v64 = add_r(splat(v56 as u32), bsl_r(v61, splat(v62 as u32), v54));
				v68 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v10, v64), 4);
				v46 = v68;
				break 'b3;
			} else {
				v71 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v72 = add_r(splat(v71 as u32), a5);
				v76 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 8);
				v79 = lt64(splat64(9218868437227405312u64 as u64), and_r(v76, splat64(9223372036854775807u64 as u64)));
				v80 = and_r(v10, v79);
				v81 = (9223372036854775808u64 as i64);
				v82 = bic_r(v10, v80);
				v84 = eq64(v76, splat64(9223372036854775808u64 as u64));
				v85 = and_r(v82, v84);
				v87 = bsl_w(v85, splat64(0u64 as u64), v76);
				v89 = lt64s(v87, splat64((0i64 as i64) as u64));
				v90 = bic_r(v82, v89);
				v93 = bsl_w(v82, bsl_w(v90, v87, eor_r(v87, splat64((9223372036854775807i64 as i64) as u64))), splat64(v81 as u64));
				v95 = eq64(v93, splat64(v81 as u64));
				v96 = and_r(v10, v95);
				v97 = bic_r(v10, v95);
				v99 = (((base_on(&v96, (a0.wrapping_add(24u64) as u64)) as u64)) as *const u32).read_unaligned();
				v100 = any(&v97);
				if v100 {
					v103 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v106 = a3.wrapping_add((((v103 as u64)).wrapping_mul(8u64)));
					v108 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v110 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v111 = v93;
					v112 = (v106 as i64);
					(v115, v116, v117, v118) = (v97, 0u32, splat(0u32 as u32), splat(v108 as u32));
					'l8: loop {
						'b13: {
							v119 = any(&v115);
							if v119 {
								'b14: {
									v125 = (v116 < 32u32);
									if v125 {
										v129 = bsl_r(v115, clt_r(v117, v118), splat(if v125 { u32::MAX } else { 0 }));
										v132 = v129;
										break 'b14;
									} else {
										v132 = splat(if v125 { u32::MAX } else { 0 });
										break 'b14;
									}
								}
								v133 = v132;
								v134 = and_r(v115, v133);
								v135 = any(&v134);
								if v135 {
									v138 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1))));
									v139 = (v112 as u64);
									v143 = ld_u64((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v134, v138), 8);
									v146 = lt64s(v143, v111);
									v147 = and_r(v134, v146);
									v148 = bic_r(v134, v146);
									v150 = bsl_r(v147, add_r(v138, splat(1u32 as u32)), v117);
									v151 = bsl_r(v148, v138, v118);
									if v135 {
										v154 = v116.wrapping_add(1u32);
										(v115, v116, v117, v118) = (v134, v154, v150, v151);
										continue 'l8;
									} else {
										v121 = v150;
										break 'b13;
									}
								} else {
									v121 = v117;
									break 'b13;
								}
							} else {
								v121 = v117;
								break 'b13;
							}
						}
						v123 = bsl_r(v97, add_r(splat(v110 as u32), v121), splat(v99 as u32));
						v46 = v123;
						break 'b3;
					}
				} else {
					v46 = splat(v99 as u32);
					break 'b3;
				}
			}
		}
	}
	return v46;
}

/// `predictForestKernel`'s region 1 (Split(648, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i94f367a04b1da63d(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let mut v13: R<2>;
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v658: R<2>;
	let mut v663: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v672: u32;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v692: R<2>;
	let mut v697: R<2>;
	let mut v677: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v708: u32;
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v13 = (st.add(16) as *const R<2>).read_unaligned();
	v66 = (st.add(48) as *const u32).read_unaligned();
	v105 = (st.add(64) as *const u32).read_unaligned();
	v107 = (st.add(80) as *const R<2>).read_unaligned();
	v108 = (st.add(112) as *const R<2>).read_unaligned();
	v116 = (st.add(144) as *const R<2>).read_unaligned();
	v117 = (st.add(176) as *const R<2>).read_unaligned();
	v119 = (st.add(208) as *const R<2>).read_unaligned();
	v120 = (st.add(240) as *const bool).read_unaligned();
	v126 = (st.add(256) as *const R<2>).read_unaligned();
	v127 = (st.add(288) as *const R<2>).read_unaligned();
	if ((v66 == 1u32)) {
		if v120 {
			v658 = mul_r(splat(2u32 as u32), v116);
			{ let i = words2(v658); stj_u32(v119, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v663 = add_r(v658, splat(1u32 as u32));
			{ let i = words2(v663); stj_u32(v119, v127, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v654 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v655 = and_r(v13, v654);
		v656 = any(&v655);
		if v656 {
			'b11: {
				if v656 {
					if ((0u32 < v66)) {
						(v672, v673, v674) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v677 = mul_r(splat(2u32 as u32), add_r(splat(v672.wrapping_mul(v105) as u32), v107));
							v681 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v655, v677), 4);
							v682 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v673.0[r], v681.0[r])));
							v683 = add_r(v677, splat(1u32 as u32));
							v687 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v655, v683), 4);
							v688 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v674.0[r], v687.0[r])));
							if v656 {
								v708 = v672.wrapping_add(1u32);
								if v656 {
									if ((v708 < v66)) {
										(v672, v673, v674) = (v708, v682, v688);
										continue 'l12;
									} else {
										(v690, v691) = (v682, v688);
										break 'b11;
									}
								} else {
									(v690, v691) = (v682, v688);
									break 'b11;
								}
							} else {
								(v690, v691) = (v682, v688);
								break 'b11;
							}
						}
					} else {
						(v690, v691) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v690, v691) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v692 = mul_r(splat(2u32 as u32), v116);
			{ let i = words2(v692); stj_u32(v655, v690, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v697 = add_r(v692, splat(1u32 as u32));
			{ let i = words2(v697); stj_u32(v655, v691, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `copyContinuationBatchKernel`'s chunk of every lane.
pub(super) unsafe fn i955cb04c47bb65c3(cx: Cx) {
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
	let mut v83: bool;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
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
			v82 = clt_r(v58, splat(v23 as u32));
			v83 = any(&v82);
			v84 = bic_r(v0, v82);
			v85 = any(&v84);
			if v85 {
				'b25: {
					if v83 {
						v88 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
						v90 = mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64));
						v91 = add64(splat64(v6 as u64), v90);
						cpy(at(0u64.wrapping_add((v6 as u64)), v88, 2), at(0u64.wrapping_add((v3 as u64)), v88, 2), &v82, 2);
						break 'b25;
					} else {
						break 'b25;
					}
				}
				v97 = clt_r(v58, splat(v67 as u32));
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
			} else {
				v128 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
				v130 = mul64(cat_w(v128, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64));
				v131 = add64(splat64(v6 as u64), v130);
				cpy(at(0u64.wrapping_add((v6 as u64)), v128, 2), at(0u64.wrapping_add((v3 as u64)), v128, 2), &v0, 2);
				v135 = clt_r(v58, splat(v67 as u32));
				v136 = any(&v135);
				if v136 {
					v114 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
					v115 = cat_w(v114, R([vdupq_n_u32(0); 2]));
					v116 = mul64(v115, splat64(12u64 as u64));
					v117 = add64(splat64(v7 as u64), v116);
					cpy(at(0u64.wrapping_add((v7 as u64)), v114, 12), at(0u64.wrapping_add((v4 as u64)), v114, 12), &v135, 12);
					v120 = mul64(v115, splat64(4u64 as u64));
					v121 = add64(splat64(v8 as u64), v120);
					cpy(at(0u64.wrapping_add((v8 as u64)), v114, 4), at(0u64.wrapping_add((v5 as u64)), v114, 4), &v135, 4);
					return;
				} else {
					return;
				}
			}
		}
	}
}

/// `updatePartitionNumbersBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i9bbc9e99248252c1(cx: Cx, k: R<2>) {
	let mut v2: R<2>;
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
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v40: i32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: bool;
	let mut v51: u32;
	let mut v55: u32;
	let mut v60: u32;
	let mut v65: u32;
	let mut v79: R<2>;
	let mut v69: u32;
	let mut v74: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v88: u32;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v113: u16;
	let mut v115: u16;
	let mut v116: u32;
	let mut v118: u32;
	let mut v122: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v147: u64;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v158: bool;
	let mut v168: u32;
	let mut v177: bool;
	let mut v162: bool;
	let mut v448: u32;
	let mut v181: u32;
	let mut v182: u32;
	let mut v199: u32;
	let mut v184: u32;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v200: bool;
	let mut v205: R<2>;
	let mut v229: R<2>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: u16;
	let mut v233: i32;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v258: R<2>;
	let mut v441: u64;
	let mut v445: R<2>;
	let mut v273: R<4>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v280: R<4>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v287: R<4>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v322: R<2>;
	let mut v326: R<4>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v335: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: u32;
	let mut v359: u32;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: u32;
	let mut v363: u32;
	let mut v365: u32;
	let mut v349: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v421: u32;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<4>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v398: R<4>;
	let mut v400: R<2>;
	let mut v404: R<2>;
	let mut v406: R<4>;
	let mut v407: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	'b5: {
		v2 = k;
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(17) as *const u32).read_unaligned();
		v40 = 0i32;
		v42 = (((v3 as u64)) as *const u32).read_unaligned();
		v44 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v49 = (v19 != 0);
		if v49 {
			v51 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v55 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v51 >= v55)) {
				return;
			} else {
				v60 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v65 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v60 >= v65)) {
					return;
				} else {
					v69 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v74 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v69 >= v74)) {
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
		v79 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v49 {
			v84 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v86 = v84.wrapping_mul(v85);
			v90 = v86;
			break 'b12;
		} else {
			v88 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v90 = v88;
			break 'b12;
		}
	}
	v91 = iota(cx.lid0);
	v92 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	v93 = and_r(v91, splat(0xffff));
	if ((v92 >= v42)) {
		return;
	} else {
		v97 = (v92 as u64);
		v98 = v97.wrapping_mul(28u64);
		v99 = v5.wrapping_add(v98);
		v101 = (((v99.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v101 != 0u32)) {
			return;
		} else {
			v106 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v106 == 0u32)) {
				return;
			} else {
				v110 = v4.wrapping_add(v98);
				v111 = (((v99 as u64)) as *const u32).read_unaligned();
				v113 = (v111.wrapping_sub(1u32) as u16);
				v115 = (((v110.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
				v116 = (v115 as u32);
				v118 = v44.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
				v122 = v6.wrapping_add((((v92.wrapping_mul(v44) as u64)).wrapping_mul(2u64)));
				v126 = v7.wrapping_add((((v92.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
				v128 = v8.wrapping_add(v97.wrapping_mul(4u64));
				v132 = v9.wrapping_add((((v92.wrapping_mul(v118) as u64)).wrapping_mul(16u64)));
				v134 = (v92.wrapping_mul(v46) as u64);
				v135 = v10.wrapping_add(v134);
				v137 = (((v99.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v140 = v11.wrapping_add((((v137 as u64)).wrapping_mul(40u64)));
				v142 = v13.wrapping_add(v134.wrapping_mul(8u64));
				v147 = v18.wrapping_add((((v116.wrapping_mul(v44).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				v149 = { let v = words2(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-3))))); let l = words2(splat(0u32 as u32)); let b = bits(&v2); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v150 = v90.checked_div(8u32).unwrap_or(0);
				v152 = v44.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v153 = (words2(v149)[first(&v2) & 7] as u32);
				if ((v153 < v152)) {
					v156 = v153;
					'l21: loop {
						'b27: {
							'b26: {
								v158 = (((v113 as u32)) != 0u32);
								if v158 {
									v168 = (((v126.wrapping_add((((v156.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v168.wrapping_shr(((v156 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										break 'b26;
									}
								} else {
									break 'b26;
								}
							}
							v177 = any(&v2);
							if v177 {
								'b37: {
									if v177 {
										(v181, v182) = (0u32, 0u32);
										'l36: loop {
											'b44: {
												v184 = v156.wrapping_mul(32u32).wrapping_add(v181);
												v185 = v93;
												v186 = add_r(splat(v184 as u32), v185);
												v187 = clt_r(v186, splat(v44 as u32));
												v188 = v187;
												v189 = and_r(v2, v188);
												v190 = bic_r(v2, v188);
												v193 = add64(splat64(v122 as u64), mul64(cat_w(v186, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64)));
												v194 = ld_i16(base_on(&v189, 0u64.wrapping_add((v122 as u64))), ix_on(v189, v186), 2);
												v197 = and_r(bsl_r(v190, splat(0u32 as u32), v194), splat(0xffff));
												if v158 {
													v205 = v197;
													v229 = v205;
													break 'b44;
												} else {
													v207 = mul_r(splat(2u32 as u32), v186);
													v211 = ld_u32(base_on(&v189, 0u64.wrapping_add((v147 as u64))), ix_on(v189, v207), 4);
													v213 = and_r(v187, ({ let w0 = words2(v211); let w1 = words2(splat(f32::from_bits(0u32).to_bits())); regs2(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
													v214 = v213;
													v215 = and_r(v2, v214);
													v216 = add_r(v207, splat(1u32 as u32));
													v220 = ld_u32(base_on(&v215, 0u64.wrapping_add((v147 as u64))), ix_on(v215, v216), 4);
													v223 = and_r(v213, ({ let w0 = words2(v220); let w1 = words2(splat(f32::from_bits(0u32).to_bits())); regs2(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
													v224 = bic_r(v2, v223);
													v227 = bsl_r(v224, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
													v229 = v227;
													break 'b44;
												}
											}
											'b52: {
												v230 = and_r(v229, splat(0xffff));
												v231 = v230;
												v232 = ((-1i64 as i32) as u16);
												v233 = (v232 as i32);
												v236 = and_r(v187, cne_r(v231, splat(v233 as u32)));
												v237 = and_r(v2, v236);
												v238 = any(&v237);
												if v238 {
													v242 = add64(splat64(v142 as u64), mul64(cat_w(v230, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
													v243 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v237, v230), 8);
													v244 = ceq_r(v243, splat((-1i64 as i32) as u32));
													v245 = v244;
													v246 = bic_r(v237, v245);
													v247 = add64(v242, splat64(4u64 as u64));
													v248 = ld_u32(base_on(&v246, 0u64.wrapping_add((v142 as u64)).wrapping_add(4u64)), ix_on(v246, v230), 8);
													v251 = orr_r(v244, ceq_r(v248, splat((-1i64 as i32) as u32)));
													v252 = and_r(v237, v251);
													v253 = bic_r(v237, v251);
													v254 = bsl_r(v252, splat(v232 as u32), v230);
													v255 = any(&v253);
													if v255 {
														'b59: {
															v273 = add64(splat64(v140 as u64), mul64(cat_w(v254, R([vdupq_n_u32(0); 2])), splat64(40u64 as u64)));
															v275 = ld_i16((0u64.wrapping_add((v140 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v253, v254), 40);
															v277 = ld_i16((0u64.wrapping_add((v140 as u64)).wrapping_add(6u64)) as *const u8, ix_on(v253, v254), 40);
															v278 = and_r(v277, splat(0xffff));
															v280 = mul64(sx64(v275), splat64(4u64 as u64));
															v282 = lda_u32(add64(splat64(v17 as u64), v280), v253);
															v284 = lda_u32(add64(splat64(v15 as u64), v280), v253);
															v287 = add64(splat64(v14 as u64), mul64(cat_w(v284, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v289 = lda_u32(add64(splat64(v16 as u64), v280), v253);
															v291 = i50178e4c936261ab(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v253, v287, and_r(v289, splat(0xffff)), v186);
															v293 = ceq_r(v282, splat(1u32 as u32));
															v294 = bic_r(v253, v293);
															v295 = v291;
															v296 = v278;
															v298 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v295.0[r]), vreinterpretq_s32_u32(v296.0[r])))), splat(1));
															v299 = any(&v294);
															if v299 {
																'b61: {
																	v303 = ceq_r(v282, splat(2u32 as u32));
																	v304 = and_r(v294, v303);
																	v305 = bic_r(v294, v303);
																	v306 = any(&v304);
																	if v306 {
																		v322 = ld_u32((0u64.wrapping_add((v140 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v304, v254), 40);
																		v326 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v322, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																		v327 = v291;
																		v328 = clt_r(v327, splat(512u32 as u32));
																		v329 = v328;
																		v330 = and_r(v304, v329);
																		v335 = lda_u32(add64(v326, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v327.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v330);
																		v342 = and_r(ceq_r(and_r(v328, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v335.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v327, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 2])), splat(1));
																		v345 = v342;
																		break 'b61;
																	} else {
																		v345 = splat(v40 as u32);
																		break 'b61;
																	}
																}
																v349 = bsl_r(v294, bsl_r(v305, and_r(cne_r(v295, v296), splat(1)), v345), v298);
																v309 = v349;
																break 'b59;
															} else {
																v309 = v298;
																break 'b59;
															}
														}
														v312 = cne_r(and_r(v309, splat(0xffff)), R([vdupq_n_u32(0); 2]));
														v313 = and_r(v253, v312);
														v314 = bic_r(v253, v312);
														v315 = ld_u32(base_on(&v313, 0u64.wrapping_add((v142 as u64)).wrapping_add(4u64)), ix_on(v313, v230), 8);
														v316 = ld_u32(base_on(&v314, 0u64.wrapping_add((v142 as u64))), ix_on(v314, v230), 8);
														v319 = bsl_r(v253, and_r(bsl_r(v314, v316, v315), splat(0xffff)), v254);
														v258 = v319;
														break 'b52;
													} else {
														v258 = v254;
														break 'b52;
													}
												} else {
													v258 = v230;
													break 'b52;
												}
											}
											'b60: {
												v259 = v258;
												v261 = and_r(v187, cne_r(v259, v231));
												v262 = cne_r(v259, splat(v233 as u32));
												v263 = and_r(v261, v262);
												v267 = and_r(v187, cne_r(v259, v197));
												v268 = and_r(v2, v267);
												v269 = any(&v268);
												if v269 {
													{ let i = words2(v186); stj_u16(v268, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v258.0[r])))))), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													break 'b60;
												} else {
													break 'b60;
												}
											}
											'b66: {
												v356 = and_r(v187, v262);
												v357 = and_r(v2, v356);
												v358 = bits(&v357) as u32;
												v359 = (v182 | v358);
												v360 = v263;
												v361 = and_r(v2, v360);
												v362 = bits(&v361) as u32;
												v363 = (v362.count_ones() as u32);
												v365 = (((v363 as u16)) as u32);
												if ((v365 != 0u32)) {
													'b67: {
														v369 = ceq_r(v185, splat(0u32 as u32));
														v370 = and_r(v2, v369);
														v371 = any(&v370);
														if v371 {
															v374 = { let b = bits(&v370); let x = (v365 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v128 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															v375 = bsl_r(v370, v374, splat(0u32 as u32));
															v378 = v375;
															break 'b67;
														} else {
															v378 = splat(0u32 as u32);
															break 'b67;
														}
													}
													v379 = { let v = words2(v378); let l = words2(splat(0u32 as u32)); let b = bits(&v2); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
													v383 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v362 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v185.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
													v384 = and_r(v383, splat(0xffff));
													v385 = any(&v361);
													if v385 {
														v389 = ld_u8((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v361, v258), 1);
														v390 = v389;
														v391 = fla((cx.fp as u64).wrapping_add(26368), 16);
														zrob((cx.fp as u64).wrapping_add(26368), &v361, 16);
														{ let i = words2(iota(0)); stj_u32(v361, v186, |j| (((cx.fp as u64).wrapping_add(26368)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v394 = fla((cx.fp as u64).wrapping_add(26372), 16);
														{ let i = words2(iota(0)); stj_u16(v361, v258, |j| (((cx.fp as u64).wrapping_add(26372)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v396 = fla((cx.fp as u64).wrapping_add(26374), 16);
														{ let i = words2(iota(0)); stj_u16(v361, v390, |j| (((cx.fp as u64).wrapping_add(26374)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v398 = fla((cx.fp as u64).wrapping_add(26376), 16);
														zro(at((cx.fp as u64).wrapping_add(26376), iota(0), 16), &v361, 8);
														v400 = mul_r(splat(2u32 as u32), v186);
														v404 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v361, v400), 4);
														{ let i = words2(iota(0)); stj_u32(v361, v404, |j| (((cx.fp as u64).wrapping_add(26376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v406 = fla((cx.fp as u64).wrapping_add(26380), 16);
														v407 = add_r(v400, splat(1u32 as u32));
														v411 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v361, v407), 4);
														{ let i = words2(iota(0)); stj_u32(v361, v411, |j| (((cx.fp as u64).wrapping_add(26380)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v414 = add_r(v379, v384);
														cpy(at(0u64.wrapping_add((v132 as u64)), v414, 16), at((cx.fp as u64).wrapping_add(26368), iota(0), 16), &v361, 16);
														break 'b66;
													} else {
														break 'b66;
													}
												} else {
													break 'b66;
												}
											}
											if v177 {
												v421 = v181.wrapping_add(8u32);
												if v177 {
													if ((v421 < 32u32)) {
														(v181, v182) = (v421, v359);
														continue 'l36;
													} else {
														v199 = v359;
														break 'b37;
													}
												} else {
													v199 = v359;
													break 'b37;
												}
											} else {
												v199 = v359;
												break 'b37;
											}
										}
									} else {
										v199 = 0u32;
										break 'b37;
									}
								}
								'b45: {
									v200 = (v199 == 0u32);
									if v200 {
										v430 = ceq_r(v93, splat(0u32 as u32));
										v433 = v430;
										break 'b45;
									} else {
										v433 = splat(if v200 { u32::MAX } else { 0 });
										break 'b45;
									}
								}
								v434 = v433;
								v435 = and_r(v2, v434);
								v436 = any(&v435);
								if v436 {
									v441 = v126.wrapping_add((((v156.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
									{ let b = bits(&v435); let xs = words2(splat(((!1u32.wrapping_shl(((v156 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v441 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
									break 'b27;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v162 = any(&v2);
						if v162 {
							v448 = v156.wrapping_add(v150);
							if v162 {
								if ((v448 < v152)) {
									v156 = v448;
									continue 'l21;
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
			}
		}
	}
}

/// `countFlatTreesBatchKernel`'s chunk of every lane.
pub(super) unsafe fn i9e6660a75b848b10(cx: Cx) {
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
			v78 = (cx.fp as u64).wrapping_add(10496);
			core::ptr::write_bytes((v78 as u64) as *mut u8, 0, 32);
			(((v78 as u64)) as *mut u32).write_unaligned(0u32);
			v81 = (cx.fp as u64).wrapping_add(10500);
			(((v81 as u64)) as *mut u32).write_unaligned(0u32);
			v83 = (cx.fp as u64).wrapping_add(10504);
			(((v83 as u64)) as *mut u32).write_unaligned(0u32);
			v85 = (cx.fp as u64).wrapping_add(10508);
			(((v85 as u64)) as *mut u32).write_unaligned(0u32);
			v87 = (cx.fp as u64).wrapping_add(10512);
			(((v87 as u64)) as *mut u32).write_unaligned(0u32);
			v89 = (cx.fp as u64).wrapping_add(10516);
			(((v89 as u64)) as *mut u32).write_unaligned(0u32);
			v91 = (cx.fp as u64).wrapping_add(10520);
			(((v91 as u64)) as *mut i32).write_unaligned((0i64 as i32));
			v93 = (cx.fp as u64).wrapping_add(10524);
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
						v142 = (cx.fp as u64).wrapping_add(18432);
						core::ptr::copy((v141 as u64) as *const u8, (v142 as u64) as *mut u8, 40);
						v144 = (cx.fp as u64).wrapping_add(18464);
						v145 = (((v144 as u64)) as *const u32).read_unaligned();
						if ((v145 == 0u32)) {
							v149 = false;
							break 'b30;
						} else {
							v153 = (cx.fp as u64).wrapping_add(18436);
							v154 = (((v153 as u64)) as *const i16).read_unaligned();
							if ((((v154 as i32)) < (0i64 as i32))) {
								v149 = false;
								break 'b30;
							} else {
								v159 = (cx.fp as u64).wrapping_add(18438);
								v160 = (((v159 as u64)) as *const i16).read_unaligned();
								if ((((v160 as i32)) < (0i64 as i32))) {
									v149 = false;
									break 'b30;
								} else {
									v165 = (cx.fp as u64).wrapping_add(18448);
									v166 = (((v165 as u64)) as *const i32).read_unaligned();
									v167 = (cx.fp as u64).wrapping_add(18460);
									v168 = (((v167 as u64)) as *const i32).read_unaligned();
									if ((v166.wrapping_add(v168) == (0i64 as i32))) {
										v149 = false;
										break 'b30;
									} else {
										v173 = (cx.fp as u64).wrapping_add(18440);
										v174 = (((v173 as u64)) as *const i32).read_unaligned();
										v175 = (cx.fp as u64).wrapping_add(18452);
										v176 = (((v175 as u64)) as *const i32).read_unaligned();
										if ((v174.wrapping_add(v176) == (0i64 as i32))) {
											v149 = false;
											break 'b30;
										} else {
											v181 = (cx.fp as u64).wrapping_add(18444);
											v182 = (((v181 as u64)) as *const i32).read_unaligned();
											v183 = (cx.fp as u64).wrapping_add(18456);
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
														v288 = (cx.fp as u64).wrapping_add(18432);
														core::ptr::copy((v287 as u64) as *const u8, (v288 as u64) as *mut u8, 40);
														v290 = (cx.fp as u64).wrapping_add(18464);
														v291 = (((v290 as u64)) as *const u32).read_unaligned();
														if ((v291 == 0u32)) {
															(v278, v279) = (false, v284);
															break 'b72;
														} else {
															v296 = (cx.fp as u64).wrapping_add(18436);
															v297 = (((v296 as u64)) as *const i16).read_unaligned();
															if ((((v297 as i32)) < (0i64 as i32))) {
																(v278, v279) = (false, v284);
																break 'b72;
															} else {
																v302 = (cx.fp as u64).wrapping_add(18438);
																v303 = (((v302 as u64)) as *const i16).read_unaligned();
																if ((((v303 as i32)) < (0i64 as i32))) {
																	(v278, v279) = (false, v284);
																	break 'b72;
																} else {
																	v308 = (cx.fp as u64).wrapping_add(18448);
																	v309 = (((v308 as u64)) as *const i32).read_unaligned();
																	v310 = (cx.fp as u64).wrapping_add(18460);
																	v311 = (((v310 as u64)) as *const i32).read_unaligned();
																	if ((v309.wrapping_add(v311) == (0i64 as i32))) {
																		(v278, v279) = (false, v284);
																		break 'b72;
																	} else {
																		v316 = (cx.fp as u64).wrapping_add(18440);
																		v317 = (((v316 as u64)) as *const i32).read_unaligned();
																		v318 = (cx.fp as u64).wrapping_add(18452);
																		v319 = (((v318 as u64)) as *const i32).read_unaligned();
																		if ((v317.wrapping_add(v319) == (0i64 as i32))) {
																			(v278, v279) = (false, v284);
																			break 'b72;
																		} else {
																			v324 = (cx.fp as u64).wrapping_add(18444);
																			v325 = (((v324 as u64)) as *const i32).read_unaligned();
																			v326 = (cx.fp as u64).wrapping_add(18456);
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
														v383 = (cx.fp as u64).wrapping_add(18432);
														core::ptr::copy((v382 as u64) as *const u8, (v383 as u64) as *mut u8, 40);
														v385 = (cx.fp as u64).wrapping_add(18464);
														v386 = (((v385 as u64)) as *const u32).read_unaligned();
														if ((v386 == 0u32)) {
															(v373, v374) = (false, v379);
															break 'b61;
														} else {
															v391 = (cx.fp as u64).wrapping_add(18436);
															v392 = (((v391 as u64)) as *const i16).read_unaligned();
															if ((((v392 as i32)) < (0i64 as i32))) {
																(v373, v374) = (false, v379);
																break 'b61;
															} else {
																v397 = (cx.fp as u64).wrapping_add(18438);
																v398 = (((v397 as u64)) as *const i16).read_unaligned();
																if ((((v398 as i32)) < (0i64 as i32))) {
																	(v373, v374) = (false, v379);
																	break 'b61;
																} else {
																	v403 = (cx.fp as u64).wrapping_add(18448);
																	v404 = (((v403 as u64)) as *const i32).read_unaligned();
																	v405 = (cx.fp as u64).wrapping_add(18460);
																	v406 = (((v405 as u64)) as *const i32).read_unaligned();
																	if ((v404.wrapping_add(v406) == (0i64 as i32))) {
																		(v373, v374) = (false, v379);
																		break 'b61;
																	} else {
																		v411 = (cx.fp as u64).wrapping_add(18440);
																		v412 = (((v411 as u64)) as *const i32).read_unaligned();
																		v413 = (cx.fp as u64).wrapping_add(18452);
																		v414 = (((v413 as u64)) as *const i32).read_unaligned();
																		if ((v412.wrapping_add(v414) == (0i64 as i32))) {
																			(v373, v374) = (false, v379);
																			break 'b61;
																		} else {
																			v419 = (cx.fp as u64).wrapping_add(18444);
																			v420 = (((v419 as u64)) as *const i32).read_unaligned();
																			v421 = (cx.fp as u64).wrapping_add(18456);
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

/// `packBucketsKernel`'s chunk of every lane.
pub(super) unsafe fn ia0c52e95b74680a4(cx: Cx) {
	let mut v3: R<2>;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v13: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v77: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v103: u32;
	'b5: {
		v3 = R([vdupq_n_u32(u32::MAX); 2]);
		v4 = (*cx.argv.add(0) as u64);
		v5 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = R([vdupq_n_u32(0); 2]);
		v15 = (((v4 as u64)) as *const u32).read_unaligned();
		v17 = (((v4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v4.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v22 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v26 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v26)) {
				return;
			} else {
				v31 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v36 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v31 >= v36)) {
					return;
				} else {
					v40 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v45 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v40 >= v45)) {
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
	v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v52 = cge_r(v50, splat(v19 as u32));
	v53 = bic_r(v3, v52);
	v54 = any(&v53);
	if v54 {
		'b15: {
			v56 = mul_r(splat(32u32 as u32), v50);
			v57 = bsl_r(v53, { let w0 = words2(v56); let w1 = words2(splat(v17 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			if v54 {
				(v60, v61, v62, v63) = (v53, 0u32, v13, splat(0u32 as u32));
				'l14: loop {
					'b20: {
						v64 = add_r(v57, splat(v61 as u32));
						v65 = cge_r(v64, splat(v15 as u32));
						v66 = mul_r(v64, splat(v17 as u32));
						v70 = orr_r(v65, cge_r(v66, add_r(v56, splat(32u32 as u32))));
						v71 = and_r(v60, v70);
						v72 = orr_r(v62, v71);
						v73 = bic_r(v60, v72);
						v74 = bic_r(v73, v52);
						v75 = any(&v74);
						if v75 {
							v81 = v66;
							v83 = sub_r(v81, v56);
							v87 = ld_u32((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v74, v64), 4);
							v89 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v90 = bic_r(v74, v89);
							v92 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v87.0[r], vreinterpretq_s32_u32(vandq_u32(v83.0[r], vdupq_n_u32(31))))));
							v98 = bsl_r(v74, orr_r(v63, bsl_r(v90, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v87.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 2]), v83).0[r], vdupq_n_u32(31))))))), v92)), v63);
							v101 = v98;
							break 'b20;
						} else {
							v101 = v63;
							break 'b20;
						}
					}
					if v75 {
						v103 = v61.wrapping_add(1u32);
						if v75 {
							if ((v103 < 34u32)) {
								(v60, v61, v62, v63) = (v74, v103, v72, v101);
								continue 'l14;
							} else {
								v77 = v101;
								break 'b15;
							}
						} else {
							v77 = v101;
							break 'b15;
						}
					} else {
						v77 = v101;
						break 'b15;
					}
				}
			} else {
				v77 = splat(0u32 as u32);
				break 'b15;
			}
		}
		if v54 {
			stj_u32(v53, v77, |j| ((0u64.wrapping_add((v6 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `rowBucketsKernel`'s chunk of some lanes.
pub(super) unsafe fn ia2b54653475ca85a(cx: Cx, k: R<2>) {
	let mut v5: R<2>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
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
		v19 = R([vdupq_n_u32(0); 2]);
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
			v64 = bsl_r(v61, { let w0 = words2(v56); let w1 = words2(splat(v25 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v66 = mul_r(bsl_r(v61, { let w0 = words2(v56); let w1 = words2(splat(v25 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(8u32 as u32));
			v69 = add64(splat64(v7 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v71 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v61, v66), 4);
			v73 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u8, ix_on(v61, v66), 4);
			v75 = clt_r(v64, v73);
			v76 = and_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v80 = mul_r(splat(32u32 as u32), v64);
				v81 = bsl_r(v76, { let w0 = words2(v80); let w1 = words2(v71); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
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
								v108 = i1c8324eaf245ec36(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v100, v69, v8, v9, v10, v11, v90);
								v110 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v107.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v111 = bic_r(v100, v110);
								v113 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v108.0[r], vreinterpretq_s32_u32(vandq_u32(v107.0[r], vdupq_n_u32(31))))));
								v119 = bsl_r(v100, orr_r(v89, bsl_r(v111, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v108.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 2]), v107).0[r], vdupq_n_u32(31))))))), v113)), v89);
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
			stj_u32(v61, v84, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `initBatchTreesKernel`'s chunk of every lane.
pub(super) unsafe fn ia748351d6fc4144a(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v76: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: u32;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v266: u32;
	let mut v268: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v97: R<2>;
	let mut v188: u32;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v110: u32;
	let mut v200: u32;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v219: R<4>;
	let mut v217: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v230: R<4>;
	let mut v232: R<4>;
	let mut v234: R<4>;
	let mut v236: R<4>;
	let mut v238: R<4>;
	let mut v240: R<4>;
	let mut v242: R<4>;
	let mut v244: u64;
	let mut v141: R<4>;
	let mut v139: u64;
	let mut v248: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: u64;
	let mut v259: u64;
	let mut v171: u64;
	let mut v182: u64;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v76 = fla((cx.fp as u64).wrapping_add(14848), 12);
		zrob((cx.fp as u64).wrapping_add(14848), &v1, 12);
		zro(at((cx.fp as u64).wrapping_add(14848), iota(0), 12), &v1, 8);
		{ let i = words2(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v80 = fla((cx.fp as u64).wrapping_add(14852), 12);
		{ let i = words2(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(14852)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v82 = fla((cx.fp as u64).wrapping_add(14856), 12);
		{ let i = words2(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(14856)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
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
					cpy(at(0u64.wrapping_add((v5 as u64)), v97, 12), at((cx.fp as u64).wrapping_add(14848), iota(0), 12), &v90, 12);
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
					stj_u32(v106, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(((((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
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
					stj_u32(v119, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(((((v122 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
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
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 7] as *const u8, (v145 as u64) as *mut u8, 12); }
				v148 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 7] as *const u8, (v148 as u64) as *mut u8, 12); }
				(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				v153 = fla((cx.fp as u64).wrapping_add(16128), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v155 = fla((cx.fp as u64).wrapping_add(16132), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v157 = fla((cx.fp as u64).wrapping_add(16136), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v159 = fla((cx.fp as u64).wrapping_add(16140), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v161 = fla((cx.fp as u64).wrapping_add(16144), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v163 = fla((cx.fp as u64).wrapping_add(16148), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v165 = fla((cx.fp as u64).wrapping_add(16152), 28);
				{ let i = words2(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v167 = v10.wrapping_add(v85);
				{ let f = at((cx.fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v131) & 7] as *const u8, (v167 as u64) as *mut u8, 28); }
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
				cpy(at(0u64.wrapping_add((v5 as u64)), v268, 12), at((cx.fp as u64).wrapping_add(14848), iota(0), 12), &v1, 12);
				v275 = clt_r(v71, splat(v34.wrapping_mul(v36) as u32));
				v276 = any(&v275);
				if v276 {
					v188 = v266.wrapping_mul(v36);
					stj_u32(v275, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v7 as u64))).wrapping_add(((((v188 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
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
					stj_u32(v197, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(((((v200 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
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
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 7] as *const u8, (v222 as u64) as *mut u8, 12); }
				v225 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 7] as *const u8, (v225 as u64) as *mut u8, 12); }
				(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = fla((cx.fp as u64).wrapping_add(16128), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v232 = fla((cx.fp as u64).wrapping_add(16132), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v234 = fla((cx.fp as u64).wrapping_add(16136), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v236 = fla((cx.fp as u64).wrapping_add(16140), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v238 = fla((cx.fp as u64).wrapping_add(16144), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v240 = fla((cx.fp as u64).wrapping_add(16148), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v242 = fla((cx.fp as u64).wrapping_add(16152), 28);
				{ let i = words2(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v244 = v10.wrapping_add(v85);
				{ let f = at((cx.fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v209) & 7] as *const u8, (v244 as u64) as *mut u8, 28); }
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

