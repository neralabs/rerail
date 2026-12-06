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
pub(super) unsafe fn i01ab863b669b371c(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v624: R<1>;
	let mut v399: bool;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v408: R<2>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: u32;
	let mut v416: R<1>;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v417: bool;
	let mut v431: bool;
	let mut v419: R<1>;
	let mut v197: u64;
	let mut v199: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v436: R<1>;
	let mut v439: R<1>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: f32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v446: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v464: R<1>;
	let mut v469: R<1>;
	let mut v474: R<1>;
	let mut v479: R<1>;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v620: R<1>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v504: R<1>;
	let mut v508: R<1>;
	let mut v513: R<1>;
	let mut v518: R<1>;
	let mut v523: R<1>;
	let mut v528: R<1>;
	let mut v533: R<1>;
	let mut v538: R<1>;
	let mut v543: R<1>;
	let mut v547: R<1>;
	let mut v552: R<2>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v562: R<2>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v572: R<1>;
	let mut v578: R<1>;
	let mut v581: R<1>;
	let mut v239: u64;
	let mut v241: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v584: R<1>;
	let mut v588: R<1>;
	let mut v591: R<1>;
	let mut v593: u32;
	let mut v253: u64;
	let mut v255: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v278: u64;
	let mut v280: u32;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v292: u64;
	let mut v294: u32;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v306: u64;
	let mut v308: u32;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v314: R<1>;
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
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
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
							v159 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v155, ((v157 as u16)), v114);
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
							v173 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v169, ((v171 as u16)), v114);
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
							v187 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v183, ((v185 as u16)), v114);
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
							v201 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v197, ((v199 as u16)), v114);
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
							v215 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v211, ((v213 as u16)), v114);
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
							v229 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v225, ((v227 as u16)), v114);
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
							v243 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v239, ((v241 as u16)), v114);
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
							v257 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v253, ((v255 as u16)), v114);
							v258 = v257;
							v261 = v258;
							break 'b71;
						} else {
							v261 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v263 = orr_r(v163, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v265 = orr_r(v191, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v205.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v267 = orr_r(v219, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v233.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v269 = orr_r(v247, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					if ((!v122)) {
						'b76: {
							if ((8u32 < v62)) {
								v278 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v280 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v282 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v278, ((v280 as u16)), v114);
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
								v296 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v292, ((v294 as u16)), v114);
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
								v310 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v306, ((v308 as u16)), v114);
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
								v324 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v320, ((v322 as u16)), v114);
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
								v338 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v334, ((v336 as u16)), v114);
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
								v352 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v348, ((v350 as u16)), v114);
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
								v366 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v362, ((v364 as u16)), v114);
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
								v380 = i0a688b5862f988e2(cx, fp.wrapping_add(24576), v119, v376, ((v378 as u16)), v114);
								v381 = v380;
								v384 = v381;
								break 'b97;
							} else {
								v384 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v386 = orr_r(v286, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v300.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v388 = orr_r(v314, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v328.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v390 = orr_r(v342, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v392 = orr_r(v370, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v384.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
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
			v145 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v141.0[r], v119.0[r])));
			v149 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v112.0[r], v119.0[r])));
			v150 = add_r(v149, v108);
			(v394, v395, v396, v397, v398) = (v119, v150, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v399 = any(&v394);
				if v399 {
					v402 = clt_r(v395, v145);
					v403 = and_r(v394, v402);
					v404 = any(&v403);
					if v404 {
						v408 = mul64(cat_w(v395, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v410 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v395.0[r], v403.0[r])));
						v411 = v410;
						(v414, v415, v416) = (v403, 0u32, v411);
						'l32: loop {
							'b40: {
								v417 = any(&v414);
								if v417 {
									'b42: {
										v431 = (v415 < v64);
										if v431 {
											v436 = bsl_r(v414, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v416.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v431 { u32::MAX } else { 0 }));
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
											v446 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v416.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32)))));
											v450 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v446.0[r], v441.0[r])));
											v451 = add_r(v446, splat(1u32 as u32));
											v455 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v451.0[r], v441.0[r])));
											v456 = and_r(v450, splat(65535u32 as u32));
											v457 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v450.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v122 {
												v460 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v456.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v464 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v460, splat(0u32 as u32)), splat(1))), v133);
												v469 = orr_r(v464, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v460, splat(1u32 as u32)), splat(1))), v134));
												v474 = orr_r(v469, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v460, splat(2u32 as u32)), splat(1))), v135));
												v479 = orr_r(v474, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v460, splat(3u32 as u32)), splat(1))), v136));
												v483 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v479.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v456, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v486 = v483;
												break 'b57;
											} else {
												if v123 {
													v504 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v456.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v508 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(0u32 as u32)), splat(1))), v133);
													v513 = orr_r(v508, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(1u32 as u32)), splat(1))), v134));
													v518 = orr_r(v513, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(2u32 as u32)), splat(1))), v135));
													v523 = orr_r(v518, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(3u32 as u32)), splat(1))), v136));
													v528 = orr_r(v523, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(4u32 as u32)), splat(1))), v137));
													v533 = orr_r(v528, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(5u32 as u32)), splat(1))), v138));
													v538 = orr_r(v533, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(6u32 as u32)), splat(1))), v139));
													v543 = orr_r(v538, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v504, splat(7u32 as u32)), splat(1))), v140));
													v547 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v543.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v456, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v486 = v547;
													break 'b57;
												} else {
													v552 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v456, splat(v68 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v556 = iffe0b0e71ee6c51d(cx, fp.wrapping_add(24576), v441, v552, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v450.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v114);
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
											v498 = cne_r(orr_r(v491, and_r(v494, and_r(v493, splat(1)))), R([vdupq_n_u32(0); 1]));
											v500 = ceq_r(v457, splat(2u32 as u32));
											v501 = and_r(v441, v500);
											v502 = any(&v501);
											if v502 {
												v562 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v455, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v564 = and_r(v486, splat(0xffff));
												v565 = clt_r(v564, splat(512u32 as u32));
												v566 = v565;
												v567 = and_r(v501, v566);
												v572 = lda_u32(add64(v562, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v564.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v567);
												v578 = bsl_r(v501, and_r(v565, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v572.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v564, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v498);
												v581 = v578;
												break 'b65;
											} else {
												v581 = v498;
												break 'b65;
											}
										}
										v584 = add_r(v446, sub_r(splat(3u32 as u32), and_r(v581, splat(1))));
										v588 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v584.0[r], v441.0[r])));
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
								v422 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v420.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v423 = and_r(v403, v422);
								v424 = f32::from_bits(2143289344u32 as u32);
								v425 = bsl_r(v423, splat(v424.to_bits()), v397);
								v426 = bsl_r(v423, splat(v424.to_bits()), v398);
								v427 = orr_r(v396, v423);
								v428 = bic_r(v403, v427);
								v429 = any(&v428);
								if v429 {
									v598 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v420, splat((1i64 as i32) as u32)));
									v600 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v395.0[r], v428.0[r])));
									v601 = mul_r(splat(2u32 as u32), v598);
									v605 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v601.0[r], v428.0[r])));
									v606 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v600.0[r], v605.0[r], v426.0[r])));
									v607 = bsl_r(v428, v606, v426);
									v608 = add_r(v601, splat(1u32 as u32));
									v612 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v608.0[r], v428.0[r])));
									v613 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v600.0[r], v612.0[r], v425.0[r])));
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

