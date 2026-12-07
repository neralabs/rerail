//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w16::*;
use super::shared::*;

/// `predictForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn ibcfe4b05cb2eef8b(cx: Cx, k: R<4>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v13: R<4>;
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
	let mut v33: R<4>;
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
	let mut v100: R<4>;
	let mut v101: u32;
	let mut v102: R<4>;
	let mut v105: u32;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v111: u32;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: bool;
	let mut v89: u32;
	let mut v94: u32;
	let mut v122: bool;
	let mut v123: bool;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v163: R<4>;
	let mut v141: R<4>;
	let mut v145: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v624: R<4>;
	let mut v399: bool;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v177: R<4>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v404: bool;
	let mut v408: R<8>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v414: R<4>;
	let mut v415: u32;
	let mut v416: R<4>;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v191: R<4>;
	let mut v417: bool;
	let mut v431: bool;
	let mut v419: R<4>;
	let mut v197: u64;
	let mut v199: u32;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v205: R<4>;
	let mut v436: R<4>;
	let mut v439: R<4>;
	let mut v420: R<4>;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v424: f32;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v429: bool;
	let mut v440: R<4>;
	let mut v441: R<4>;
	let mut v442: bool;
	let mut v598: R<4>;
	let mut v600: R<4>;
	let mut v601: R<4>;
	let mut v605: R<4>;
	let mut v606: R<4>;
	let mut v607: R<4>;
	let mut v608: R<4>;
	let mut v612: R<4>;
	let mut v613: R<4>;
	let mut v614: R<4>;
	let mut v617: R<4>;
	let mut v618: R<4>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v219: R<4>;
	let mut v446: R<4>;
	let mut v450: R<4>;
	let mut v451: R<4>;
	let mut v455: R<4>;
	let mut v456: R<4>;
	let mut v457: R<4>;
	let mut v460: R<4>;
	let mut v464: R<4>;
	let mut v469: R<4>;
	let mut v474: R<4>;
	let mut v479: R<4>;
	let mut v483: R<4>;
	let mut v486: R<4>;
	let mut v620: R<4>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v487: R<4>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v491: R<4>;
	let mut v492: R<4>;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v498: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v502: bool;
	let mut v504: R<4>;
	let mut v508: R<4>;
	let mut v513: R<4>;
	let mut v518: R<4>;
	let mut v523: R<4>;
	let mut v528: R<4>;
	let mut v533: R<4>;
	let mut v538: R<4>;
	let mut v543: R<4>;
	let mut v547: R<4>;
	let mut v552: R<8>;
	let mut v556: R<4>;
	let mut v557: R<4>;
	let mut v562: R<8>;
	let mut v564: R<4>;
	let mut v565: R<4>;
	let mut v566: R<4>;
	let mut v567: R<4>;
	let mut v572: R<4>;
	let mut v578: R<4>;
	let mut v581: R<4>;
	let mut v239: u64;
	let mut v241: u32;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v247: R<4>;
	let mut v584: R<4>;
	let mut v588: R<4>;
	let mut v591: R<4>;
	let mut v593: u32;
	let mut v253: u64;
	let mut v255: u32;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v261: R<4>;
	let mut v263: R<4>;
	let mut v265: R<4>;
	let mut v267: R<4>;
	let mut v269: R<4>;
	let mut v278: u64;
	let mut v280: u32;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v286: R<4>;
	let mut v292: u64;
	let mut v294: u32;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v300: R<4>;
	let mut v306: u64;
	let mut v308: u32;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v314: R<4>;
	let mut v320: u64;
	let mut v322: u32;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v328: R<4>;
	let mut v334: u64;
	let mut v336: u32;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v342: R<4>;
	let mut v348: u64;
	let mut v350: u32;
	let mut v352: R<4>;
	let mut v353: R<4>;
	let mut v356: R<4>;
	let mut v362: u64;
	let mut v364: u32;
	let mut v366: R<4>;
	let mut v367: R<4>;
	let mut v370: R<4>;
	let mut v376: u64;
	let mut v378: u32;
	let mut v380: R<4>;
	let mut v381: R<4>;
	let mut v384: R<4>;
	let mut v386: R<4>;
	let mut v388: R<4>;
	let mut v390: R<4>;
	let mut v392: R<4>;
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
		v33 = R([vdupq_n_u32(0); 4]);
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
		v107 = bsl_r(v13, { let w0 = words4(v106); let w1 = words4(splat(v105 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
		v108 = bsl_r(v13, { let w0 = words4(v106); let w1 = words4(splat(v105 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = bsl_r(v13, { let w0 = words4(v110); let w1 = words4(splat(v111 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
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
							v159 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v155, ((v157 as u16)), v114[0], v114[1], v114[2], v114[3]);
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
							v173 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v169, ((v171 as u16)), v114[0], v114[1], v114[2], v114[3]);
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
							v187 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v183, ((v185 as u16)), v114[0], v114[1], v114[2], v114[3]);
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
							v201 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v197, ((v199 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v202 = v201;
							v205 = v202;
							break 'b41;
						} else {
							v205 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						if ((4u32 < v62)) {
							v211 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v213 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v215 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v211, ((v213 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v216 = v215;
							v219 = v216;
							break 'b50;
						} else {
							v219 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						if ((5u32 < v62)) {
							v225 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v227 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v229 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v225, ((v227 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v230 = v229;
							v233 = v230;
							break 'b60;
						} else {
							v233 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b66: {
						if ((6u32 < v62)) {
							v239 = v15.wrapping_add((((6u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v241 = (((v16.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v243 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v239, ((v241 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v244 = v243;
							v247 = v244;
							break 'b66;
						} else {
							v247 = splat(0u32 as u32);
							break 'b66;
						}
					}
					'b71: {
						if ((7u32 < v62)) {
							v253 = v15.wrapping_add((((7u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v255 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v257 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v253, ((v255 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v258 = v257;
							v261 = v258;
							break 'b71;
						} else {
							v261 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v263 = orr_r(v163, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v265 = orr_r(v191, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v205.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v267 = orr_r(v219, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v233.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v269 = orr_r(v247, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					if ((!v122)) {
						'b76: {
							if ((8u32 < v62)) {
								v278 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v280 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v282 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v278, ((v280 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v283 = v282;
								v286 = v283;
								break 'b76;
							} else {
								v286 = splat(0u32 as u32);
								break 'b76;
							}
						}
						'b79: {
							if ((9u32 < v62)) {
								v292 = v15.wrapping_add((((9u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v294 = (((v16.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v296 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v292, ((v294 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v297 = v296;
								v300 = v297;
								break 'b79;
							} else {
								v300 = splat(0u32 as u32);
								break 'b79;
							}
						}
						'b82: {
							if ((10u32 < v62)) {
								v306 = v15.wrapping_add((((10u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v308 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v310 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v306, ((v308 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v311 = v310;
								v314 = v311;
								break 'b82;
							} else {
								v314 = splat(0u32 as u32);
								break 'b82;
							}
						}
						'b85: {
							if ((11u32 < v62)) {
								v320 = v15.wrapping_add((((11u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v322 = (((v16.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v324 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v320, ((v322 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v325 = v324;
								v328 = v325;
								break 'b85;
							} else {
								v328 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b88: {
							if ((12u32 < v62)) {
								v334 = v15.wrapping_add((((12u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v336 = (((v16.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v338 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v334, ((v336 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v339 = v338;
								v342 = v339;
								break 'b88;
							} else {
								v342 = splat(0u32 as u32);
								break 'b88;
							}
						}
						'b91: {
							if ((13u32 < v62)) {
								v348 = v15.wrapping_add((((13u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v350 = (((v16.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v352 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v348, ((v350 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v353 = v352;
								v356 = v353;
								break 'b91;
							} else {
								v356 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b94: {
							if ((14u32 < v62)) {
								v362 = v15.wrapping_add((((14u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v364 = (((v16.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v366 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v362, ((v364 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v367 = v366;
								v370 = v367;
								break 'b94;
							} else {
								v370 = splat(0u32 as u32);
								break 'b94;
							}
						}
						'b97: {
							if ((15u32 < v62)) {
								v376 = v15.wrapping_add((((15u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v378 = (((v16.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v380 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v119[0], v119[1], v119[2], v119[3], v376, ((v378 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v381 = v380;
								v384 = v381;
								break 'b97;
							} else {
								v384 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v386 = orr_r(v286, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v300.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v388 = orr_r(v314, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v328.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v390 = orr_r(v342, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v356.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v392 = orr_r(v370, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v384.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						(v133, v134, v135, v136, v137, v138, v139, v140) = (v263, v265, v267, v269, v386, v388, v390, v392);
						break 'b17;
					} else {
						(v133, v134, v135, v136, v137, v138, v139, v140) = (v263, v265, v267, v269, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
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
			(v394, v395, v396, v397, v398) = (v119, v150, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v399 = any(&v394);
				if v399 {
					v402 = clt_r(v395, v145);
					v403 = and_r(v394, v402);
					v404 = any(&v403);
					if v404 {
						v408 = mul64(cat_w(v395, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
						v410 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v403, v395), 4);
						v411 = v410;
						(v414, v415, v416) = (v403, 0u32, v411);
						'l32: loop {
							'b40: {
								v417 = any(&v414);
								if v417 {
									'b42: {
										v431 = (v415 < v64);
										if v431 {
											v436 = bsl_r(v414, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v416.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v431 { u32::MAX } else { 0 }));
											v439 = v436;
											break 'b42;
										} else {
											v439 = splat(if v431 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									v440 = v439;
									v441 = and_r(v414, v440);
									v442 = any(&v441);
									if v442 {
										'b57: {
											v446 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v416.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v450 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v441, v446), 4);
											v451 = add_r(v446, splat(1u32 as u32));
											v455 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v441, v451), 4);
											v456 = and_r(v450, splat(65535u32 as u32));
											v457 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v450.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											if v122 {
												v460 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v456.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v464 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v460, splat(0u32 as u32)), splat(1))), v133);
												v469 = orr_r(v464, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v460, splat(1u32 as u32)), splat(1))), v134));
												v474 = orr_r(v469, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v460, splat(2u32 as u32)), splat(1))), v135));
												v479 = orr_r(v474, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v460, splat(3u32 as u32)), splat(1))), v136));
												v483 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v479.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v456, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v486 = v483;
												break 'b57;
											} else {
												if v123 {
													v504 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v456.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v508 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v504, splat(0u32 as u32)), splat(1))), v133);
													v513 = orr_r(v508, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v504, splat(1u32 as u32)), splat(1))), v134));
													v518 = orr_r(v513, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v504, splat(2u32 as u32)), splat(1))), v135));
													v523 = orr_r(v518, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v504, splat(3u32 as u32)), splat(1))), v136));
													v528 = orr_r(v523, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v504, splat(4u32 as u32)), splat(1))), v137));
													v533 = orr_r(v528, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v504, splat(5u32 as u32)), splat(1))), v138));
													v538 = orr_r(v533, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v504, splat(6u32 as u32)), splat(1))), v139));
													v543 = orr_r(v538, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v504, splat(7u32 as u32)), splat(1))), v140));
													v547 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v543.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v456, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
													v486 = v547;
													break 'b57;
												} else {
													v552 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v456, splat(v68 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
													v556 = { let c0: R<4> = and_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v450.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)); i9a8a323ceb6ce8f7(cx, fp.wrapping_add(24576), v441[0], v441[1], v441[2], v441[3], v552[0], v552[1], v552[2], v552[3], v552[4], v552[5], v552[6], v552[7], c0[0], c0[1], c0[2], c0[3], v114[0], v114[1], v114[2], v114[3]) };
													v557 = v556;
													v486 = v557;
													break 'b57;
												}
											}
										}
										'b65: {
											v487 = ceq_r(v457, splat(1u32 as u32));
											v488 = clt_r(v486, v455);
											v489 = and_r(v487, splat(1));
											v491 = and_r(v489, and_r(v488, splat(1)));
											v492 = ceq_r(v457, splat(0u32 as u32));
											v493 = ceq_r(v486, v455);
											v494 = and_r(v492, splat(1));
											v498 = cne_r(orr_r(v491, and_r(v494, and_r(v493, splat(1)))), R([vdupq_n_u32(0); 4]));
											v500 = ceq_r(v457, splat(2u32 as u32));
											v501 = and_r(v441, v500);
											v502 = any(&v501);
											if v502 {
												v562 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v455, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
												v564 = and_r(v486, splat(0xffff));
												v565 = clt_r(v564, splat(512u32 as u32));
												v566 = v565;
												v567 = and_r(v501, v566);
												v572 = lda_u32(add64(v562, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v564.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v567);
												v578 = bsl_r(v501, and_r(v565, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v572.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v564, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v498);
												v581 = v578;
												break 'b65;
											} else {
												v581 = v498;
												break 'b65;
											}
										}
										v584 = add_r(v446, sub_r(splat(3u32 as u32), and_r(v581, splat(1))));
										v588 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v441, v584), 4);
										v591 = bsl_r(v441, v588, v416);
										if v442 {
											v593 = v415.wrapping_add(1u32);
											(v414, v415, v416) = (v441, v593, v591);
											continue 'l32;
										} else {
											v419 = v591;
											break 'b40;
										}
									} else {
										v419 = v416;
										break 'b40;
									}
								} else {
									v419 = v416;
									break 'b40;
								}
							}
							'b49: {
								v420 = v419;
								v422 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v420.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v423 = and_r(v403, v422);
								v424 = f32::from_bits(2143289344u32 as u32);
								v425 = bsl_r(v423, splat(v424.to_bits()), v397);
								v426 = bsl_r(v423, splat(v424.to_bits()), v398);
								v427 = orr_r(v396, v423);
								v428 = bic_r(v403, v427);
								v429 = any(&v428);
								if v429 {
									v598 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v420, splat((1i64 as i32) as u32)));
									v600 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v428, v395), 4);
									v601 = mul_r(splat(2u32 as u32), v598);
									v605 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v428, v601), 4);
									v606 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v600.0[r], v605.0[r], v426.0[r]); r += 1; } R(_o) };
									v607 = bsl_r(v428, v606, v426);
									v608 = add_r(v601, splat(1u32 as u32));
									v612 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v428, v608), 4);
									v613 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v600.0[r], v612.0[r], v425.0[r]); r += 1; } R(_o) };
									v614 = bsl_r(v428, v613, v425);
									(v617, v618) = (v614, v607);
									break 'b49;
								} else {
									(v617, v618) = (v425, v426);
									break 'b49;
								}
							}
							if v429 {
								v620 = add_r(v395, splat(v66 as u32));
								(v394, v395, v396, v397, v398) = (v428, v620, v427, v617, v618);
								continue 'l21;
							} else {
								(v126, v127) = (v618, v617);
								break 'b14;
							}
						}
					} else {
						(v126, v127) = (v398, v397);
						break 'b14;
					}
				} else {
					(v126, v127) = (v398, v397);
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
			v624 = mul_r(splat((2i64 as i32) as u32), v102);
			sta_u32(add64(splat64(v24 as u64), mul64(sx64(v624), splat64(4u64 as u64))), v13, v126);
			sta_u32(add64(splat64(v24 as u64), mul64(sx64(add_r(v624, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v13, v127);
			break 'b22;
		} else {
			break 'b22;
		}
	}
	(st.add(16) as *mut R<4>).write_unaligned(v13);
	(st.add(80) as *mut u32).write_unaligned(v66);
	(st.add(96) as *mut u32).write_unaligned(v105);
	(st.add(112) as *mut R<4>).write_unaligned(v107);
	(st.add(176) as *mut R<4>).write_unaligned(v108);
	(st.add(240) as *mut R<4>).write_unaligned(v116);
	(st.add(304) as *mut R<4>).write_unaligned(v117);
	(st.add(368) as *mut R<4>).write_unaligned(v119);
	(st.add(432) as *mut bool).write_unaligned(v120);
	(st.add(448) as *mut R<4>).write_unaligned(v126);
	(st.add(512) as *mut R<4>).write_unaligned(v127);
	return 1;
}

