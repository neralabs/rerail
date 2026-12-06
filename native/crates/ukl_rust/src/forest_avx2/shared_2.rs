//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `predictForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1965e196f18bee08(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v119: bool;
	let mut v89: u32;
	let mut v94: u32;
	let mut v121: bool;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v140: R<1>;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v635: R<1>;
	let mut v401: bool;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v410: R<2>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v418: R<1>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v419: bool;
	let mut v433: bool;
	let mut v421: R<1>;
	let mut v196: u64;
	let mut v198: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: f32;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v205: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v605: R<1>;
	let mut v606: R<2>;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v446: R<2>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v470: R<1>;
	let mut v475: R<1>;
	let mut v480: R<1>;
	let mut v485: R<1>;
	let mut v489: R<1>;
	let mut v492: R<1>;
	let mut v631: R<1>;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v510: R<1>;
	let mut v514: R<1>;
	let mut v519: R<1>;
	let mut v524: R<1>;
	let mut v529: R<1>;
	let mut v534: R<1>;
	let mut v539: R<1>;
	let mut v544: R<1>;
	let mut v549: R<1>;
	let mut v553: R<1>;
	let mut v558: R<2>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v568: R<2>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v578: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v588: R<1>;
	let mut v591: R<1>;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v600: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v280: u64;
	let mut v282: u32;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v294: u64;
	let mut v296: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v308: u64;
	let mut v310: u32;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v322: u64;
	let mut v324: u32;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v336: u64;
	let mut v338: u32;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v350: u64;
	let mut v352: u32;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v364: u64;
	let mut v366: u32;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v378: u64;
	let mut v380: u32;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	'b5: {
		v13 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v107 = { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v108 = { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = { let w0 = words1(v110); let w1 = words1(splat(v111 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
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
							v158 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v154, ((v156 as u16)), v114);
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
							v172 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v168, ((v170 as u16)), v114);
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
							v186 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v182, ((v184 as u16)), v114);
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
							v200 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v196, ((v198 as u16)), v114);
							v201 = v200;
							v204 = v201;
							break 'b41;
						} else {
							v204 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						v205 = fla((fp as u64).wrapping_add(19968), 4);
						if ((4u32 < v62)) {
							v211 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v213 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v215 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v211, ((v213 as u16)), v114);
							v216 = v215;
							v219 = v216;
							break 'b50;
						} else {
							v219 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						{ let v = v219; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v118, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						if ((5u32 < v62)) {
							v226 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v228 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v230 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v226, ((v228 as u16)), v114);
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
							v244 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v240, ((v242 as u16)), v114);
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
							v258 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v254, ((v256 as u16)), v114);
							v259 = v258;
							v262 = v259;
							break 'b71;
						} else {
							v262 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v264 = orr_r(v162, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v266 = orr_r(v190, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v204.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v267 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(8 * r))));
					v269 = orr_r(v267, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v271 = orr_r(v248, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					if ((!v121)) {
						'b76: {
							if ((8u32 < v62)) {
								v280 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v282 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v284 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v280, ((v282 as u16)), v114);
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
								v298 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v294, ((v296 as u16)), v114);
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
								v312 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v308, ((v310 as u16)), v114);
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
								v326 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v322, ((v324 as u16)), v114);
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
								v340 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v336, ((v338 as u16)), v114);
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
								v354 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v350, ((v352 as u16)), v114);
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
								v368 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v364, ((v366 as u16)), v114);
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
								v382 = i984c36fb9b2107fe(cx, fp.wrapping_add(23552), v118, v378, ((v380 as u16)), v114);
								v383 = v382;
								v386 = v383;
								break 'b97;
							} else {
								v386 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v388 = orr_r(v288, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v302.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v390 = orr_r(v316, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v330.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v392 = orr_r(v344, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v358.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v394 = orr_r(v372, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v386.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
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
			v144 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v140.0[r], v118.0[r])));
			v148 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v112.0[r], v118.0[r])));
			v149 = add_r(v148, v108);
			(v396, v397, v398, v399, v400) = (v118, v149, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v401 = any(&v396);
				if v401 {
					v404 = clt_r(v397, v144);
					v405 = and_r(v396, v404);
					v406 = any(&v405);
					if v406 {
						v410 = mul64(cat_w(v397, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v412 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v397.0[r], v405.0[r])));
						v413 = v412;
						(v416, v417, v418) = (v405, 0u32, v413);
						'l32: loop {
							'b40: {
								v419 = any(&v416);
								if v419 {
									'b42: {
										v433 = (v417 < v64);
										if v433 {
											v438 = bsl_r(v416, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v418.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v433 { u32::MAX } else { 0 }));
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
											v446 = fla((fp as u64).wrapping_add(19968), 4);
											{ let v = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v418.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v443, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
											v451 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(8 * r))));
											v455 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v451.0[r], v443.0[r])));
											v456 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(8 * r))));
											v457 = add_r(v456, splat(1u32 as u32));
											v461 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v457.0[r], v443.0[r])));
											v462 = and_r(v455, splat(65535u32 as u32));
											v463 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v455.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v121 {
												v466 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v462.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v470 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v466, splat(0u32 as u32)), splat(1))), v132);
												v475 = orr_r(v470, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v466, splat(1u32 as u32)), splat(1))), v133));
												v480 = orr_r(v475, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v466, splat(2u32 as u32)), splat(1))), v134));
												v485 = orr_r(v480, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v466, splat(3u32 as u32)), splat(1))), v135));
												v489 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v485.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v462, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v492 = v489;
												break 'b57;
											} else {
												if v122 {
													v510 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v462.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v514 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(0u32 as u32)), splat(1))), v132);
													v519 = orr_r(v514, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(1u32 as u32)), splat(1))), v133));
													v524 = orr_r(v519, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(2u32 as u32)), splat(1))), v134));
													v529 = orr_r(v524, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(3u32 as u32)), splat(1))), v135));
													v534 = orr_r(v529, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(4u32 as u32)), splat(1))), v136));
													v539 = orr_r(v534, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(5u32 as u32)), splat(1))), v137));
													v544 = orr_r(v539, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(6u32 as u32)), splat(1))), v138));
													v549 = orr_r(v544, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v510, splat(7u32 as u32)), splat(1))), v139));
													v553 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v549.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v462, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v492 = v553;
													break 'b57;
												} else {
													v558 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v462, splat(v68 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v562 = i26b0281e6bbe8f25(cx, fp.wrapping_add(23552), v443, v558, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v455.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v114);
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
											v504 = cne_r(orr_r(v497, and_r(v500, and_r(v499, splat(1)))), R([vdupq_n_u32(0); 1]));
											v506 = ceq_r(v463, splat(2u32 as u32));
											v507 = and_r(v443, v506);
											v508 = any(&v507);
											if v508 {
												v568 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v461, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v570 = and_r(v492, splat(0xffff));
												v571 = clt_r(v570, splat(512u32 as u32));
												v572 = v571;
												v573 = and_r(v507, v572);
												v578 = lda_u32(add64(v568, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v570.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v573);
												v584 = bsl_r(v507, and_r(v571, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v578.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v570, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v504);
												v587 = v584;
												break 'b65;
											} else {
												v587 = v504;
												break 'b65;
											}
										}
										v588 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(8 * r))));
										v591 = add_r(v588, sub_r(splat(3u32 as u32), and_r(v587, splat(1))));
										v595 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v591.0[r], v443.0[r])));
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
								v424 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v422.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v425 = and_r(v405, v424);
								v426 = f32::from_bits(2143289344u32 as u32);
								v427 = bsl_r(v425, splat(v426.to_bits()), v399);
								v428 = bsl_r(v425, splat(v426.to_bits()), v400);
								v429 = orr_r(v398, v425);
								v430 = bic_r(v405, v429);
								v431 = any(&v430);
								if v431 {
									v605 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v422, splat((1i64 as i32) as u32)));
									v606 = fla((fp as u64).wrapping_add(19968), 4);
									v608 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v397.0[r], v430.0[r])));
									{ let v = v608; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v430, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v610 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(8 * r))));
									v611 = mul_r(splat(2u32 as u32), v605);
									v615 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v611.0[r], v430.0[r])));
									v616 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v610.0[r], v615.0[r], v428.0[r])));
									v617 = bsl_r(v430, v616, v428);
									v618 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(8 * r))));
									v619 = add_r(v611, splat(1u32 as u32));
									v623 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v619.0[r], v430.0[r])));
									v624 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v618.0[r], v623.0[r], v427.0[r])));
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
	(st.add(352) as *mut R<1>).write_unaligned(v107);
	(st.add(384) as *mut R<1>).write_unaligned(v108);
	(st.add(416) as *mut R<1>).write_unaligned(v116);
	(st.add(448) as *mut R<1>).write_unaligned(v117);
	(st.add(480) as *mut R<1>).write_unaligned(v118);
	(st.add(512) as *mut bool).write_unaligned(v119);
	(st.add(528) as *mut R<1>).write_unaligned(v125);
	(st.add(560) as *mut R<1>).write_unaligned(v126);
	return 1;
}