/// `initBatchTreesKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i071d4e01cab9be08(cx: Cx) {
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
	let mut v91: bool;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v266: u32;
	let mut v268: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v97: R<1>;
	let mut v188: u32;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v110: u32;
	let mut v200: u32;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v219: R<2>;
	let mut v217: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v244: u64;
	let mut v141: R<2>;
	let mut v139: u64;
	let mut v248: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: u64;
	let mut v259: u64;
	let mut v171: u64;
	let mut v182: u64;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v76 = fla((fp as u64).wrapping_add(14848), 12);
		zrob((fp as u64).wrapping_add(14848), &v1, 12);
		zro(at((fp as u64).wrapping_add(14848), iota(0), 12), &v1, 8);
		{ let i = words1(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v80 = fla((fp as u64).wrapping_add(14852), 12);
		{ let i = words1(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14852)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
		v82 = fla((fp as u64).wrapping_add(14856), 12);
		{ let i = words1(iota(0)); stjf_u32(splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(14856)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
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
					cpy(at(0u64.wrapping_add((v5 as u64)), v97, 12), at((fp as u64).wrapping_add(14848), iota(0), 12), &v90, 12);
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v106.0[r]); } }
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v122 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v119.0[r]); } }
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
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 15] as *const u8, (v145 as u64) as *mut u8, 12); }
				v148 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v141); core::ptr::copy(f[first(&v131) & 15] as *const u8, (v148 as u64) as *mut u8, 12); }
				(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				v153 = fla((fp as u64).wrapping_add(16128), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v155 = fla((fp as u64).wrapping_add(16132), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v157 = fla((fp as u64).wrapping_add(16136), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v159 = fla((fp as u64).wrapping_add(16140), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v161 = fla((fp as u64).wrapping_add(16144), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v163 = fla((fp as u64).wrapping_add(16148), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v165 = fla((fp as u64).wrapping_add(16152), 28);
				{ let i = words1(iota(0)); stj_u32(v131, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v167 = v10.wrapping_add(v85);
				{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v131) & 15] as *const u8, (v167 as u64) as *mut u8, 28); }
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
				cpy(at(0u64.wrapping_add((v5 as u64)), v268, 12), at((fp as u64).wrapping_add(14848), iota(0), 12), &v1, 12);
				v275 = clt_r(v71, splat(v34.wrapping_mul(v36) as u32));
				v276 = any(&v275);
				if v276 {
					v188 = v266.wrapping_mul(v36);
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v188 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v275.0[r]); } }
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
					{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v200 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v197.0[r]); } }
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
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 15] as *const u8, (v222 as u64) as *mut u8, 12); }
				v225 = v11.wrapping_add(v84.wrapping_mul(12u64));
				{ let f = l64(v219); core::ptr::copy(f[first(&v209) & 15] as *const u8, (v225 as u64) as *mut u8, 12); }
				(((v9.wrapping_add(v84.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = fla((fp as u64).wrapping_add(16128), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v232 = fla((fp as u64).wrapping_add(16132), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16132)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v234 = fla((fp as u64).wrapping_add(16136), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16136)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v236 = fla((fp as u64).wrapping_add(16140), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16140)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v238 = fla((fp as u64).wrapping_add(16144), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(16144)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v240 = fla((fp as u64).wrapping_add(16148), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16148)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v242 = fla((fp as u64).wrapping_add(16152), 28);
				{ let i = words1(iota(0)); stj_u32(v209, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(16152)).wrapping_add(i[j] as u64 * 28)) as *mut u8); }
				v244 = v10.wrapping_add(v85);
				{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v209) & 15] as *const u8, (v244 as u64) as *mut u8, 28); }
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

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a688b5862f988e2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u16, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u16;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: i32;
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
		v13 = mul_r(splat(((a1 as u32)) as u32), a2);
		v14 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-5))));
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = (a1 as i32);
		v22 = { let w0 = words1(splat(v17 as u32)); let w1 = words1(and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(splat(v17 as u32), v23), splat(0xffff));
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

/// `numericBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b9e98f833494d16(cx: Cx) {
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
		{ let v: R<1> = v70; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v52.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `bestSplitAndAssignBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bd364976936251f(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v8: R<1>;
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
	let mut v31: u32;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v106: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v96: u32;
	let mut v101: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v122: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: bool;
	let mut v146: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v147: u16;
	let mut v148: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: u16;
	let mut v160: u16;
	let mut v161: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v194: u32;
	let mut v197: u64;
	let mut v198: i32;
	let mut v199: bool;
	let mut v206: R<1>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v219: u64;
	let mut v222: u16;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: u32;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v228: i32;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v581: u32;
	let mut v262: R<1>;
	let mut v260: R<1>;
	let mut v254: bool;
	let mut v587: u32;
	let mut v263: f32;
	let mut v264: i16;
	let mut v265: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v531: u32;
	let mut v589: u32;
	let mut v592: u32;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: u32;
	let mut v536: u32;
	let mut v537: u32;
	let mut v541: R<1>;
	let mut v599: u32;
	let mut v597: u32;
	let mut v593: u32;
	let mut v322: u32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v571: u16;
	let mut v600: u32;
	let mut v602: bool;
	let mut v293: u32;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v363: bool;
	let mut v552: R<2>;
	let mut v555: u32;
	let mut v556: R<1>;
	let mut v549: u32;
	let mut v610: bool;
	let mut v605: u32;
	let mut v607: u32;
	let mut v608: bool;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v563: bool;
	let mut v611: bool;
	let mut v328: u32;
	let mut v346: R<2>;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v385: R<1>;
	let mut v623: u64;
	let mut v406: R<1>;
	let mut v387: R<1>;
	let mut v388: u32;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v458: R<2>;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v478: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v634: u32;
	let mut v396: u32;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v428: R<1>;
	let mut v431: R<2>;
	let mut v432: R<1>;
	let mut v435: R<2>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v637: i16;
	let mut v638: u32;
	let mut v639: u32;
	let mut v656: u32;
	let mut v657: u32;
	let mut v413: u32;
	let mut v438: u32;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v641: i32;
	let mut v646: R<1>;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v658: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v941: u64;
	let mut v440: u64;
	let mut v441: R<2>;
	let mut v443: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v887: bool;
	let mut v947: u32;
	let mut v945: u32;
	let mut v448: u32;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v689: R<2>;
	let mut v691: R<1>;
	let mut v692: R<2>;
	let mut v695: R<2>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<2>;
	let mut v707: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<2>;
	let mut v717: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v669: u32;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: u32;
	let mut v674: u32;
	let mut v675: u32;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v762: u32;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v769: R<2>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v775: R<1>;
	let mut v776: R<2>;
	let mut v777: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v901: R<1>;
	let mut v902: R<2>;
	let mut v890: u32;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v958: R<1>;
	let mut v960: R<1>;
	let mut v962: R<1>;
	let mut v964: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v743: bool;
	let mut v794: R<2>;
	let mut v789: u32;
	let mut v790: u32;
	let mut v791: bool;
	let mut v910: R<1>;
	let mut v915: bool;
	let mut v746: R<1>;
	let mut v748: R<1>;
	let mut v749: R<2>;
	let mut v750: R<1>;
	let mut v751: R<2>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v803: bool;
	let mut v875: i16;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: bool;
	let mut v806: R<2>;
	let mut v923: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v930: R<1>;
	let mut v818: R<2>;
	let mut v823: bool;
	let mut v831: R<1>;
	let mut v834: R<2>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: u32;
	let mut v840: R<1>;
	let mut v843: R<1>;
	let mut v848: R<2>;
	let mut v849: R<1>;
	let mut v852: R<2>;
	let mut v857: R<2>;
	let mut v859: R<1>;
	let mut v862: R<2>;
	let mut v863: R<1>;
	let mut v867: R<1>;
	'b5: {
		v8 = k;
		v9 = (*cx.argv.add(0) as u64);
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u32).read_unaligned();
		v38 = R([vdupq_n_u32(0); 1]);
		v39 = (cx.tg as u64).wrapping_add(32);
		v61 = (((v9 as u64)) as *const u32).read_unaligned();
		v63 = (((v9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v9.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v9.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v9.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v9.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v75 = (((v9.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v30 != 0)) {
			v78 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v82 = (((v30.wrapping_add((((v31 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v78 >= v82)) {
				return;
			} else {
				v87 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v92 = (((v30.wrapping_add((((v31.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v87 >= v92)) {
					return;
				} else {
					v96 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v101 = (((v30.wrapping_add((((v31.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v96 >= v101)) {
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
	v106 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v107 = iota(cx.lid0);
	v108 = and_r(v107, splat(0xffff));
	if ((v106 >= v61)) {
		return;
	} else {
		'b16: {
			v112 = (v106 as u64);
			v113 = v112.wrapping_mul(28u64);
			v114 = v10.wrapping_add(v113);
			v115 = v13.wrapping_add(v113);
			v116 = (((v115 as u64)) as *const u32).read_unaligned();
			v118 = (((v116 as u16)) as u32);
			if ((v118 != 0u32)) {
				v122 = (((v115.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v122 != 0u32)) {
					v128 = ceq_r(v108, splat(0u32 as u32));
					v129 = and_r(v8, v128);
					v130 = any(&v129);
					if v130 {
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b21: {
			v133 = (v118 == 0u32);
			if v133 {
				v146 = 1u32;
				break 'b21;
			} else {
				v142 = (((v115.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v144 = (((v142 as u16)) as u32);
				v146 = v144;
				break 'b21;
			}
		}
		v147 = (v146 as u16);
		v148 = (v147 as u32);
		if ((v148 == 0u32)) {
			v153 = ceq_r(v108, splat(0u32 as u32));
			v154 = and_r(v8, v153);
			v155 = any(&v154);
			if v155 {
				(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v158 = (((v114.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v160 = (((v114.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v161 = v106.wrapping_mul(v71);
				v165 = v14.wrapping_add((((v161.wrapping_mul(v67) as u64)).wrapping_mul(32u64)));
				v166 = (v161 as u64);
				v168 = v16.wrapping_add(v166.wrapping_mul(4u64));
				v170 = v21.wrapping_add(v166.wrapping_mul(8u64));
				v171 = v22.wrapping_add(v166);
				v175 = v23.wrapping_add((((v106.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v176 = v166.wrapping_mul(2u64);
				v177 = v24.wrapping_add(v176);
				v178 = v25.wrapping_add(v176);
				v179 = v108;
				v181 = ceq_r(v179, splat(0u32 as u32));
				v182 = and_r(v8, v181);
				v183 = any(&v182);
				if v183 {
					'b31: {
						if v133 {
							(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v206 = { let b = bits(&v182); let x = (v148 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					(((v39.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words1(v206)[last(&v182)] as u32));
					v209 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v182, 8);
					{ let i = words1(iota(0)); stj_u32(v182, v206, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v212 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words1(iota(0)); stj_u32(v182, splat(v148 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v219 = v20.wrapping_add((((v63.wrapping_add(v106).wrapping_mul(v65).wrapping_add(v118) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v182) & 15] as *const u8, (v219 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v194 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v197 = v17.wrapping_add((((v194 as u64)).wrapping_mul(40u64)));
				v198 = (v147 as i32);
				v199 = ((0i64 as i32) < v198);
				if v199 {
					(v222, v223, v224, v225, v226, v227) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v228 = (v222 as i32);
							v231 = and_r(add_r(splat(v228 as u32), v108), splat(0xffff));
							v232 = v231;
							v234 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v232.0[r]), vreinterpretq_s32_u32(splat(v198 as u32).0[r]))));
							v235 = and_r(v8, v234);
							v236 = any(&v235);
							if v236 {
								'b45: {
									if v133 {
										v262 = splat(1u32 as u32);
										break 'b45;
									} else {
										v260 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v168 as u64))) as *const u32, v231.0[r], v235.0[r])));
										v262 = v260;
										break 'b45;
									}
								}
								'b61: {
									v263 = f32::from_bits(2139095040u32 as u32);
									v264 = ((-1i64 as i32) as i16);
									v265 = fla((fp as u64).wrapping_add(31232), 12);
									zrob((fp as u64).wrapping_add(31232), &v235, 12);
									zro(at((fp as u64).wrapping_add(31232), iota(0), 12), &v235, 8);
									{ let i = words1(iota(0)); stj_u32(v235, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v269 = fla((fp as u64).wrapping_add(31236), 12);
									{ let i = words1(iota(0)); stj_u32(v235, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31236)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v271 = fla((fp as u64).wrapping_add(31240), 12);
									{ let i = words1(iota(0)); stj_u32(v235, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31240)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v273 = fla((fp as u64).wrapping_add(31744), 12);
									zrob((fp as u64).wrapping_add(31744), &v235, 12);
									zro(at((fp as u64).wrapping_add(31744), iota(0), 12), &v235, 8);
									{ let i = words1(iota(0)); stj_u32(v235, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31744)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v277 = fla((fp as u64).wrapping_add(31748), 12);
									{ let i = words1(iota(0)); stj_u32(v235, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31748)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v279 = fla((fp as u64).wrapping_add(31752), 12);
									{ let i = words1(iota(0)); stj_u32(v235, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31752)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v282 = cne_r(v262, splat(0u32 as u32));
									v283 = and_r(v235, v282);
									v284 = any(&v283);
									if v284 {
										'b69: {
											if v284 {
												v322 = (v158 as u32);
												if ((0u32 < v322)) {
													(v293, v294, v295) = (0u32, splat(v263.to_bits()), splat((-1i64 as i32) as u32));
													'l79: loop {
														v300 = add64(splat64(v165 as u64), mul64(sx64(mul_r(v232, splat(((v158 as i32)) as u32))), splat64(32u64 as u64)));
														v303 = add64(v300, splat64((((v293 as u64)).wrapping_mul(32u64)) as u64));
														v305 = lda_i16(add64(v303, splat64(6u64 as u64)), v283);
														v308 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v305.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v309 = and_r(v283, v308);
														v310 = bic_r(v283, v309);
														v311 = lda_u32(v303, v310);
														v313 = ({ let w0 = words1(v311); let w1 = words1(v294); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v314 = and_r(v310, v313);
														v315 = bsl_r(v314, v311, v294);
														v317 = bsl_r(v314, splat(((v293 as i32)) as u32), v295);
														if v284 {
															v328 = v293.wrapping_add(1u32);
															if v284 {
																if ((v328 < v322)) {
																	(v293, v294, v295) = (v328, v315, v317);
																	continue 'l79;
																} else {
																	(v319, v320) = (v317, v315);
																	break 'b69;
																}
															} else {
																(v319, v320) = (v317, v315);
																break 'b69;
															}
														} else {
															(v319, v320) = (v317, v315);
															break 'b69;
														}
													}
												} else {
													(v319, v320) = (splat((-1i64 as i32) as u32), splat(v263.to_bits()));
													break 'b69;
												}
											} else {
												(v319, v320) = (splat((-1i64 as i32) as u32), splat(v263.to_bits()));
												break 'b69;
											}
										}
										if v284 {
											v337 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v319.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v338 = and_r(v283, v337);
											v339 = any(&v338);
											if v339 {
												v346 = add64(splat64(v165 as u64), mul64(sx64(mul_r(v232, splat(((v158 as i32)) as u32))), splat64(32u64 as u64)));
												v350 = add64(v346, mul64(cat_w(v319, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
												v352 = lda_i16(add64(v350, splat64(4u64 as u64)), v338);
												v353 = bsl_r(v338, v352, splat(v264 as i32 as u32));
												v355 = lda_i16(add64(v350, splat64(6u64 as u64)), v338);
												v356 = bsl_r(v338, v355, splat(v264 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(31232), iota(0), 12), l64(add64(v350, splat64(8u64 as u64))), &v338, 12);
												cpy(at((fp as u64).wrapping_add(31744), iota(0), 12), l64(add64(v350, splat64(20u64 as u64))), &v338, 12);
												(v288, v289, v290, v291) = (v319, v353, v320, v356);
												break 'b61;
											} else {
												(v288, v289, v290, v291) = (v319, splat(v264 as i32 as u32), v320, splat(v264 as i32 as u32));
												break 'b61;
											}
										} else {
											(v288, v289, v290, v291) = (v319, splat(v264 as i32 as u32), v320, splat(v264 as i32 as u32));
											break 'b61;
										}
									} else {
										(v288, v289, v290, v291) = (splat((-1i64 as i32) as u32), splat(v264 as i32 as u32), splat(v263.to_bits()), splat(v264 as i32 as u32));
										break 'b61;
									}
								}
								if v236 {
									'b92: {
										v363 = (v75 != 0u32);
										if v363 {
											v367 = bsl_r(v235, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v288.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v363 { u32::MAX } else { 0 }));
											v370 = v367;
											break 'b92;
										} else {
											v370 = splat(if v363 { u32::MAX } else { 0 });
											break 'b92;
										}
									}
									'b109: {
										v371 = v370;
										v372 = and_r(v235, v371);
										v376 = lda_u32(add64(splat64(v12 as u64), mul64(sx64(v289), splat64(4u64 as u64))), v372);
										v379 = and_r(v370, ceq_r(v376, splat(2u32 as u32)));
										v380 = and_r(v235, v379);
										v381 = any(&v380);
										if v381 {
											'b113: {
												if v381 {
													if ((0u32 < v69)) {
														(v387, v388, v389, v390) = (v380, 0u32, splat(0u32 as u32), v38);
														'l118: loop {
															v396 = (((base_on(&v387, (v11.wrapping_add((((v106.wrapping_mul(v69).wrapping_add(v388) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v399 = ceq_r(splat(v396 as u32), v288);
															v400 = and_r(v387, v399);
															v401 = bsl_r(v400, splat(v388 as u32), v389);
															v402 = orr_r(v390, v400);
															v403 = bic_r(v387, v402);
															v404 = any(&v403);
															if v404 {
																v413 = v388.wrapping_add(1u32);
																if v404 {
																	if ((v413 < v69)) {
																		(v387, v388, v389, v390) = (v403, v413, v401, v402);
																		continue 'l118;
																	} else {
																		v406 = v401;
																		break 'b113;
																	}
																} else {
																	v406 = v401;
																	break 'b113;
																}
															} else {
																v406 = v401;
																break 'b113;
															}
														}
													} else {
														v406 = splat(0u32 as u32);
														break 'b113;
													}
												} else {
													v406 = splat(0u32 as u32);
													break 'b113;
												}
											}
											if v381 {
												v422 = { let b = bits(&v380); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v423 = bsl_r(v380, v422, splat(4294967295u32 as u32));
												v428 = mul_r(add_r(mul_r(add_r(splat(v161 as u32), v231), splat(v69 as u32)), v406), splat(16u32 as u32));
												v431 = add64(splat64(v15 as u64), mul64(cat_w(v428, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v432 = mul_r(v423, splat(16u32 as u32));
												v435 = add64(splat64(v18 as u64), mul64(cat_w(v432, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												if v381 {
													v438 = 0u32;
													'l138: loop {
														v440 = ((v438 as u64)).wrapping_mul(4u64);
														v441 = add64(v435, splat64(v440 as u64));
														v443 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v15 as u64)).wrapping_add((v440 as u64))) as *const u32, v428.0[r], v380.0[r])));
														{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v443, v432, v380); for r in 0..1 { scatter_u32((0u64.wrapping_add((v18 as u64)).wrapping_add((v440 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
														if v381 {
															v448 = v438.wrapping_add(1u32);
															if v381 {
																if ((v448 < 16u32)) {
																	v438 = v448;
																	continue 'l138;
																} else {
																	v385 = v423;
																	break 'b109;
																}
															} else {
																v385 = v423;
																break 'b109;
															}
														} else {
															v385 = v423;
															break 'b109;
														}
													}
												} else {
													v385 = v423;
													break 'b109;
												}
											} else {
												v385 = splat(4294967295u32 as u32);
												break 'b109;
											}
										} else {
											v385 = splat(4294967295u32 as u32);
											break 'b109;
										}
									}
									if v236 {
										v458 = add64(splat64(v197 as u64), mul64(cat_w(v231, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
										{ let i = words1(v231); stj_u32(v235, v290, |j| ((0u64.wrapping_add((v197 as u64))).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v231); stj_u16(v235, v289, |j| ((0u64.wrapping_add((v197 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v231); stj_u16(v235, v291, |j| ((0u64.wrapping_add((v197 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										cpy(at(0u64.wrapping_add((v197 as u64)).wrapping_add(8u64), v231, 40), at((fp as u64).wrapping_add(31232), iota(0), 12), &v235, 12);
										cpy(at(0u64.wrapping_add((v197 as u64)).wrapping_add(20u64), v231, 40), at((fp as u64).wrapping_add(31744), iota(0), 12), &v235, 12);
										{ let i = words1(v231); stj_u32(v235, v262, |j| ((0u64.wrapping_add((v197 as u64)).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words1(v231); stj_u32(v235, v385, |j| ((0u64.wrapping_add((v197 as u64)).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										v472 = fla((fp as u64).wrapping_add(34048), 4);
										zrob((fp as u64).wrapping_add(34048), &v235, 4);
										{ let i = words1(iota(0)); stj_u16(v235, splat(v264 as i32 as u32), |j| (((fp as u64).wrapping_add(34048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v475 = fla((fp as u64).wrapping_add(34050), 4);
										{ let i = words1(iota(0)); stj_u16(v235, splat(v264 as i32 as u32), |j| (((fp as u64).wrapping_add(34050)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v478 = add_r(splat(v194 as u32), v231);
										cpy(at(0u64.wrapping_add((v19 as u64)), v478, 4), at((fp as u64).wrapping_add(34048), iota(0), 4), &v235, 4);
										v484 = ceq_r(v289, splat((-1i64 as i32) as u32));
										v485 = v484;
										v486 = bic_r(v235, v485);
										v487 = ld_u32(((fp as u64).wrapping_add(31232)) as *const u8, iota(0), 12);
										v488 = ceq_r(v487, splat((0i64 as i32) as u32));
										v489 = v488;
										v490 = bic_r(v486, v489);
										v491 = ld_u32(((fp as u64).wrapping_add(31236)) as *const u8, iota(0), 12);
										v493 = orr_r(v488, ceq_r(v491, splat((0i64 as i32) as u32)));
										v494 = v493;
										v495 = and_r(v486, v494);
										v496 = ld_u32(((fp as u64).wrapping_add(31744)) as *const u8, iota(0), 12);
										v497 = ceq_r(v496, splat((0i64 as i32) as u32));
										v498 = v497;
										v499 = bic_r(v495, v498);
										v500 = ld_u32(((fp as u64).wrapping_add(31748)) as *const u8, iota(0), 12);
										v504 = orr_r(v484, and_r(v493, orr_r(v497, ceq_r(v500, splat((0i64 as i32) as u32)))));
										v505 = bsl_r(v235, v504, splat(if false { u32::MAX } else { 0 }));
										if ((v228 == (0i64 as i32))) {
											v509 = bsl_r(v235, v262, v223);
											v510 = bsl_r(v235, v504, v224);
											v512 = ceq_r(v505, R([vdupq_n_u32(0); 1]));
											v513 = and_r(v235, v512);
											v514 = any(&v513);
											if v514 {
												v517 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v518 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v519 = { let w0 = words1(v517); let w1 = words1(v518); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v521 = bsl_r(v513, v519, v225);
												v522 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v523 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v525 = bsl_r(v513, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v522.0[r]), vreinterpretq_s32_u32(v523.0[r])))), v226);
												(v249, v250, v251, v252, v253) = (v505, v509, v510, v521, v525);
												break 'b42;
											} else {
												(v249, v250, v251, v252, v253) = (v505, v509, v510, v225, v226);
												break 'b42;
											}
										} else {
											(v249, v250, v251, v252, v253) = (v505, v223, v224, v225, v226);
											break 'b42;
										}
									} else {
										(v249, v250, v251, v252, v253) = (splat(if false { u32::MAX } else { 0 }), v223, v224, v225, v226);
										break 'b42;
									}
								} else {
									(v249, v250, v251, v252, v253) = (splat(if false { u32::MAX } else { 0 }), v223, v224, v225, v226);
									break 'b42;
								}
							} else {
								(v249, v250, v251, v252, v253) = (splat(if false { u32::MAX } else { 0 }), v223, v224, v225, v226);
								break 'b42;
							}
						}
						'b55: {
							v254 = any(&v8);
							if v254 {
								if ((v73 != 0u32)) {
									'b74: {
										v533 = v249;
										v534 = and_r(v8, v533);
										v535 = bits(&v534) as u32;
										v536 = (v535.count_ones() as u32);
										v537 = bits(&v534) as u32;
										v541 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v537 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v179.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										if v236 {
											'b84: {
												v544 = and_r(v235, v533);
												v545 = bic_r(v235, v533);
												v546 = any(&v544);
												if v546 {
													v552 = add64(splat64(v171 as u64), cat_w(v231, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v231); stj_u8(v544, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v555 = v227.wrapping_add(0u32);
													v556 = add_r(splat(v555 as u32), v541);
													{ let i = words1(v556); stj_u16(v544, v231, |j| ((0u64.wrapping_add((v29 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													break 'b84;
												} else {
													break 'b84;
												}
											}
											v563 = any(&v545);
											if v563 {
												{ let i = words1(v231); stj_u8(v545, splat(0u8 as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b74;
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									}
									v549 = v227.wrapping_add(v536);
									v531 = v549;
									break 'b55;
								} else {
									v531 = v227;
									break 'b55;
								}
							} else {
								v531 = v227;
								break 'b55;
							}
						}
						if v254 {
							v571 = (v228.wrapping_add((16i64 as i32)) as u16);
							if v254 {
								if ((((v571 as i32)) < v198)) {
									(v222, v223, v224, v225, v226, v227) = (v571, v250, v251, v252, v253, v531);
									continue 'l34;
								} else {
									(v238, v239, v240, v241, v242) = (v531, v251, v250, v252, v253);
									break 'b35;
								}
							} else {
								(v238, v239, v240, v241, v242) = (v531, v251, v250, v252, v253);
								break 'b35;
							}
						} else {
							(v238, v239, v240, v241, v242) = (v531, v251, v250, v252, v253);
							break 'b35;
						}
					}
				} else {
					(v238, v239, v240, v241, v242) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v73 == 0u32)) {
				return;
			} else {
				'b48: {
					v581 = v148.wrapping_sub(v238);
					if ((v581 == 0u32)) {
						v587 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v581 > v238)) {
								v589 = v581.wrapping_sub(v238);
								v592 = v589;
								break 'b58;
							} else {
								v592 = 0u32;
								break 'b58;
							}
						}
						v593 = v148.wrapping_add(v592);
						v587 = v593;
						break 'b48;
					}
				}
				'b66: {
					if v133 {
						v599 = 0u32;
						break 'b66;
					} else {
						v597 = (((v115.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v599 = v597;
						break 'b66;
					}
				}
				'b87: {
					v600 = v599.wrapping_add(v148);
					v602 = (v587 > ((v160 as u32)));
					if v602 {
						v610 = v602;
						break 'b87;
					} else {
						v605 = v600.wrapping_add(v587);
						v607 = (((v114.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v608 = (v605 > v607);
						v610 = v608;
						break 'b87;
					}
				}
				v611 = v610;
				if v611 {
					if v183 {
						(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b110: {
						if v183 {
							v623 = v175.wrapping_add(0u64);
							(((v175.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v623 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b110;
						} else {
							break 'b110;
						}
					}
					'b125: {
						if ((v581 > 0u32)) {
							'b133: {
								if v199 {
									(v637, v638, v639) = ((0i64 as i16), 0u32, 0u32);
									'l132: loop {
										'b150: {
											v641 = (((v637 as u16)) as i32);
											v646 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v641 as u32), v108), splat(0xffff)).0[r])))))), splat(0xffff));
											v647 = cat_w(v646, R([vdupq_n_u32(0); 1]));
											v649 = add64(splat64(v170 as u64), mul64(v647, splat64(8u64 as u64)));
											v650 = v646;
											v652 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v650.0[r]), vreinterpretq_s32_u32(splat(v198 as u32).0[r]))));
											v653 = and_r(v8, v652);
											v654 = any(&v653);
											if v654 {
												if ((v641 == (0i64 as i32))) {
													'b169: {
														v682 = bsl_r(v653, v239, splat(if true { u32::MAX } else { 0 }));
														v683 = v682;
														v684 = and_r(v653, v683);
														v685 = bic_r(v653, v683);
														v686 = any(&v684);
														if v686 {
															{ let i = words1(v646); stj_u32(v684, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v646); stj_u32(v684, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b169;
														} else {
															break 'b169;
														}
													}
													v734 = bsl_r(v685, v240, splat((0i64 as i32) as u32));
													v735 = bsl_r(v685, v241, splat(0u32 as u32));
													v736 = bsl_r(v685, v242, splat(if false { u32::MAX } else { 0 }));
													(v665, v666, v667, v668) = (v735, v682, v736, v734);
													break 'b150;
												} else {
													'b170: {
														v689 = add64(splat64(v197 as u64), mul64(v647, splat64(40u64 as u64)));
														v691 = ld_i16((0u64.wrapping_add((v197 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v653, v646), 40);
														v692 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), at(0u64.wrapping_add((v197 as u64)).wrapping_add(8u64), v646, 40), &v653, 12);
														v695 = fla((fp as u64).wrapping_add(33536), 12);
														cpy(at((fp as u64).wrapping_add(33536), iota(0), 12), at(0u64.wrapping_add((v197 as u64)).wrapping_add(20u64), v646, 40), &v653, 12);
														v699 = ceq_r(v691, splat((-1i64 as i32) as u32));
														v700 = v699;
														v701 = bic_r(v653, v700);
														v702 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v703 = ceq_r(v702, splat((0i64 as i32) as u32));
														v704 = v703;
														v705 = bic_r(v701, v704);
														v706 = fla((fp as u64).wrapping_add(33028), 12);
														v707 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v709 = orr_r(v703, ceq_r(v707, splat((0i64 as i32) as u32)));
														v710 = v709;
														v711 = and_r(v701, v710);
														v712 = ld_u32(((fp as u64).wrapping_add(33536)) as *const u8, iota(0), 12);
														v713 = ceq_r(v712, splat((0i64 as i32) as u32));
														v714 = v713;
														v715 = bic_r(v711, v714);
														v716 = fla((fp as u64).wrapping_add(33540), 12);
														v717 = ld_u32(((fp as u64).wrapping_add(33540)) as *const u8, iota(0), 12);
														v722 = bsl_r(v653, orr_r(v699, and_r(v709, orr_r(v713, ceq_r(v717, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v723 = v722;
														v724 = and_r(v653, v723);
														v725 = bic_r(v653, v723);
														v726 = any(&v724);
														if v726 {
															{ let i = words1(v646); stj_u32(v724, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words1(v646); stj_u32(v724, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b170;
														} else {
															break 'b170;
														}
													}
													v743 = any(&v725);
													if v743 {
														v746 = ld_u32((0u64.wrapping_add((v197 as u64)).wrapping_add(32u64)) as *const u8, ix_on(v725, v646), 40);
														v748 = bsl_r(v725, v746, splat((0i64 as i32) as u32));
														v749 = fla((fp as u64).wrapping_add(33032), 12);
														v750 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v751 = fla((fp as u64).wrapping_add(33544), 12);
														v752 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v753 = { let w0 = words1(v750); let w1 = words1(v752); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v755 = bsl_r(v725, v753, splat(0u32 as u32));
														v756 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v757 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v759 = bsl_r(v725, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v756.0[r]), vreinterpretq_s32_u32(v757.0[r])))), splat(if false { u32::MAX } else { 0 }));
														(v665, v666, v667, v668) = (v755, v722, v759, v748);
														break 'b150;
													} else {
														(v665, v666, v667, v668) = (splat(0u32 as u32), v722, splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
														break 'b150;
													}
												}
											} else {
												(v665, v666, v667, v668) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
												break 'b150;
											}
										}
										'b173: {
											v669 = { let v = words1(v665); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v671 = ceq_r(v666, R([vdupq_n_u32(0); 1]));
											v672 = and_r(v8, v671);
											v673 = bits(&v672) as u32;
											v674 = (v673.count_ones() as u32);
											v675 = bits(&v672) as u32;
											v679 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v675 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v179.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v680 = any(&v672);
											if v680 {
												'b179: {
													v762 = v638.wrapping_add(0u32);
													v763 = add_r(splat(v762 as u32), v679);
													v765 = clt_r(v763, splat(v238 as u32));
													v766 = and_r(v672, v765);
													v767 = bic_r(v672, v765);
													v769 = mul64(cat_w(v763, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
													v771 = ld_u16(base_on(&v766, 0u64.wrapping_add((v29 as u64))), ix_on(v766, v763), 2);
													v772 = v771;
													v775 = bsl_r(v767, add_r(splat(v148 as u32), sub_r(v763, splat(v238 as u32))), v772);
													v776 = add64(splat64(v177 as u64), v769);
													v777 = and_r(v775, splat(0xffff));
													{ let i = words1(v763); stj_u16(v672, v777, |j| ((0u64.wrapping_add((v177 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words1(v763); stj_u16(v672, v646, |j| ((0u64.wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v781 = add_r(splat(1u32 as u32), v763);
													v783 = clt_r(v781, splat(255u32 as u32));
													v784 = and_r(v672, v783);
													v785 = bic_r(v672, v783);
													v786 = any(&v784);
													if v786 {
														v794 = add64(splat64(v171 as u64), cat_w(v775, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v775); stj_u8(v784, and_r(v781, splat(0xff)), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words1(v781); stj_u16(v784, v777, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b179;
													} else {
														break 'b179;
													}
												}
												'b190: {
													v803 = any(&v785);
													if v803 {
														v806 = add64(splat64(v171 as u64), cat_w(v775, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v775); stj_u8(v785, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												'b197: {
													v812 = ceq_r(v667, R([vdupq_n_u32(0); 1]));
													v813 = and_r(v672, v812);
													v814 = bic_r(v672, v812);
													v815 = any(&v813);
													if v815 {
														{ let i = words1(v646); stj_u32(v813, v650, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v818 = add64(v649, splat64(4u64 as u64));
														{ let i = words1(v646); stj_u32(v813, v775, |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b197;
													} else {
														break 'b197;
													}
												}
												'b200: {
													v823 = any(&v814);
													if v823 {
														{ let i = words1(v646); stj_u32(v814, v775, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words1(v646); stj_u32(v814, v650, |j| ((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b200;
													} else {
														break 'b200;
													}
												}
												v831 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v672, v646), 8);
												v834 = add64(splat64(v168 as u64), mul64(sx64(v831), splat64(4u64 as u64)));
												v835 = v668;
												v837 = ceq_r(v835, splat(0u32 as u32));
												v838 = bic_r(v672, v837);
												v839 = ((-1i64 as i32) as u32);
												v840 = R(core::array::from_fn::<_, 1, _>(|r| vclzq_u32(v835.0[r])));
												v843 = bsl_r(v838, sub_r(splat(31u32 as u32), v840), splat(v839 as u32));
												sta_u32(v834, v672, add_r(v835, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v843.0[r], vdupq_n_u32(31))))))));
												v848 = add64(v649, splat64(4u64 as u64));
												v849 = ld_u32((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v672, v646), 8);
												v852 = add64(splat64(v168 as u64), mul64(sx64(v849), splat64(4u64 as u64)));
												sta_u32(v852, v672, add_r(v835, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v843.0[r], vdupq_n_u32(31))))))));
												v857 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v672, 4);
												v859 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v672, v646), 8);
												{ let i = words1(iota(0)); stj_u16(v672, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v859.0[r])))))), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v862 = fla((fp as u64).wrapping_add(35586), 4);
												v863 = ld_u32((0u64.wrapping_add((v170 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v672, v646), 8);
												{ let i = words1(iota(0)); stj_u16(v672, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v863.0[r])))))), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v867 = add_r(splat(v194 as u32), v646);
												cpy(at(0u64.wrapping_add((v19 as u64)), v867, 4), at((fp as u64).wrapping_add(35584), iota(0), 4), &v672, 4);
												break 'b173;
											} else {
												break 'b173;
											}
										}
										v789 = v639.wrapping_add(v669);
										v790 = v638.wrapping_add(v674);
										v791 = any(&v8);
										if v791 {
											v875 = (((v641.wrapping_add((16i64 as i32)) as u16)) as i16);
											if v791 {
												if ((((((v875 as u16)) as i32)) < v198)) {
													(v637, v638, v639) = (v875, v790, v789);
													continue 'l132;
												} else {
													(v656, v657) = (v790, v789);
													break 'b133;
												}
											} else {
												(v656, v657) = (v790, v789);
												break 'b133;
											}
										} else {
											(v656, v657) = (v790, v789);
											break 'b133;
										}
									}
								} else {
									(v656, v657) = (0u32, 0u32);
									break 'b133;
								}
							}
							v658 = add_r(splat(v656 as u32), v179);
							(v885, v886) = (v8, v658);
							'l141: loop {
								'b164: {
									v887 = any(&v885);
									if v887 {
										v893 = clt_r(v886, splat(v238 as u32));
										v894 = and_r(v885, v893);
										v895 = any(&v894);
										if v895 {
											v901 = ld_u16((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v894, v886), 2);
											v902 = cat_w(v901, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v901); stj_u8(v894, splat(0u8 as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(0u32 as u32), v901, v894); for r in 0..1 { scatter_u32((0u64.wrapping_add((v168 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
											if v895 {
												v910 = add_r(v886, splat(16u32 as u32));
												(v885, v886) = (v894, v910);
												continue 'l141;
											} else {
												break 'b164;
											}
										} else {
											break 'b164;
										}
									} else {
										break 'b164;
									}
								}
								v890 = 255u32.min(v587.checked_div(2u32).unwrap_or(0));
								(v913, v914) = (v8, v658);
								'l176: loop {
									v915 = any(&v913);
									if v915 {
										v918 = clt_r(v914, splat(v890 as u32));
										v919 = and_r(v913, v918);
										v920 = any(&v919);
										if v920 {
											v923 = add_r(v914, splat(1u32 as u32));
											{ let i = words1(v923); stj_u16(v919, splat(0u16 as u32), |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v920 {
												v930 = add_r(v914, splat(16u32 as u32));
												(v913, v914) = (v919, v930);
												continue 'l176;
											} else {
												v634 = v657;
												break 'b125;
											}
										} else {
											v634 = v657;
											break 'b125;
										}
									} else {
										v634 = v657;
										break 'b125;
									}
								}
							}
						} else {
							v634 = 0u32;
							break 'b125;
						}
					}
					if v183 {
						'b153: {
							(((v115.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v148);
							(((v115.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v587);
							(((v115.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v634);
							(((v115.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v194);
							v941 = v115.wrapping_add(12u64);
							if v133 {
								v947 = 0u32;
								break 'b153;
							} else {
								v945 = (((v941 as u64)) as *const u32).read_unaligned();
								v947 = v945;
								break 'b153;
							}
						}
						(((v941 as u64)) as *mut u32).write_unaligned(v947.wrapping_add(v148));
						(((v115 as u64)) as *mut u32).write_unaligned(v118.wrapping_add(1u32));
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v581);
						if ((v587 > 0u32)) {
							{ let b = bits(&v182); let xs = words1(splat(1u32 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r | x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v182); let xs = words1(splat(v587 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v182); let xs = words1(splat(v148 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v182); let xs = words1(splat(v581 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							return;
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c250d35f1a01fbc(cx: Cx, k: R<1>) {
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
				{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v7 as u64)).wrapping_add((v110 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v106.0[r]); } }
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
				{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v8 as u64)).wrapping_add((v123 as u64).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v120.0[r]); } }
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
			{ let f = l64(v143); core::ptr::copy(f[first(&v133) & 15] as *const u8, (v147 as u64) as *mut u8, 12); }
			v150 = v11.wrapping_add(v84.wrapping_mul(12u64));
			{ let f = l64(v143); core::ptr::copy(f[first(&v133) & 15] as *const u8, (v150 as u64) as *mut u8, 12); }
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
			{ let f = at((fp as u64).wrapping_add(16128), iota(0), 28); core::ptr::copy(f[first(&v133) & 15] as *const u8, (v169 as u64) as *mut u8, 28); }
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

/// `rootWeightsBatchKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0de98c9c125e2dc6(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i74264c262f59a108(cx, k, st),
		1 => i2d42498328b07eff(cx, k, st),
		_ => 4294967295,
	}
}

