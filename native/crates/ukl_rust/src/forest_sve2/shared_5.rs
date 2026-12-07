//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `predictForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i95d68c8d69b2e5e9(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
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
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v624: R<2>;
	let mut v399: bool;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v408: R<4>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: u32;
	let mut v416: R<2>;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v417: bool;
	let mut v431: bool;
	let mut v419: R<2>;
	let mut v197: u64;
	let mut v199: u32;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v436: R<2>;
	let mut v439: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: f32;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v446: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v464: R<2>;
	let mut v469: R<2>;
	let mut v474: R<2>;
	let mut v479: R<2>;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v620: R<2>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v504: R<2>;
	let mut v508: R<2>;
	let mut v513: R<2>;
	let mut v518: R<2>;
	let mut v523: R<2>;
	let mut v528: R<2>;
	let mut v533: R<2>;
	let mut v538: R<2>;
	let mut v543: R<2>;
	let mut v547: R<2>;
	let mut v552: R<4>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v562: R<4>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v572: R<2>;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v239: u64;
	let mut v241: u32;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v584: R<2>;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v593: u32;
	let mut v253: u64;
	let mut v255: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v278: u64;
	let mut v280: u32;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v292: u64;
	let mut v294: u32;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v306: u64;
	let mut v308: u32;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v314: R<2>;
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
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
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
		v107 = { let w0 = words2(v106); let w1 = words2(splat(v105 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v13); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
		v108 = { let w0 = words2(v106); let w1 = words2(splat(v105 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v13); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = { let w0 = words2(v110); let w1 = words2(splat(v111 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v13); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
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
							v159 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v155, ((v157 as u16)), v114);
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
							v173 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v169, ((v171 as u16)), v114);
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
							v187 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v183, ((v185 as u16)), v114);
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
							v201 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v197, ((v199 as u16)), v114);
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
							v215 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v211, ((v213 as u16)), v114);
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
							v229 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v225, ((v227 as u16)), v114);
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
							v243 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v239, ((v241 as u16)), v114);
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
							v257 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v253, ((v255 as u16)), v114);
							v258 = v257;
							v261 = v258;
							break 'b71;
						} else {
							v261 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v263 = orr_r(v163, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v265 = orr_r(v191, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v205.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v267 = orr_r(v219, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v233.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v269 = orr_r(v247, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					if ((!v122)) {
						'b76: {
							if ((8u32 < v62)) {
								v278 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v280 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v282 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v278, ((v280 as u16)), v114);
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
								v296 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v292, ((v294 as u16)), v114);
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
								v310 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v306, ((v308 as u16)), v114);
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
								v324 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v320, ((v322 as u16)), v114);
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
								v338 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v334, ((v336 as u16)), v114);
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
								v352 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v348, ((v350 as u16)), v114);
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
								v366 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v362, ((v364 as u16)), v114);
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
								v380 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v119, v376, ((v378 as u16)), v114);
								v381 = v380;
								v384 = v381;
								break 'b97;
							} else {
								v384 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v386 = orr_r(v286, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v300.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v388 = orr_r(v314, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v328.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v390 = orr_r(v342, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v356.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v392 = orr_r(v370, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v384.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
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
			v145 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v141.0[r], v119.0[r]); r += 1; } R(_o) };
			v149 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v112.0[r], v119.0[r]); r += 1; } R(_o) };
			v150 = add_r(v149, v108);
			(v394, v395, v396, v397, v398) = (v119, v150, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v399 = any(&v394);
				if v399 {
					v402 = clt_r(v395, v145);
					v403 = and_r(v394, v402);
					v404 = any(&v403);
					if v404 {
						v408 = mul64(cat_w(v395, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v410 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v395.0[r], v403.0[r]); r += 1; } R(_o) };
						v411 = v410;
						(v414, v415, v416) = (v403, 0u32, v411);
						'l32: loop {
							'b40: {
								v417 = any(&v414);
								if v417 {
									'b42: {
										v431 = (v415 < v64);
										if v431 {
											v436 = bsl_r(v414, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v416.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v431 { u32::MAX } else { 0 }));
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
											v446 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v416.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v450 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v446.0[r], v441.0[r]); r += 1; } R(_o) };
											v451 = add_r(v446, splat(1u32 as u32));
											v455 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v451.0[r], v441.0[r]); r += 1; } R(_o) };
											v456 = and_r(v450, splat(65535u32 as u32));
											v457 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v450.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											if v122 {
												v460 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v456.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v464 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v460, splat(0u32 as u32)), splat(1))), v133);
												v469 = orr_r(v464, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v460, splat(1u32 as u32)), splat(1))), v134));
												v474 = orr_r(v469, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v460, splat(2u32 as u32)), splat(1))), v135));
												v479 = orr_r(v474, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v460, splat(3u32 as u32)), splat(1))), v136));
												v483 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v479.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v456, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v486 = v483;
												break 'b57;
											} else {
												if v123 {
													v504 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v456.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v508 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(0u32 as u32)), splat(1))), v133);
													v513 = orr_r(v508, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(1u32 as u32)), splat(1))), v134));
													v518 = orr_r(v513, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(2u32 as u32)), splat(1))), v135));
													v523 = orr_r(v518, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(3u32 as u32)), splat(1))), v136));
													v528 = orr_r(v523, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(4u32 as u32)), splat(1))), v137));
													v533 = orr_r(v528, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(5u32 as u32)), splat(1))), v138));
													v538 = orr_r(v533, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(6u32 as u32)), splat(1))), v139));
													v543 = orr_r(v538, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v504, splat(7u32 as u32)), splat(1))), v140));
													v547 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v543.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v456, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
													v486 = v547;
													break 'b57;
												} else {
													v552 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v456, splat(v68 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v556 = ifca963d18bbb8363(cx, fp.wrapping_add(24576), v441, v552, and_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v450.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)), v114);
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
											v498 = cne_r(orr_r(v491, and_r(v494, and_r(v493, splat(1)))), R([vdupq_n_u32(0); 2]));
											v500 = ceq_r(v457, splat(2u32 as u32));
											v501 = and_r(v441, v500);
											v502 = any(&v501);
											if v502 {
												v562 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v455, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v564 = and_r(v486, splat(0xffff));
												v565 = clt_r(v564, splat(512u32 as u32));
												v566 = v565;
												v567 = and_r(v501, v566);
												v572 = lda_u32(add64(v562, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v564.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v567);
												v578 = bsl_r(v501, and_r(v565, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v572.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v564, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v498);
												v581 = v578;
												break 'b65;
											} else {
												v581 = v498;
												break 'b65;
											}
										}
										v584 = add_r(v446, sub_r(splat(3u32 as u32), and_r(v581, splat(1))));
										v588 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v584.0[r], v441.0[r]); r += 1; } R(_o) };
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
								v422 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v420.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v423 = and_r(v403, v422);
								v424 = f32::from_bits(2143289344u32 as u32);
								v425 = bsl_r(v423, splat(v424.to_bits()), v397);
								v426 = bsl_r(v423, splat(v424.to_bits()), v398);
								v427 = orr_r(v396, v423);
								v428 = bic_r(v403, v427);
								v429 = any(&v428);
								if v429 {
									v598 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v420, splat((1i64 as i32) as u32)));
									v600 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v395.0[r], v428.0[r]); r += 1; } R(_o) };
									v601 = mul_r(splat(2u32 as u32), v598);
									v605 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v601.0[r], v428.0[r]); r += 1; } R(_o) };
									v606 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v600.0[r], v605.0[r], v426.0[r]); r += 1; } R(_o) };
									v607 = bsl_r(v428, v606, v426);
									v608 = add_r(v601, splat(1u32 as u32));
									v612 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v608.0[r], v428.0[r]); r += 1; } R(_o) };
									v613 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v600.0[r], v612.0[r], v425.0[r]); r += 1; } R(_o) };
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