/// `updatePartitionNumbersBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2371794fa23a0a52(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<1>;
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
	let mut v79: R<1>;
	let mut v69: u32;
	let mut v74: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v88: u32;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: R<1>;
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
	let mut v149: R<1>;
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
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v200: bool;
	let mut v205: R<1>;
	let mut v229: R<1>;
	let mut v207: R<1>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: u16;
	let mut v233: i32;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v258: R<1>;
	let mut v441: u64;
	let mut v445: R<1>;
	let mut v273: R<2>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v280: R<2>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v287: R<2>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v322: R<1>;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v335: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: u32;
	let mut v359: u32;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: u32;
	let mut v363: u32;
	let mut v365: u32;
	let mut v349: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v421: u32;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v400: R<1>;
	let mut v404: R<1>;
	let mut v406: R<2>;
	let mut v407: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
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
				v149 = { let v = words1(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-3))))); let l = words1(splat(0u32 as u32)); let b = bits(&v2); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v150 = v90.checked_div(8u32).unwrap_or(0);
				v152 = v44.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v153 = (words1(v149)[first(&v2) & 7] as u32);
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
												v193 = add64(splat64(v122 as u64), mul64(cat_w(v186, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
												v194 = ld_i16(base_on(&v189, 0u64.wrapping_add((v122 as u64))), ix_on(v189, v186), 2);
												v197 = and_r(bsl_r(v190, splat(0u32 as u32), v194), splat(0xffff));
												if v158 {
													v205 = v197;
													v229 = v205;
													break 'b44;
												} else {
													v207 = mul_r(splat(2u32 as u32), v186);
													v211 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v207.0[r], v189.0[r])));
													v213 = and_r(v187, ({ let w0 = words1(v211); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
													v214 = v213;
													v215 = and_r(v2, v214);
													v216 = add_r(v207, splat(1u32 as u32));
													v220 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v216.0[r], v215.0[r])));
													v223 = and_r(v213, ({ let w0 = words1(v220); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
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
													v242 = add64(splat64(v142 as u64), mul64(cat_w(v230, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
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
															v273 = add64(splat64(v140 as u64), mul64(cat_w(v254, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
															v275 = ld_i16((0u64.wrapping_add((v140 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v253, v254), 40);
															v277 = ld_i16((0u64.wrapping_add((v140 as u64)).wrapping_add(6u64)) as *const u8, ix_on(v253, v254), 40);
															v278 = and_r(v277, splat(0xffff));
															v280 = mul64(sx64(v275), splat64(4u64 as u64));
															v282 = lda_u32(add64(splat64(v17 as u64), v280), v253);
															v284 = lda_u32(add64(splat64(v15 as u64), v280), v253);
															v287 = add64(splat64(v14 as u64), mul64(cat_w(v284, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v289 = lda_u32(add64(splat64(v16 as u64), v280), v253);
															v291 = i26b0281e6bbe8f25(cx, fp.wrapping_add(31232), v253, v287, and_r(v289, splat(0xffff)), v186);
															v293 = ceq_r(v282, splat(1u32 as u32));
															v294 = bic_r(v253, v293);
															v295 = v291;
															v296 = v278;
															v298 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v295.0[r]), vreinterpretq_s32_u32(v296.0[r])))), splat(1));
															v299 = any(&v294);
															if v299 {
																'b61: {
																	v303 = ceq_r(v282, splat(2u32 as u32));
																	v304 = and_r(v294, v303);
																	v305 = bic_r(v294, v303);
																	v306 = any(&v304);
																	if v306 {
																		v322 = ld_u32((0u64.wrapping_add((v140 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v304, v254), 40);
																		v326 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v322, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v327 = v291;
																		v328 = clt_r(v327, splat(512u32 as u32));
																		v329 = v328;
																		v330 = and_r(v304, v329);
																		v335 = lda_u32(add64(v326, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v327.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v330);
																		v342 = and_r(ceq_r(and_r(v328, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v335.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v327, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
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
														v312 = cne_r(and_r(v309, splat(0xffff)), R([vdupq_n_u32(0); 1]));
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
													{ let i = words1(v186); stj_u16(v268, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v258.0[r])))))), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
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
															v374 = { let b = bits(&v370); let x = (v365 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v128 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															v375 = bsl_r(v370, v374, splat(0u32 as u32));
															v378 = v375;
															break 'b67;
														} else {
															v378 = splat(0u32 as u32);
															break 'b67;
														}
													}
													v379 = { let v = words1(v378); let l = words1(splat(0u32 as u32)); let b = bits(&v2); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v383 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v362 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v185.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
													v384 = and_r(v383, splat(0xffff));
													v385 = any(&v361);
													if v385 {
														v389 = ld_u8((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v361, v258), 1);
														v390 = v389;
														v391 = fla((fp as u64).wrapping_add(26368), 16);
														zrob((fp as u64).wrapping_add(26368), &v361, 16);
														{ let i = words1(iota(0)); stj_u32(v361, v186, |j| (((fp as u64).wrapping_add(26368)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v394 = fla((fp as u64).wrapping_add(26372), 16);
														{ let i = words1(iota(0)); stj_u16(v361, v258, |j| (((fp as u64).wrapping_add(26372)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v396 = fla((fp as u64).wrapping_add(26374), 16);
														{ let i = words1(iota(0)); stj_u16(v361, v390, |j| (((fp as u64).wrapping_add(26374)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v398 = fla((fp as u64).wrapping_add(26376), 16);
														zro(at((fp as u64).wrapping_add(26376), iota(0), 16), &v361, 8);
														v400 = mul_r(splat(2u32 as u32), v186);
														v404 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v400.0[r], v361.0[r])));
														{ let i = words1(iota(0)); stj_u32(v361, v404, |j| (((fp as u64).wrapping_add(26376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v406 = fla((fp as u64).wrapping_add(26380), 16);
														v407 = add_r(v400, splat(1u32 as u32));
														v411 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v407.0[r], v361.0[r])));
														{ let i = words1(iota(0)); stj_u32(v361, v411, |j| (((fp as u64).wrapping_add(26380)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v414 = add_r(v379, v384);
														cpy(at(0u64.wrapping_add((v132 as u64)), v414, 16), at((fp as u64).wrapping_add(26368), iota(0), 16), &v361, 16);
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
									{ let b = bits(&v435); let xs = words1(splat(((!1u32.wrapping_shl(((v156 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v441 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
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

/// `packBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i240ddbc0ae34ab4b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v3: R<1>;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v13: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v77: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v103: u32;
	'b5: {
		v3 = R([vdupq_n_u32(u32::MAX); 1]);
		v4 = (*cx.argv.add(0) as u64);
		v5 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = R([vdupq_n_u32(0); 1]);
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
			v57 = bsl_r(v53, { let w0 = words1(v56); let w1 = words1(splat(v17 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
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
							v87 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v5 as u64))) as *const u32, v64.0[r], v74.0[r])));
							v89 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v90 = bic_r(v74, v89);
							v92 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v87.0[r], vreinterpretq_s32_u32(vandq_u32(v83.0[r], vdupq_n_u32(31))))));
							v98 = bsl_r(v74, orr_r(v63, bsl_r(v90, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v87.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v83).0[r], vdupq_n_u32(31))))))), v92)), v63);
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
			{ let v: R<1> = v77; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v53.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26b0281e6bbe8f25(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u16;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v97: R<1>;
	'b5: {
		v1 = k;
		v11 = 0u16;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v19 = mul_r(a1, a2);
				v20 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-5))));
				v22 = and_r(and_r(v19, splat(31)), splat(0xffff));
				v23 = a1;
				v28 = { let w0 = words1(v23); let w1 = words1(and_r(sub_r(splat((32i64 as i32) as u32), v22), splat(0xffff))); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
				v29 = and_r(v28, splat(0xffff));
				v32 = and_r(sub_r(v23, v29), splat(0xffff));
				v35 = ceq_r(v32, splat((0i64 as i32) as u32));
				v36 = and_r(v1, v35);
				v37 = bic_r(v1, v35);
				v38 = any(&v36);
				if v38 {
					v47 = lda_u32(add64(a0, mul64(cat_w(v20, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v36);
					v48 = v29;
					v50 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v47.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31)))))));
					v52 = cge_r(v48, splat(32u32 as u32));
					v53 = bic_r(v36, v52);
					v58 = and_r(and_r(v50, bsl_r(v53, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v48.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
					v61 = v58;
					break 'b6;
				} else {
					v61 = splat(v11 as u32);
					break 'b6;
				}
			}
			v62 = any(&v37);
			if v62 {
				v67 = lda_u32(add64(a0, mul64(cat_w(v20, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v37);
				v68 = v29;
				v70 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v67.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31)))))));
				v72 = cge_r(v68, splat(32u32 as u32));
				v73 = bic_r(v37, v72);
				v79 = and_r(and_r(v70, bsl_r(v73, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v68.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
				v84 = lda_u32(add64(a0, mul64(cat_w(add_r(v20, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v37);
				v85 = v32;
				v86 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32)))));
				v88 = cge_r(v85, splat(32u32 as u32));
				v89 = bic_r(v37, v88);
				v97 = bsl_r(v37, and_r(orr_r(v79, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v86, bsl_r(v89, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v85.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v68.0[r], vdupq_n_u32(31))))))), splat(0xffff)), v61);
				v42 = v97;
				break 'b5;
			} else {
				v42 = v61;
				break 'b5;
			}
		} else {
			v40 = i13d773f987cc93c0(cx, fp.wrapping_add(0), v1, v12, a1, a2);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i297b210e4a5515b1(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v20: R<1>;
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
	let mut v41: R<1>;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v93: u32;
	let mut v98: u32;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v169: R<2>;
	let mut v384: R<1>;
	let mut v388: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v400: bool;
	let mut v178: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v654: u32;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v409: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v657: u32;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v434: bool;
	let mut v420: R<1>;
	let mut v659: u16;
	let mut v660: R<1>;
	let mut v661: R<2>;
	let mut v663: R<1>;
	let mut v664: R<2>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: u32;
	let mut v670: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v678: R<1>;
	let mut v680: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v685: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v708: R<1>;
	let mut v711: R<2>;
	let mut v712: R<1>;
	let mut v714: R<1>;
	let mut v717: R<2>;
	let mut v718: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: f32;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v700: u32;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v619: R<1>;
	let mut v624: R<2>;
	let mut v625: R<1>;
	let mut v627: R<1>;
	let mut v628: R<2>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v635: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v447: R<2>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v456: R<2>;
	let mut v457: u64;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v483: R<1>;
	let mut v488: R<1>;
	let mut v493: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v558: R<1>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v515: R<1>;
	let mut v520: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v536: R<1>;
	let mut v541: R<1>;
	let mut v546: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v556: R<1>;
	let mut v651: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v579: R<2>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v589: R<1>;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v231: R<2>;
	let mut v611: u32;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	'b5: {
		v20 = R([vdupq_n_u32(u32::MAX); 1]);
		v21 = (*cx.argv.add(0) as u64);
		v22 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v41 = R([vdupq_n_u32(0); 1]);
		v64 = (((v21 as u64)) as *const u32).read_unaligned();
		v66 = (((v21.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v21.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v21.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v75 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v79 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v75 >= v79)) {
				return;
			} else {
				v84 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v89 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v84 >= v89)) {
					return;
				} else {
					v93 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v98 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v93 >= v98)) {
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
		v103 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v104 = iota(cx.lid0);
		v105 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v106 = and_r(v104, splat(0xffff));
		v109 = ((((v105 as u16)) as u32)).checked_div(v72).unwrap_or(0);
		v110 = v106;
		v111 = { let w0 = words1(v110); let w1 = words1(splat(v109 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v112 = { let w0 = words1(v110); let w1 = words1(splat(v109 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v114 = add_r(splat(v103.wrapping_mul(v109) as u32), v111);
		v116 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v117 = v64.checked_div(v66).unwrap_or(0);
		v118 = { let w0 = words1(v114); let w1 = words1(splat(v117 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v120 = sub_r(v114, mul_r(v118, splat(v117 as u32)));
		v121 = clt_r(v114, splat(v64 as u32));
		v123 = and_r(v121, clt_r(v120, splat(v116 as u32)));
		v124 = (v72 == 1u32);
		if v124 {
			v126 = ceq_r(v123, R([vdupq_n_u32(0); 1]));
			v129 = v126;
			break 'b12;
		} else {
			v129 = splat(if v124 { u32::MAX } else { 0 });
			break 'b12;
		}
	}
	v130 = v129;
	v131 = bic_r(v20, v130);
	v132 = any(&v131);
	if v132 {
		'b19: {
			v135 = add_r(mul_r(v120, splat(v66 as u32)), v118);
			v136 = (v68 <= 8u32);
			v139 = and_r(v123, ceq_r(v112, splat(0u32 as u32)));
			v140 = and_r(v131, v139);
			v141 = any(&v140);
			if v141 {
				'b20: {
					if ((0u32 < v68)) {
						v158 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(0u64), v120);
						v161 = v158;
						break 'b20;
					} else {
						v161 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v165 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(32u64), v120);
						v168 = v165;
						break 'b28;
					} else {
						v168 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					v169 = fla((fp as u64).wrapping_add(20224), 4);
					if ((2u32 < v68)) {
						v173 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(64u64), v120);
						v176 = v173;
						break 'b35;
					} else {
						v176 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					{ let v = v176; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v178 = fla((fp as u64).wrapping_add(20480), 4);
					if ((3u32 < v68)) {
						v182 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(96u64), v120);
						v185 = v182;
						break 'b46;
					} else {
						v185 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					{ let v = v185; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					if ((4u32 < v68)) {
						v190 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(128u64), v120);
						v193 = v190;
						break 'b58;
					} else {
						v193 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v197 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(160u64), v120);
						v200 = v197;
						break 'b71;
					} else {
						v200 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v204 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(192u64), v120);
						v207 = v204;
						break 'b83;
					} else {
						v207 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v211 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(224u64), v120);
						v214 = v211;
						break 'b89;
					} else {
						v214 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v217 = bsl_r(v140, orr_r(v161, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v168.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v218 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(8 * r))));
				v219 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(8 * r))));
				v222 = bsl_r(v140, orr_r(v218, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v219.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v225 = bsl_r(v140, orr_r(v193, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v200.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v228 = bsl_r(v140, orr_r(v207, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v214.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v136)) {
					'b97: {
						v231 = fla((fp as u64).wrapping_add(21760), 4);
						if ((8u32 < v68)) {
							v236 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(256u64), v120);
							v239 = v236;
							break 'b97;
						} else {
							v239 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						{ let v = v239; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						if ((9u32 < v68)) {
							v244 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(288u64), v120);
							v247 = v244;
							break 'b100;
						} else {
							v247 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v251 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(320u64), v120);
							v254 = v251;
							break 'b103;
						} else {
							v254 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v258 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(352u64), v120);
							v261 = v258;
							break 'b106;
						} else {
							v261 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v265 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(384u64), v120);
							v268 = v265;
							break 'b109;
						} else {
							v268 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v272 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(416u64), v120);
							v275 = v272;
							break 'b112;
						} else {
							v275 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v279 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(448u64), v120);
							v282 = v279;
							break 'b115;
						} else {
							v282 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v286 = ic44615a12d346f6e(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(480u64), v120);
							v289 = v286;
							break 'b118;
						} else {
							v289 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v290 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(8 * r))));
					v293 = bsl_r(v140, orr_r(v290, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v247.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v296 = bsl_r(v140, orr_r(v254, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v299 = bsl_r(v140, orr_r(v268, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v275.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v302 = bsl_r(v140, orr_r(v282, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v289.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					(v147, v148, v149, v150, v151, v152, v153, v154) = (v217, v222, v225, v228, v293, v296, v299, v302);
					break 'b19;
				} else {
					(v147, v148, v149, v150, v151, v152, v153, v154) = (v217, v222, v225, v228, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b19;
				}
			} else {
				(v147, v148, v149, v150, v151, v152, v153, v154) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b27: {
			if ((v72 > 1u32)) {
				v304 = v147;
				v305 = and_r(v111, splat(0xffff));
				v306 = fla((fp as u64).wrapping_add(25600), 4);
				{ let v = v304; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v308 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
				v309 = v308;
				v310 = v305;
				v311 = { let v = words1(v309); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v313 = v311;
				{ let v = v148; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v316 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
				v318 = { let v = words1(v316); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v320 = v318;
				{ let v = v149; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v323 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
				v325 = { let v = words1(v323); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v327 = v325;
				{ let v = v150; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v330 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
				v332 = { let v = words1(v330); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v334 = v332;
				if ((!v136)) {
					{ let v = v151; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v356 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
					v358 = { let v = words1(v356); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v360 = v358;
					{ let v = v152; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v363 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
					v365 = { let v = words1(v363); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v367 = v365;
					{ let v = v153; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v370 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
					v372 = { let v = words1(v370); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v374 = v372;
					{ let v = v154; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v377 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
					v379 = { let v = words1(v377); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v381 = v379;
					(v338, v339, v340, v341, v342, v343, v344, v345) = (v313, v320, v327, v334, v360, v367, v374, v381);
					break 'b27;
				} else {
					(v338, v339, v340, v341, v342, v343, v344, v345) = (v313, v320, v327, v334, v151, v152, v153, v154);
					break 'b27;
				}
			} else {
				(v338, v339, v340, v341, v342, v343, v344, v345) = (v147, v148, v149, v150, v151, v152, v153, v154);
				break 'b27;
			}
		}
		'b34: {
			v346 = fla((fp as u64).wrapping_add(20224), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v348 = fla((fp as u64).wrapping_add(20480), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v350 = v123;
			v351 = and_r(v131, v350);
			v352 = any(&v351);
			if v352 {
				v384 = add_r(v118, splat(1u32 as u32));
				v388 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v384.0[r], v351.0[r])));
				v392 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v118.0[r], v351.0[r])));
				v393 = add_r(v392, v112);
				(v397, v398, v399) = (v351, v393, v41);
				'l33: loop {
					v400 = any(&v397);
					if v400 {
						v403 = clt_r(v398, v388);
						v404 = and_r(v397, v403);
						v405 = any(&v404);
						if v405 {
							v409 = mul64(cat_w(v398, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v411 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v398.0[r], v404.0[r])));
							v412 = v411;
							(v415, v416, v417) = (v404, 0u32, v412);
							'l47: loop {
								'b61: {
									v418 = any(&v415);
									if v418 {
										'b66: {
											v434 = (v416 < v70);
											if v434 {
												v439 = bsl_r(v415, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v417.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v434 { u32::MAX } else { 0 }));
												v442 = v439;
												break 'b66;
											} else {
												v442 = splat(if v434 { u32::MAX } else { 0 });
												break 'b66;
											}
										}
										v443 = v442;
										v444 = and_r(v415, v443);
										v445 = any(&v444);
										if v445 {
											'b84: {
												v447 = fla((fp as u64).wrapping_add(21760), 4);
												{ let v = v417; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v444, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
												v451 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(8 * r))));
												v452 = mul_r(v451, splat(2u32 as u32));
												v456 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v444, v452), 8);
												v457 = v27.wrapping_add(8u64);
												v458 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(8 * r))));
												v459 = mul_r(v458, splat(2u32 as u32));
												v463 = ld_u64((0u64.wrapping_add((v457 as u64))) as *const u8, ix_on(v444, v459), 8);
												v464 = lo::<1, 2>(v456);
												v466 = lo::<1, 2>(shr64(v456, (32u64 as u32) % 64));
												v467 = lo::<1, 2>(v463);
												v469 = lo::<1, 2>(shr64(v463, (32u64 as u32) % 64));
												v470 = and_r(v464, splat(65535u32 as u32));
												v471 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v464.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v136 {
													v474 = fla((fp as u64).wrapping_add(25600), 4);
													{ let v = v470; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v444, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
													v476 = fla((fp as u64).wrapping_add(26624), 4);
													{ let v = v341; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v444, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
													v478 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
													v479 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v478.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v483 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v479, splat(0u32 as u32)), splat(1))), v338);
													v488 = orr_r(v483, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v479, splat(1u32 as u32)), splat(1))), v339));
													v493 = orr_r(v488, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v479, splat(2u32 as u32)), splat(1))), v340));
													v496 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v479, splat(3u32 as u32)), splat(1)));
													v497 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(8 * r))));
													v499 = orr_r(v493, and_r(v496, v497));
													v500 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
													v504 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v499.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v500, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v558 = v504;
													break 'b84;
												} else {
													v506 = fla((fp as u64).wrapping_add(25600), 4);
													{ let v = v470; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v444, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
													v508 = fla((fp as u64).wrapping_add(26624), 4);
													{ let v = v341; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v444, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
													v510 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
													v511 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v510.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v515 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(0u32 as u32)), splat(1))), v338);
													v520 = orr_r(v515, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(1u32 as u32)), splat(1))), v339));
													v525 = orr_r(v520, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(2u32 as u32)), splat(1))), v340));
													v528 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(3u32 as u32)), splat(1)));
													v529 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(8 * r))));
													v531 = orr_r(v525, and_r(v528, v529));
													v536 = orr_r(v531, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(4u32 as u32)), splat(1))), v342));
													v541 = orr_r(v536, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(5u32 as u32)), splat(1))), v343));
													v546 = orr_r(v541, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(6u32 as u32)), splat(1))), v344));
													v551 = orr_r(v546, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(7u32 as u32)), splat(1))), v345));
													v552 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
													v556 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v551.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v552, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v558 = v556;
													break 'b84;
												}
											}
											'b90: {
												v559 = ceq_r(v471, splat(1u32 as u32));
												v560 = clt_r(v558, v466);
												v561 = and_r(v559, splat(1));
												v563 = and_r(v561, and_r(v560, splat(1)));
												v564 = ceq_r(v471, splat(0u32 as u32));
												v565 = ceq_r(v558, v466);
												v566 = and_r(v564, splat(1));
												v570 = cne_r(orr_r(v563, and_r(v566, and_r(v565, splat(1)))), R([vdupq_n_u32(0); 1]));
												v572 = ceq_r(v471, splat(2u32 as u32));
												v573 = and_r(v444, v572);
												v574 = any(&v573);
												if v574 {
													v579 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v466, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v581 = and_r(v558, splat(0xffff));
													v582 = clt_r(v581, splat(512u32 as u32));
													v583 = v582;
													v584 = and_r(v573, v583);
													v589 = lda_u32(add64(v579, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v581.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v584);
													v595 = bsl_r(v573, and_r(v582, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v589.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v581, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v570);
													v598 = v595;
													break 'b90;
												} else {
													v598 = v570;
													break 'b90;
												}
											}
											v600 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v598, splat(1)));
											v601 = and_r(v600, v467);
											v607 = bsl_r(v444, orr_r(v601, and_r(mvn_r(v600), v469)), v417);
											v608 = bic_r(v444, v130);
											v609 = any(&v608);
											if v609 {
												v611 = v416.wrapping_add(1u32);
												(v415, v416, v417) = (v608, v611, v607);
												continue 'l47;
											} else {
												v420 = v607;
												break 'b61;
											}
										} else {
											v420 = v417;
											break 'b61;
										}
									} else {
										v420 = v417;
										break 'b61;
									}
								}
								'b74: {
									v421 = bic_r(v404, v130);
									v422 = v420;
									v424 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v422.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v425 = and_r(v421, v424);
									v426 = f32::from_bits(2143289344u32 as u32);
									{ let v = splat(v426.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v425, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									{ let v = splat(v426.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v425, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v429 = orr_r(v399, v425);
									v430 = bic_r(v421, v429);
									v431 = bic_r(v430, v130);
									v432 = any(&v431);
									if v432 {
										v616 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v422, splat((1i64 as i32) as u32)));
										v617 = fla((fp as u64).wrapping_add(21760), 4);
										v619 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v398.0[r], v431.0[r])));
										{ let v = v619; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v431, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v624 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v431, v616), 8);
										v625 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(8 * r))));
										v627 = (lo::<1, 2>(v624));
										v628 = fla((fp as u64).wrapping_add(25600), 4);
										{ let v = v627; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v431, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v630 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
										v631 = v630;
										v632 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(8 * r))));
										v633 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v625.0[r], v631.0[r], v632.0[r])));
										{ let v = v633; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v431, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v635 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(8 * r))));
										{ let v = ((lo::<1, 2>(shr64(v624, (32u64 as u32) % 64)))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v431, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v640 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
										v641 = v640;
										v642 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(8 * r))));
										v643 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v635.0[r], v641.0[r], v642.0[r])));
										{ let v = v643; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v431, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										break 'b74;
									} else {
										break 'b74;
									}
								}
								v647 = bic_r(v404, v429);
								v648 = bic_r(v647, v130);
								v649 = any(&v648);
								if v649 {
									v651 = add_r(v398, splat(v72 as u32));
									(v397, v398, v399) = (v648, v651, v429);
									continue 'l33;
								} else {
									break 'b34;
								}
							}
						} else {
							break 'b34;
						}
					} else {
						break 'b34;
					}
				}
			} else {
				break 'b34;
			}
		}
		if v132 {
			'b50: {
				v654 = v72.wrapping_shr(1u32 as u32);
				if v132 {
					if ((v654 > 0u32)) {
						v657 = v654;
						'l55: loop {
							v659 = (v657.wrapping_mul(v109) as u16);
							v660 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(8 * r))));
							v661 = fla((fp as u64).wrapping_add(25600), 4);
							{ let v = v660; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v663 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
							v664 = fla((fp as u64).wrapping_add(26624), 4);
							{ let v = v663; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v666 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(8 * r))));
							v667 = v666;
							v668 = v667;
							v669 = (v659 as u32);
							v670 = { let v = words1(v668); let l = words1(splat(v669 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v670; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v673 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(8 * r))));
							v674 = v673;
							v675 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(8 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v675.0[r], v674.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v678 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(8 * r))));
							{ let v = v678; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v680 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(8 * r))));
							{ let v = v680; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v682 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(8 * r))));
							v683 = v682;
							v685 = { let v = words1(v683); let l = words1(splat(v669 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v685; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v688 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(8 * r))));
							v689 = v688;
							v690 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(8 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v690.0[r], v689.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							if v132 {
								v700 = v657.wrapping_shr(1u32 as u32);
								if v132 {
									if ((v700 > 0u32)) {
										v657 = v700;
										continue 'l55;
									} else {
										break 'b50;
									}
								} else {
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
					} else {
						break 'b50;
					}
				} else {
					break 'b50;
				}
			}
			if v141 {
				v708 = mul_r(splat(2u32 as u32), v135);
				v711 = add64(splat64(v33 as u64), mul64(cat_w(v708, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v712 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(8 * r))));
				{ let i = words1(v708); stj_u32(v140, v712, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v714 = add_r(v708, splat(1u32 as u32));
				v717 = add64(splat64(v33 as u64), mul64(cat_w(v714, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v718 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(8 * r))));
				{ let i = words1(v714); stj_u32(v140, v718, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

/// `predictForestKernel`'s region 1 (Split(648, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b501fef4cdff7b6(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v13: R<1>;
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v658: R<1>;
	let mut v663: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v672: u32;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v692: R<1>;
	let mut v697: R<1>;
	let mut v677: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v708: u32;
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v66 = (st.add(48) as *const u32).read_unaligned();
	v105 = (st.add(64) as *const u32).read_unaligned();
	v107 = (st.add(80) as *const R<1>).read_unaligned();
	v108 = (st.add(112) as *const R<1>).read_unaligned();
	v116 = (st.add(144) as *const R<1>).read_unaligned();
	v117 = (st.add(176) as *const R<1>).read_unaligned();
	v119 = (st.add(208) as *const R<1>).read_unaligned();
	v120 = (st.add(240) as *const bool).read_unaligned();
	v126 = (st.add(256) as *const R<1>).read_unaligned();
	v127 = (st.add(288) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v120 {
			v658 = mul_r(splat(2u32 as u32), v116);
			{ let i = words1(v658); stj_u32(v119, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v663 = add_r(v658, splat(1u32 as u32));
			{ let i = words1(v663); stj_u32(v119, v127, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
							v681 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v677.0[r], v655.0[r])));
							v682 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v673.0[r], v681.0[r])));
							v683 = add_r(v677, splat(1u32 as u32));
							v687 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v683.0[r], v655.0[r])));
							v688 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v674.0[r], v687.0[r])));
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
			{ let i = words1(v692); stj_u32(v655, v690, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v697 = add_r(v692, splat(1u32 as u32));
			{ let i = words1(v697); stj_u32(v655, v691, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