/// `scanFlatTreesKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia77949cfbf3b8bf4(cx: Cx) {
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

/// `predictForestKernel`'s region 1 (Split(635, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia883f6fa53a86f94(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v13: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v644: R<2>;
	let mut v649: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v658: u32;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v678: R<2>;
	let mut v683: R<2>;
	let mut v663: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v694: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 2]);
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v66 = (st.add(320) as *const u32).read_unaligned();
	v105 = (st.add(336) as *const u32).read_unaligned();
	v107 = (st.add(352) as *const R<2>).read_unaligned();
	v108 = (st.add(384) as *const R<2>).read_unaligned();
	v116 = (st.add(416) as *const R<2>).read_unaligned();
	v117 = (st.add(448) as *const R<2>).read_unaligned();
	v118 = (st.add(480) as *const R<2>).read_unaligned();
	v119 = (st.add(512) as *const bool).read_unaligned();
	v125 = (st.add(528) as *const R<2>).read_unaligned();
	v126 = (st.add(560) as *const R<2>).read_unaligned();
	if ((v66 == 1u32)) {
		if v119 {
			v644 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v125, v644, v118); for r in 0..2 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v649 = add_r(v644, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v126, v649, v118); for r in 0..2 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v641 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v642 = any(&v641);
		if v642 {
			'b11: {
				if v642 {
					if ((0u32 < v66)) {
						(v658, v659, v660) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v663 = mul_r(splat(2u32 as u32), add_r(splat(v658.wrapping_mul(v105) as u32), v107));
							v667 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v663.0[r], v641.0[r]); r += 1; } R(_o) };
							v668 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfaddq_f32_bits(v659.0[r], v667.0[r]); r += 1; } R(_o) };
							v669 = add_r(v663, splat(1u32 as u32));
							v673 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v669.0[r], v641.0[r]); r += 1; } R(_o) };
							v674 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfaddq_f32_bits(v660.0[r], v673.0[r]); r += 1; } R(_o) };
							if v642 {
								v694 = v658.wrapping_add(1u32);
								if v642 {
									if ((v694 < v66)) {
										(v658, v659, v660) = (v694, v668, v674);
										continue 'l12;
									} else {
										(v676, v677) = (v668, v674);
										break 'b11;
									}
								} else {
									(v676, v677) = (v668, v674);
									break 'b11;
								}
							} else {
								(v676, v677) = (v668, v674);
								break 'b11;
							}
						}
					} else {
						(v676, v677) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v676, v677) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v678 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v676, v678, v641); for r in 0..2 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v683 = add_r(v678, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v677, v683, v641); for r in 0..2 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `predictForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iac436fb4511c00ce(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v623: R<2>;
	let mut v398: bool;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v407: R<4>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: u32;
	let mut v415: R<2>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v416: bool;
	let mut v430: bool;
	let mut v418: R<2>;
	let mut v196: u64;
	let mut v198: u32;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: f32;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v597: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v210: u64;
	let mut v212: u32;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v445: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v459: R<2>;
	let mut v463: R<2>;
	let mut v468: R<2>;
	let mut v473: R<2>;
	let mut v478: R<2>;
	let mut v482: R<2>;
	let mut v485: R<2>;
	let mut v619: R<2>;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v232: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: bool;
	let mut v503: R<2>;
	let mut v507: R<2>;
	let mut v512: R<2>;
	let mut v517: R<2>;
	let mut v522: R<2>;
	let mut v527: R<2>;
	let mut v532: R<2>;
	let mut v537: R<2>;
	let mut v542: R<2>;
	let mut v546: R<2>;
	let mut v551: R<4>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v561: R<4>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v571: R<2>;
	let mut v577: R<2>;
	let mut v580: R<2>;
	let mut v238: u64;
	let mut v240: u32;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v583: R<2>;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v592: u32;
	let mut v252: u64;
	let mut v254: u32;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v277: u64;
	let mut v279: u32;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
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
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v391: R<2>;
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
		v107 = { let w0 = words2(v106); let w1 = words2(splat(v105 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v108 = { let w0 = words2(v106); let w1 = words2(splat(v105 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = { let w0 = words2(v110); let w1 = words2(splat(v111 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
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
							v158 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v154, ((v156 as u16)), v114);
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
							v172 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v168, ((v170 as u16)), v114);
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
							v186 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v182, ((v184 as u16)), v114);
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
							v200 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v196, ((v198 as u16)), v114);
							v201 = v200;
							v204 = v201;
							break 'b41;
						} else {
							v204 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						if ((4u32 < v62)) {
							v210 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v212 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v214 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v210, ((v212 as u16)), v114);
							v215 = v214;
							v218 = v215;
							break 'b50;
						} else {
							v218 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						if ((5u32 < v62)) {
							v224 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v226 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v228 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v224, ((v226 as u16)), v114);
							v229 = v228;
							v232 = v229;
							break 'b60;
						} else {
							v232 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b66: {
						if ((6u32 < v62)) {
							v238 = v15.wrapping_add((((6u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v240 = (((v16.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v242 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v238, ((v240 as u16)), v114);
							v243 = v242;
							v246 = v243;
							break 'b66;
						} else {
							v246 = splat(0u32 as u32);
							break 'b66;
						}
					}
					'b71: {
						if ((7u32 < v62)) {
							v252 = v15.wrapping_add((((7u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v254 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v256 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v252, ((v254 as u16)), v114);
							v257 = v256;
							v260 = v257;
							break 'b71;
						} else {
							v260 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v262 = orr_r(v162, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v176.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v264 = orr_r(v190, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v204.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v266 = orr_r(v218, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v232.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v268 = orr_r(v246, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v260.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					if ((!v121)) {
						'b76: {
							if ((8u32 < v62)) {
								v277 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v279 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v281 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v277, ((v279 as u16)), v114);
								v282 = v281;
								v285 = v282;
								break 'b76;
							} else {
								v285 = splat(0u32 as u32);
								break 'b76;
							}
						}
						'b79: {
							if ((9u32 < v62)) {
								v291 = v15.wrapping_add((((9u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v293 = (((v16.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v295 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v291, ((v293 as u16)), v114);
								v296 = v295;
								v299 = v296;
								break 'b79;
							} else {
								v299 = splat(0u32 as u32);
								break 'b79;
							}
						}
						'b82: {
							if ((10u32 < v62)) {
								v305 = v15.wrapping_add((((10u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v307 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v309 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v305, ((v307 as u16)), v114);
								v310 = v309;
								v313 = v310;
								break 'b82;
							} else {
								v313 = splat(0u32 as u32);
								break 'b82;
							}
						}
						'b85: {
							if ((11u32 < v62)) {
								v319 = v15.wrapping_add((((11u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v321 = (((v16.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v323 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v319, ((v321 as u16)), v114);
								v324 = v323;
								v327 = v324;
								break 'b85;
							} else {
								v327 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b88: {
							if ((12u32 < v62)) {
								v333 = v15.wrapping_add((((12u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v335 = (((v16.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v337 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v333, ((v335 as u16)), v114);
								v338 = v337;
								v341 = v338;
								break 'b88;
							} else {
								v341 = splat(0u32 as u32);
								break 'b88;
							}
						}
						'b91: {
							if ((13u32 < v62)) {
								v347 = v15.wrapping_add((((13u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v349 = (((v16.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v351 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v347, ((v349 as u16)), v114);
								v352 = v351;
								v355 = v352;
								break 'b91;
							} else {
								v355 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b94: {
							if ((14u32 < v62)) {
								v361 = v15.wrapping_add((((14u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v363 = (((v16.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v365 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v361, ((v363 as u16)), v114);
								v366 = v365;
								v369 = v366;
								break 'b94;
							} else {
								v369 = splat(0u32 as u32);
								break 'b94;
							}
						}
						'b97: {
							if ((15u32 < v62)) {
								v375 = v15.wrapping_add((((15u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v377 = (((v16.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v379 = i701a6fdf991dc019(cx, fp.wrapping_add(24576), v118, v375, ((v377 as u16)), v114);
								v380 = v379;
								v383 = v380;
								break 'b97;
							} else {
								v383 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v385 = orr_r(v285, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v299.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v387 = orr_r(v313, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v327.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v389 = orr_r(v341, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v355.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v391 = orr_r(v369, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v383.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						(v132, v133, v134, v135, v136, v137, v138, v139) = (v262, v264, v266, v268, v385, v387, v389, v391);
						break 'b17;
					} else {
						(v132, v133, v134, v135, v136, v137, v138, v139) = (v262, v264, v266, v268, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v132, v133, v134, v135, v136, v137, v138, v139) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b17;
				}
			}
			v140 = add_r(v112, splat(1u32 as u32));
			v144 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v140.0[r], v118.0[r]); r += 1; } R(_o) };
			v148 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v112.0[r], v118.0[r]); r += 1; } R(_o) };
			v149 = add_r(v148, v108);
			(v393, v394, v395, v396, v397) = (v118, v149, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v398 = any(&v393);
				if v398 {
					v401 = clt_r(v394, v144);
					v402 = and_r(v393, v401);
					v403 = any(&v402);
					if v403 {
						v407 = mul64(cat_w(v394, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v409 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v394.0[r], v402.0[r]); r += 1; } R(_o) };
						v410 = v409;
						(v413, v414, v415) = (v402, 0u32, v410);
						'l32: loop {
							'b40: {
								v416 = any(&v413);
								if v416 {
									'b42: {
										v430 = (v414 < v64);
										if v430 {
											v435 = bsl_r(v413, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v415.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v430 { u32::MAX } else { 0 }));
											v438 = v435;
											break 'b42;
										} else {
											v438 = splat(if v430 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									v439 = v438;
									v440 = and_r(v413, v439);
									v441 = any(&v440);
									if v441 {
										'b57: {
											v445 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v415.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v449 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v445.0[r], v440.0[r]); r += 1; } R(_o) };
											v450 = add_r(v445, splat(1u32 as u32));
											v454 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v450.0[r], v440.0[r]); r += 1; } R(_o) };
											v455 = and_r(v449, splat(65535u32 as u32));
											v456 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v449.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											if v121 {
												v459 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v455.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v463 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v459, splat(0u32 as u32)), splat(1))), v132);
												v468 = orr_r(v463, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v459, splat(1u32 as u32)), splat(1))), v133));
												v473 = orr_r(v468, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v459, splat(2u32 as u32)), splat(1))), v134));
												v478 = orr_r(v473, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v459, splat(3u32 as u32)), splat(1))), v135));
												v482 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v478.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v455, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v485 = v482;
												break 'b57;
											} else {
												if v122 {
													v503 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v455.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v507 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v503, splat(0u32 as u32)), splat(1))), v132);
													v512 = orr_r(v507, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v503, splat(1u32 as u32)), splat(1))), v133));
													v517 = orr_r(v512, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v503, splat(2u32 as u32)), splat(1))), v134));
													v522 = orr_r(v517, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v503, splat(3u32 as u32)), splat(1))), v135));
													v527 = orr_r(v522, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v503, splat(4u32 as u32)), splat(1))), v136));
													v532 = orr_r(v527, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v503, splat(5u32 as u32)), splat(1))), v137));
													v537 = orr_r(v532, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v503, splat(6u32 as u32)), splat(1))), v138));
													v542 = orr_r(v537, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v503, splat(7u32 as u32)), splat(1))), v139));
													v546 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v542.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v455, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
													v485 = v546;
													break 'b57;
												} else {
													v551 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v455, splat(v68 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v555 = ifca963d18bbb8363(cx, fp.wrapping_add(24576), v440, v551, and_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v449.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)), v114);
													v556 = v555;
													v485 = v556;
													break 'b57;
												}
											}
										}
										'b65: {
											v486 = ceq_r(v456, splat(1u32 as u32));
											v487 = clt_r(v485, v454);
											v488 = and_r(v486, splat(1));
											v490 = and_r(v488, and_r(v487, splat(1)));
											v491 = ceq_r(v456, splat(0u32 as u32));
											v492 = ceq_r(v485, v454);
											v493 = and_r(v491, splat(1));
											v497 = cne_r(orr_r(v490, and_r(v493, and_r(v492, splat(1)))), R([vdupq_n_u32(0); 2]));
											v499 = ceq_r(v456, splat(2u32 as u32));
											v500 = and_r(v440, v499);
											v501 = any(&v500);
											if v501 {
												v561 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v454, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v563 = and_r(v485, splat(0xffff));
												v564 = clt_r(v563, splat(512u32 as u32));
												v565 = v564;
												v566 = and_r(v500, v565);
												v571 = lda_u32(add64(v561, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v563.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v566);
												v577 = bsl_r(v500, and_r(v564, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v571.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v563, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v497);
												v580 = v577;
												break 'b65;
											} else {
												v580 = v497;
												break 'b65;
											}
										}
										v583 = add_r(v445, sub_r(splat(3u32 as u32), and_r(v580, splat(1))));
										v587 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v583.0[r], v440.0[r]); r += 1; } R(_o) };
										v590 = bsl_r(v440, v587, v415);
										if v441 {
											v592 = v414.wrapping_add(1u32);
											(v413, v414, v415) = (v440, v592, v590);
											continue 'l32;
										} else {
											v418 = v590;
											break 'b40;
										}
									} else {
										v418 = v415;
										break 'b40;
									}
								} else {
									v418 = v415;
									break 'b40;
								}
							}
							'b49: {
								v419 = v418;
								v421 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v419.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v422 = and_r(v402, v421);
								v423 = f32::from_bits(2143289344u32 as u32);
								v424 = bsl_r(v422, splat(v423.to_bits()), v396);
								v425 = bsl_r(v422, splat(v423.to_bits()), v397);
								v426 = orr_r(v395, v422);
								v427 = bic_r(v402, v426);
								v428 = any(&v427);
								if v428 {
									v597 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v419, splat((1i64 as i32) as u32)));
									v599 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v394.0[r], v427.0[r]); r += 1; } R(_o) };
									v600 = mul_r(splat(2u32 as u32), v597);
									v604 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v600.0[r], v427.0[r]); r += 1; } R(_o) };
									v605 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v599.0[r], v604.0[r], v425.0[r]); r += 1; } R(_o) };
									v606 = bsl_r(v427, v605, v425);
									v607 = add_r(v600, splat(1u32 as u32));
									v611 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v607.0[r], v427.0[r]); r += 1; } R(_o) };
									v612 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v599.0[r], v611.0[r], v424.0[r]); r += 1; } R(_o) };
									v613 = bsl_r(v427, v612, v424);
									(v616, v617) = (v613, v606);
									break 'b49;
								} else {
									(v616, v617) = (v424, v425);
									break 'b49;
								}
							}
							if v428 {
								v619 = add_r(v394, splat(v66 as u32));
								(v393, v394, v395, v396, v397) = (v427, v619, v426, v616, v617);
								continue 'l21;
							} else {
								(v125, v126) = (v617, v616);
								break 'b14;
							}
						}
					} else {
						(v125, v126) = (v397, v396);
						break 'b14;
					}
				} else {
					(v125, v126) = (v397, v396);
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
			v623 = mul_r(splat((2i64 as i32) as u32), v102);
			staf_u32(add64(splat64(v24 as u64), mul64(sx64(v623), splat64(4u64 as u64))), v125);
			staf_u32(add64(splat64(v24 as u64), mul64(sx64(add_r(v623, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v126);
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

/// `rowBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iaedef63f585f40f9(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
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
			v64 = { let w0 = words2(v56); let w1 = words2(splat(v25 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v61); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
			v66 = mul_r(({ let w0 = words2(v56); let w1 = words2(splat(v25 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v61); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }), splat(8u32 as u32));
			v69 = add64(splat64(v7 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v71 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u32, v66.0[r], v61.0[r]); r += 1; } R(_o) };
			v73 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u32, v66.0[r], v61.0[r]); r += 1; } R(_o) };
			v75 = clt_r(v64, v73);
			v76 = and_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v80 = mul_r(splat(32u32 as u32), v64);
				v81 = { let w0 = words2(v80); let w1 = words2(v71); let mut _o = [0u32; 8]; let mut _m = bits(&v76); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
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
								v108 = i81719a0d3affa618(cx, fp.wrapping_add(11264), v100, v69, v90);
								v110 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v107.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v111 = bic_r(v100, v110);
								v113 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v108.0[r], vreinterpretq_s32_u32(vandq_u32(v107.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
								v119 = bsl_r(v100, orr_r(v89, bsl_r(v111, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v108.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 2]), v107).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), v113)), v89);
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
			{ let v: R<2> = v84; for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v12 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v61.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(514, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib21905ff3d72ab55(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v19: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v523: R<2>;
	let mut v528: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v537: u32;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v557: R<2>;
	let mut v562: R<2>;
	let mut v542: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v573: u32;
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
	v134 = (st.add(528) as *const R<2>).read_unaligned();
	v135 = (st.add(560) as *const R<2>).read_unaligned();
	if ((v73 == 1u32)) {
		if v128 {
			v523 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v134, v523, v127); for r in 0..2 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v528 = add_r(v523, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v135, v528, v127); for r in 0..2 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v520 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v521 = any(&v520);
		if v521 {
			'b11: {
				if v521 {
					if ((0u32 < v73)) {
						(v537, v538, v539) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v542 = mul_r(splat(2u32 as u32), add_r(splat(v537.wrapping_mul(v110) as u32), v112));
							v546 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v542.0[r], v520.0[r]); r += 1; } R(_o) };
							v547 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfaddq_f32_bits(v538.0[r], v546.0[r]); r += 1; } R(_o) };
							v548 = add_r(v542, splat(1u32 as u32));
							v552 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v548.0[r], v520.0[r]); r += 1; } R(_o) };
							v553 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfaddq_f32_bits(v539.0[r], v552.0[r]); r += 1; } R(_o) };
							if v521 {
								v573 = v537.wrapping_add(1u32);
								if v521 {
									if ((v573 < v73)) {
										(v537, v538, v539) = (v573, v547, v553);
										continue 'l12;
									} else {
										(v555, v556) = (v547, v553);
										break 'b11;
									}
								} else {
									(v555, v556) = (v547, v553);
									break 'b11;
								}
							} else {
								(v555, v556) = (v547, v553);
								break 'b11;
							}
						}
					} else {
						(v555, v556) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v555, v556) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v557 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v555, v557, v520); for r in 0..2 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v562 = add_r(v557, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v556, v562, v520); for r in 0..2 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `rootWeightsBatchKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iba003dee86af3828(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ic4e3fc66b026268e(cx, k, st),
		1 => i5f2d02e7772d7614(cx, k, st),
		_ => 4294967295,
	}
}

/// `countFlatTreesBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibb7720acd7441292(cx: Cx, k: R<2>) {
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

