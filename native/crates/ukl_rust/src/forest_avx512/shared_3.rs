//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `predictForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b19074dfc14866b(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v623: R<1>;
	let mut v398: bool;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v407: R<2>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: u32;
	let mut v415: R<1>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v416: bool;
	let mut v430: bool;
	let mut v418: R<1>;
	let mut v196: u64;
	let mut v198: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: f32;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v597: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v210: u64;
	let mut v212: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v445: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v463: R<1>;
	let mut v468: R<1>;
	let mut v473: R<1>;
	let mut v478: R<1>;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v619: R<1>;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v503: R<1>;
	let mut v507: R<1>;
	let mut v512: R<1>;
	let mut v517: R<1>;
	let mut v522: R<1>;
	let mut v527: R<1>;
	let mut v532: R<1>;
	let mut v537: R<1>;
	let mut v542: R<1>;
	let mut v546: R<1>;
	let mut v551: R<2>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v561: R<2>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v571: R<1>;
	let mut v577: R<1>;
	let mut v580: R<1>;
	let mut v238: u64;
	let mut v240: u32;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v583: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v592: u32;
	let mut v252: u64;
	let mut v254: u32;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v277: u64;
	let mut v279: u32;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v319: u64;
	let mut v321: u32;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v333: u64;
	let mut v335: u32;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v347: u64;
	let mut v349: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v361: u64;
	let mut v363: u32;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v375: u64;
	let mut v377: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v391: R<1>;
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
		v107 = { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v108 = { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = { let w0 = words1(v110); let w1 = words1(splat(v111 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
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
							v158 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v154, ((v156 as u16)), v114);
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
							v172 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v168, ((v170 as u16)), v114);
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
							v186 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v182, ((v184 as u16)), v114);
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
							v200 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v196, ((v198 as u16)), v114);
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
							v214 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v210, ((v212 as u16)), v114);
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
							v228 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v224, ((v226 as u16)), v114);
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
							v242 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v238, ((v240 as u16)), v114);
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
							v256 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v252, ((v254 as u16)), v114);
							v257 = v256;
							v260 = v257;
							break 'b71;
						} else {
							v260 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v262 = orr_r(v162, R([{ let r = 0usize; vshlq_u32(v176.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v264 = orr_r(v190, R([{ let r = 0usize; vshlq_u32(v204.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v266 = orr_r(v218, R([{ let r = 0usize; vshlq_u32(v232.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v268 = orr_r(v246, R([{ let r = 0usize; vshlq_u32(v260.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					if ((!v121)) {
						'b76: {
							if ((8u32 < v62)) {
								v277 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v279 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v281 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v277, ((v279 as u16)), v114);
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
								v295 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v291, ((v293 as u16)), v114);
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
								v309 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v305, ((v307 as u16)), v114);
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
								v323 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v319, ((v321 as u16)), v114);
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
								v337 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v333, ((v335 as u16)), v114);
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
								v351 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v347, ((v349 as u16)), v114);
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
								v365 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v361, ((v363 as u16)), v114);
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
								v379 = if41e907cff3e99b8(cx, fp.wrapping_add(24576), v118, v375, ((v377 as u16)), v114);
								v380 = v379;
								v383 = v380;
								break 'b97;
							} else {
								v383 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v385 = orr_r(v285, R([{ let r = 0usize; vshlq_u32(v299.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
						v387 = orr_r(v313, R([{ let r = 0usize; vshlq_u32(v327.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
						v389 = orr_r(v341, R([{ let r = 0usize; vshlq_u32(v355.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
						v391 = orr_r(v369, R([{ let r = 0usize; vshlq_u32(v383.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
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
			v144 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v140.0[r], v118.0[r]) }]);
			v148 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v112.0[r], v118.0[r]) }]);
			v149 = add_r(v148, v108);
			(v393, v394, v395, v396, v397) = (v118, v149, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v398 = any(&v393);
				if v398 {
					v401 = clt_r(v394, v144);
					v402 = and_r(v393, v401);
					v403 = any(&v402);
					if v403 {
						v407 = mul64(cat_w(v394, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v409 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v394.0[r], v402.0[r]) }]);
						v410 = v409;
						(v413, v414, v415) = (v402, 0u32, v410);
						'l32: loop {
							'b40: {
								v416 = any(&v413);
								if v416 {
									'b42: {
										v430 = (v414 < v64);
										if v430 {
											v435 = bsl_r(v413, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v415.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v430 { u32::MAX } else { 0 }));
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
											v445 = R([{ let r = 0usize; vshlq_u32(v415.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]);
											v449 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v445.0[r], v440.0[r]) }]);
											v450 = add_r(v445, splat(1u32 as u32));
											v454 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v450.0[r], v440.0[r]) }]);
											v455 = and_r(v449, splat(65535u32 as u32));
											v456 = R([{ let r = 0usize; vshlq_u32(v449.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
											if v121 {
												v459 = R([{ let r = 0usize; vshlq_u32(v455.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
												v463 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v459, splat(0u32 as u32)), splat(1))), v132);
												v468 = orr_r(v463, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v459, splat(1u32 as u32)), splat(1))), v133));
												v473 = orr_r(v468, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v459, splat(2u32 as u32)), splat(1))), v134));
												v478 = orr_r(v473, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v459, splat(3u32 as u32)), splat(1))), v135));
												v482 = and_r(R([{ let r = 0usize; vshlq_u32(v478.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v455, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
												v485 = v482;
												break 'b57;
											} else {
												if v122 {
													v503 = R([{ let r = 0usize; vshlq_u32(v455.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
													v507 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(0u32 as u32)), splat(1))), v132);
													v512 = orr_r(v507, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(1u32 as u32)), splat(1))), v133));
													v517 = orr_r(v512, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(2u32 as u32)), splat(1))), v134));
													v522 = orr_r(v517, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(3u32 as u32)), splat(1))), v135));
													v527 = orr_r(v522, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(4u32 as u32)), splat(1))), v136));
													v532 = orr_r(v527, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(5u32 as u32)), splat(1))), v137));
													v537 = orr_r(v532, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(6u32 as u32)), splat(1))), v138));
													v542 = orr_r(v537, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v503, splat(7u32 as u32)), splat(1))), v139));
													v546 = and_r(R([{ let r = 0usize; vshlq_u32(v542.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v455, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
													v485 = v546;
													break 'b57;
												} else {
													v551 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v455, splat(v68 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v555 = i43d333dc3a45650c(cx, fp.wrapping_add(24576), v440, v551, and_r(and_r(R([{ let r = 0usize; vshlq_u32(v449.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(0xffff)), v114);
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
											v497 = cne_r(orr_r(v490, and_r(v493, and_r(v492, splat(1)))), R([vdupq_n_u32(0); 1]));
											v499 = ceq_r(v456, splat(2u32 as u32));
											v500 = and_r(v440, v499);
											v501 = any(&v500);
											if v501 {
												v561 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v454, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v563 = and_r(v485, splat(0xffff));
												v564 = clt_r(v563, splat(512u32 as u32));
												v565 = v564;
												v566 = and_r(v500, v565);
												v571 = lda_u32(add64(v561, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v563.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v566);
												v577 = bsl_r(v500, and_r(v564, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v571.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v563, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v497);
												v580 = v577;
												break 'b65;
											} else {
												v580 = v497;
												break 'b65;
											}
										}
										v583 = add_r(v445, sub_r(splat(3u32 as u32), and_r(v580, splat(1))));
										v587 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v583.0[r], v440.0[r]) }]);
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
								v421 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v419.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
								v422 = and_r(v402, v421);
								v423 = f32::from_bits(2143289344u32 as u32);
								v424 = bsl_r(v422, splat(v423.to_bits()), v396);
								v425 = bsl_r(v422, splat(v423.to_bits()), v397);
								v426 = orr_r(v395, v422);
								v427 = bic_r(v402, v426);
								v428 = any(&v427);
								if v428 {
									v597 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v419, splat((1i64 as i32) as u32)));
									v599 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v394.0[r], v427.0[r]) }]);
									v600 = mul_r(splat(2u32 as u32), v597);
									v604 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v600.0[r], v427.0[r]) }]);
									v605 = R([{ let r = 0usize; vfmaq_f32_bits(v599.0[r], v604.0[r], v425.0[r]) }]);
									v606 = bsl_r(v427, v605, v425);
									v607 = add_r(v600, splat(1u32 as u32));
									v611 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v607.0[r], v427.0[r]) }]);
									v612 = R([{ let r = 0usize; vfmaq_f32_bits(v599.0[r], v611.0[r], v424.0[r]) }]);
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
	(st.add(576) as *mut u32).write_unaligned(v66);
	(st.add(592) as *mut u32).write_unaligned(v105);
	(st.add(608) as *mut R<1>).write_unaligned(v107);
	(st.add(672) as *mut R<1>).write_unaligned(v108);
	(st.add(736) as *mut R<1>).write_unaligned(v116);
	(st.add(800) as *mut R<1>).write_unaligned(v117);
	(st.add(864) as *mut R<1>).write_unaligned(v118);
	(st.add(928) as *mut bool).write_unaligned(v119);
	(st.add(944) as *mut R<1>).write_unaligned(v125);
	(st.add(1008) as *mut R<1>).write_unaligned(v126);
	return 1;
}

/// `rootWeightsBatchKernel`'s region 1 (Split(156, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d42498328b07eff(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v79: u64;
	let mut v58: R<1>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v164: u64;
	let mut v165: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v1 = (st.add(16) as *const R<1>).read_unaligned();
	v79 = (st.add(80) as *const u64).read_unaligned();
	v158 = ceq_r(v58, splat(0u32 as u32));
	v159 = and_r(v1, v158);
	v160 = any(&v159);
	if v160 {
		v164 = v7.wrapping_add((((v57 as u64)).wrapping_mul(12u64)));
		v165 = v79.wrapping_add(0u64);
		core::ptr::copy((v165 as u64) as *const u8, (v164 as u64) as *mut u8, 12);
		return 4294967295;
	} else {
		return 4294967295;
	}
}

/// `predictValuesForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f23250085705f59(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v22: R<1>;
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
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v43: R<1>;
	let mut v66: bool;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v91: u32;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v95: u32;
	let mut v100: u32;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v343: bool;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v1358: R<1>;
	let mut v1359: R<1>;
	let mut v1360: R<1>;
	let mut v1361: R<1>;
	let mut v1362: R<1>;
	let mut v1363: R<1>;
	let mut v1355: R<1>;
	let mut v1356: R<1>;
	let mut v359: R<2>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v364: R<2>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<2>;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v1364: bool;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v389: bool;
	let mut v1182: R<1>;
	let mut v1183: R<1>;
	let mut v1184: bool;
	let mut v1367: R<1>;
	let mut v1368: R<1>;
	let mut v1369: bool;
	let mut v1599: R<1>;
	let mut v1604: R<1>;
	let mut v402: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1373: R<2>;
	let mut v1375: R<1>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v406: R<1>;
	let mut v409: R<1>;
	let mut v399: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v1195: bool;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v411: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v705: bool;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1200: bool;
	let mut v1378: R<1>;
	let mut v1379: R<1>;
	let mut v1380: R<1>;
	let mut v1381: R<1>;
	let mut v1382: i32;
	let mut v1393: R<1>;
	let mut v1394: bool;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v421: R<1>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: u64;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v710: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: bool;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v1204: R<2>;
	let mut v1206: R<1>;
	let mut v1209: R<1>;
	let mut v1210: i32;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1384: R<1>;
	let mut v1385: R<1>;
	let mut v1386: R<1>;
	let mut v1387: R<1>;
	let mut v1388: R<1>;
	let mut v1389: bool;
	let mut v1554: R<1>;
	let mut v1555: R<1>;
	let mut v1556: f32;
	let mut v1557: R<1>;
	let mut v1558: R<1>;
	let mut v1559: R<1>;
	let mut v1560: R<1>;
	let mut v1561: R<1>;
	let mut v1562: bool;
	let mut v1565: R<1>;
	let mut v1566: R<1>;
	let mut v1567: R<1>;
	let mut v462: R<2>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v472: R<1>;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v719: R<1>;
	let mut v721: R<2>;
	let mut v723: R<2>;
	let mut v724: u64;
	let mut v726: R<2>;
	let mut v727: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v739: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v748: R<1>;
	let mut v753: R<1>;
	let mut v754: bool;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v1213: bool;
	let mut v1404: R<1>;
	let mut v1406: R<2>;
	let mut v1408: R<2>;
	let mut v1409: u64;
	let mut v1411: R<2>;
	let mut v1412: R<1>;
	let mut v1414: R<1>;
	let mut v1415: R<1>;
	let mut v1416: R<1>;
	let mut v1419: R<1>;
	let mut v1420: R<1>;
	let mut v1575: R<1>;
	let mut v1577: R<1>;
	let mut v1578: R<1>;
	let mut v1582: R<2>;
	let mut v1585: R<1>;
	let mut v1586: R<1>;
	let mut v1587: R<1>;
	let mut v1591: R<1>;
	let mut v1592: R<1>;
	let mut v1593: R<1>;
	let mut v1568: R<1>;
	let mut v1569: R<1>;
	let mut v1570: bool;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v489: R<1>;
	let mut v491: R<1>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v760: R<2>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v770: R<1>;
	let mut v776: R<1>;
	let mut v779: R<1>;
	let mut v798: bool;
	let mut v1229: u32;
	let mut v1230: bool;
	let mut v1215: R<1>;
	let mut v1216: R<1>;
	let mut v1422: R<1>;
	let mut v1426: R<1>;
	let mut v1431: R<1>;
	let mut v1436: R<1>;
	let mut v1441: R<1>;
	let mut v1445: R<1>;
	let mut v1492: R<1>;
	let mut v1447: R<1>;
	let mut v1451: R<1>;
	let mut v1456: R<1>;
	let mut v1461: R<1>;
	let mut v1466: R<1>;
	let mut v1471: R<1>;
	let mut v1476: R<1>;
	let mut v1481: R<1>;
	let mut v1486: R<1>;
	let mut v1490: R<1>;
	let mut v1596: R<1>;
	let mut v530: R<2>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v540: R<1>;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: bool;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: bool;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v1234: R<1>;
	let mut v1237: R<1>;
	let mut v1217: R<1>;
	let mut v1219: R<1>;
	let mut v1220: R<1>;
	let mut v1221: f32;
	let mut v1222: R<1>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1227: bool;
	let mut v1494: R<1>;
	let mut v1495: R<1>;
	let mut v1496: R<1>;
	let mut v1498: R<1>;
	let mut v1499: bool;
	let mut v1544: i32;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v791: R<1>;
	let mut v812: R<1>;
	let mut v814: R<2>;
	let mut v816: R<2>;
	let mut v817: u64;
	let mut v819: R<2>;
	let mut v820: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v832: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v846: R<1>;
	let mut v847: bool;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1240: bool;
	let mut v1322: R<1>;
	let mut v1324: R<1>;
	let mut v1325: R<1>;
	let mut v1329: R<2>;
	let mut v1332: R<1>;
	let mut v1333: R<1>;
	let mut v1334: R<1>;
	let mut v1338: R<1>;
	let mut v1339: R<1>;
	let mut v1340: R<1>;
	let mut v1343: R<1>;
	let mut v1344: R<1>;
	let mut v1502: R<1>;
	let mut v1503: R<1>;
	let mut v1504: R<1>;
	let mut v1506: R<1>;
	let mut v1507: bool;
	let mut v1510: R<1>;
	let mut v598: R<2>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v608: R<1>;
	let mut v614: R<1>;
	let mut v617: R<1>;
	let mut v853: R<2>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v863: R<1>;
	let mut v869: R<1>;
	let mut v872: R<1>;
	let mut v891: bool;
	let mut v1243: R<1>;
	let mut v1245: R<2>;
	let mut v1247: R<2>;
	let mut v1248: u64;
	let mut v1250: R<2>;
	let mut v1251: R<1>;
	let mut v1253: R<1>;
	let mut v1254: R<1>;
	let mut v1255: R<1>;
	let mut v1257: R<1>;
	let mut v1258: R<1>;
	let mut v1259: R<1>;
	let mut v1263: R<1>;
	let mut v1265: R<1>;
	let mut v1266: R<1>;
	let mut v1267: R<1>;
	let mut v1269: R<1>;
	let mut v1270: R<1>;
	let mut v1272: R<1>;
	let mut v1277: R<1>;
	let mut v1278: bool;
	let mut v1345: R<1>;
	let mut v1346: R<1>;
	let mut v1347: bool;
	let mut v1523: R<2>;
	let mut v1525: R<1>;
	let mut v1526: R<1>;
	let mut v1527: R<1>;
	let mut v1528: R<1>;
	let mut v1533: R<1>;
	let mut v1539: R<1>;
	let mut v1511: R<1>;
	let mut v1512: R<1>;
	let mut v1513: R<1>;
	let mut v1518: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v625: R<1>;
	let mut v627: R<1>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v633: R<2>;
	let mut v634: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v655: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v896: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: bool;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v1284: R<2>;
	let mut v1286: R<1>;
	let mut v1287: R<1>;
	let mut v1288: R<1>;
	let mut v1289: R<1>;
	let mut v1294: R<1>;
	let mut v1300: R<1>;
	let mut v1303: R<1>;
	let mut v1350: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v666: R<2>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v676: R<1>;
	let mut v682: R<1>;
	let mut v685: R<1>;
	let mut v884: R<1>;
	let mut v905: R<1>;
	let mut v907: R<2>;
	let mut v909: R<2>;
	let mut v910: u64;
	let mut v912: R<2>;
	let mut v913: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v934: R<1>;
	let mut v939: R<1>;
	let mut v940: bool;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v1304: R<1>;
	let mut v1305: R<1>;
	let mut v1306: R<1>;
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v1313: bool;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v946: R<2>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v956: R<1>;
	let mut v962: R<1>;
	let mut v965: R<1>;
	let mut v984: bool;
	let mut v1316: i32;
	let mut v698: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: bool;
	let mut v1006: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: bool;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v977: R<1>;
	let mut v1015: R<1>;
	let mut v1017: R<2>;
	let mut v1019: R<2>;
	let mut v1020: u64;
	let mut v1022: R<2>;
	let mut v1023: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1035: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v1044: R<1>;
	let mut v1049: R<1>;
	let mut v1050: bool;
	let mut v988: R<1>;
	let mut v990: R<1>;
	let mut v992: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: f32;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: bool;
	let mut v1056: R<2>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1066: R<1>;
	let mut v1072: R<1>;
	let mut v1075: R<1>;
	let mut v1091: R<1>;
	let mut v1093: R<1>;
	let mut v1095: R<1>;
	let mut v1097: R<1>;
	let mut v1100: R<1>;
	let mut v1104: R<2>;
	let mut v1107: R<1>;
	let mut v1111: R<2>;
	let mut v1114: R<1>;
	let mut v1118: R<2>;
	let mut v1121: R<1>;
	let mut v1125: R<2>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1163: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: bool;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1176: bool;
	let mut v1087: R<1>;
	let mut v1178: R<1>;
	'b5: {
		v22 = k;
		v23 = (*cx.argv.add(0) as u64);
		v24 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v43 = R([vdupq_n_u32(0); 1]);
		v66 = false;
		v68 = (((v23 as u64)) as *const u32).read_unaligned();
		v70 = (((v23.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v23.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v74 = (((v23.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v77 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v81 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v77 >= v81)) {
				return;
			} else {
				v86 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v91 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v86 >= v91)) {
					return;
				} else {
					v95 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v100 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v95 >= v100)) {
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
	v105 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v106 = iota(cx.lid0);
	v107 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v108 = and_r(v106, splat(0xffff));
	v111 = v105.wrapping_mul(((((v107 as u16)) as u32)));
	v113 = add_r(splat(v111 as u32), v108);
	v115 = (((v24.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v116 = v68.checked_div(v70).unwrap_or(0);
	v117 = bsl_r(v22, { let w0 = words1(v113); let w1 = words1(splat(v116 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
	v119 = sub_r(v113, mul_r(v117, splat(v116 as u32)));
	v120 = cge_r(v113, splat(v68 as u32));
	v123 = orr_r(v120, cge_r(v119, splat(v115 as u32)));
	v124 = and_r(v22, v123);
	v125 = bic_r(v22, v124);
	v126 = any(&v125);
	if v126 {
		'b14: {
			v129 = add_r(mul_r(v119, splat(v70 as u32)), v117);
			v130 = (v72 <= 8u32);
			if ((0u32 < v72)) {
				v135 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(0u64), v119);
				v138 = v135;
				break 'b14;
			} else {
				v138 = splat(0u32 as u32);
				break 'b14;
			}
		}
		'b17: {
			if ((1u32 < v72)) {
				v142 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(32u64), v119);
				v145 = v142;
				break 'b17;
			} else {
				v145 = splat(0u32 as u32);
				break 'b17;
			}
		}
		'b20: {
			if ((2u32 < v72)) {
				v149 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(64u64), v119);
				v152 = v149;
				break 'b20;
			} else {
				v152 = splat(0u32 as u32);
				break 'b20;
			}
		}
		'b23: {
			if ((3u32 < v72)) {
				v156 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(96u64), v119);
				v159 = v156;
				break 'b23;
			} else {
				v159 = splat(0u32 as u32);
				break 'b23;
			}
		}
		'b26: {
			if ((4u32 < v72)) {
				v163 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(128u64), v119);
				v166 = v163;
				break 'b26;
			} else {
				v166 = splat(0u32 as u32);
				break 'b26;
			}
		}
		'b29: {
			if ((5u32 < v72)) {
				v170 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(160u64), v119);
				v173 = v170;
				break 'b29;
			} else {
				v173 = splat(0u32 as u32);
				break 'b29;
			}
		}
		'b32: {
			if ((6u32 < v72)) {
				v177 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(192u64), v119);
				v180 = v177;
				break 'b32;
			} else {
				v180 = splat(0u32 as u32);
				break 'b32;
			}
		}
		'b35: {
			if ((7u32 < v72)) {
				v184 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(224u64), v119);
				v187 = v184;
				break 'b35;
			} else {
				v187 = splat(0u32 as u32);
				break 'b35;
			}
		}
		'b38: {
			if v130 {
				v197 = bsl_r(v125, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v138, v145), v152), v159), v166), v173), v180), v187), splat(256u32 as u32)), splat(if v130 { u32::MAX } else { 0 }));
				v200 = v197;
				break 'b38;
			} else {
				v200 = splat(if v130 { u32::MAX } else { 0 });
				break 'b38;
			}
		}
		'b43: {
			v201 = v200;
			v202 = and_r(v125, v201);
			v203 = bic_r(v125, v201);
			v205 = orr_r(v138, R([{ let r = 0usize; vshlq_u32(v145.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
			v207 = orr_r(v205, R([{ let r = 0usize; vshlq_u32(v152.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
			v210 = bsl_r(v202, orr_r(v207, R([{ let r = 0usize; vshlq_u32(v159.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
			v212 = orr_r(v166, R([{ let r = 0usize; vshlq_u32(v173.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
			v214 = orr_r(v212, R([{ let r = 0usize; vshlq_u32(v180.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
			v217 = bsl_r(v202, orr_r(v214, R([{ let r = 0usize; vshlq_u32(v187.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
			v218 = any(&v203);
			if v218 {
				v222 = bsl_r(v203, orr_r(v138, R([{ let r = 0usize; vshlq_u32(v145.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v225 = bsl_r(v203, orr_r(v152, R([{ let r = 0usize; vshlq_u32(v159.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v228 = bsl_r(v203, orr_r(v166, R([{ let r = 0usize; vshlq_u32(v173.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v231 = bsl_r(v203, orr_r(v180, R([{ let r = 0usize; vshlq_u32(v187.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				if ((!v130)) {
					'b48: {
						if ((8u32 < v72)) {
							v258 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(256u64), v119);
							v261 = v258;
							break 'b48;
						} else {
							v261 = splat(0u32 as u32);
							break 'b48;
						}
					}
					'b57: {
						if ((9u32 < v72)) {
							v265 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(288u64), v119);
							v268 = v265;
							break 'b57;
						} else {
							v268 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b72: {
						if ((10u32 < v72)) {
							v272 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(320u64), v119);
							v275 = v272;
							break 'b72;
						} else {
							v275 = splat(0u32 as u32);
							break 'b72;
						}
					}
					'b87: {
						if ((11u32 < v72)) {
							v279 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(352u64), v119);
							v282 = v279;
							break 'b87;
						} else {
							v282 = splat(0u32 as u32);
							break 'b87;
						}
					}
					'b106: {
						if ((12u32 < v72)) {
							v286 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(384u64), v119);
							v289 = v286;
							break 'b106;
						} else {
							v289 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b131: {
						if ((13u32 < v72)) {
							v293 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(416u64), v119);
							v296 = v293;
							break 'b131;
						} else {
							v296 = splat(0u32 as u32);
							break 'b131;
						}
					}
					'b158: {
						if ((14u32 < v72)) {
							v300 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(448u64), v119);
							v303 = v300;
							break 'b158;
						} else {
							v303 = splat(0u32 as u32);
							break 'b158;
						}
					}
					'b182: {
						if ((15u32 < v72)) {
							v307 = i0e3fe12d41620737(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(480u64), v119);
							v310 = v307;
							break 'b182;
						} else {
							v310 = splat(0u32 as u32);
							break 'b182;
						}
					}
					v313 = bsl_r(v203, orr_r(v261, R([{ let r = 0usize; vshlq_u32(v268.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v316 = bsl_r(v203, orr_r(v275, R([{ let r = 0usize; vshlq_u32(v282.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v319 = bsl_r(v203, orr_r(v289, R([{ let r = 0usize; vshlq_u32(v296.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v322 = bsl_r(v203, orr_r(v303, R([{ let r = 0usize; vshlq_u32(v310.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					(v235, v236, v237, v238, v239, v240, v241, v242) = (v222, v225, v228, v231, v313, v316, v319, v322);
					break 'b43;
				} else {
					(v235, v236, v237, v238, v239, v240, v241, v242) = (v222, v225, v228, v231, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b43;
				}
			} else {
				(v235, v236, v237, v238, v239, v240, v241, v242) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b43;
			}
		}
		'b50: {
			v246 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v117.0[r], v125.0[r]) }]);
			v247 = add_r(v117, splat(1u32 as u32));
			v251 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v247.0[r], v125.0[r]) }]);
			v252 = any(&v202);
			if v252 {
				(v329, v330, v331, v332, v333, v334, v335, v336, v337, v338, v339, v340, v341, v342) = (v202, v246, v43, splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()), splat(if false { u32::MAX } else { 0 }));
				'l49: loop {
					'b60: {
						v343 = any(&v329);
						if v343 {
							v351 = add_r(v330, splat(4u32 as u32));
							v353 = cle_r(v351, v251);
							v354 = and_r(v329, v353);
							v355 = any(&v354);
							if v355 {
								v359 = mul64(cat_w(v330, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v361 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v330.0[r], v354.0[r]) }]);
								v362 = add_r(v330, splat(1u32 as u32));
								v364 = mul64(cat_w(v362, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v366 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v362.0[r], v354.0[r]) }]);
								v367 = add_r(v330, splat(2u32 as u32));
								v369 = mul64(cat_w(v367, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v371 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v367.0[r], v354.0[r]) }]);
								v372 = add_r(v330, splat(3u32 as u32));
								v374 = mul64(cat_w(v372, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v376 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v372.0[r], v354.0[r]) }]);
								(v379, v380, v381, v382, v383, v384, v385, v386, v387, v388) = (v354, splat(0u32 as u32), v361, v366, v371, v376, v332, v333, v334, v335);
								'l65: loop {
									'b83: {
										v389 = any(&v379);
										if v389 {
											'b88: {
												v402 = (words1(clt_r(v380, splat(v74 as u32)))[first(&v379) & 15] != 0);
												if v402 {
													v406 = bsl_r(v379, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v381.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v402 { u32::MAX } else { 0 }));
													v409 = v406;
													break 'b88;
												} else {
													v409 = splat(if v402 { u32::MAX } else { 0 });
													break 'b88;
												}
											}
											v411 = and_r(v409, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v382.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v413 = and_r(v411, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v383.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v416 = and_r(v413, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v384.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v417 = and_r(v379, v416);
											v418 = any(&v417);
											if v418 {
												'b120: {
													v421 = mul_r(v381, splat(2u32 as u32));
													v423 = mul64(cat_w(v421, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v425 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v417, v421), 8);
													v426 = v29.wrapping_add(8u64);
													v428 = ld_u64((0u64.wrapping_add((v426 as u64))) as *const u8, ix_on(v417, v421), 8);
													v429 = lo::<1, 2>(v425);
													v431 = lo::<1, 2>(shr64(v425, (32u64 as u32) % 64));
													v432 = and_r(v429, splat(65535u32 as u32));
													v433 = R([{ let r = 0usize; vshlq_u32(v429.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
													v435 = clt_r(v432, splat(4u32 as u32));
													v436 = bic_r(v417, v435);
													v437 = bsl_r(v436, v217, v210);
													v441 = and_r(R([{ let r = 0usize; vshlq_u32(v437.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v432, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
													v443 = clt_r(v433, splat(2u32 as u32));
													v444 = and_r(v417, v443);
													v445 = bic_r(v417, v443);
													v447 = ceq_r(v433, splat(1u32 as u32));
													v448 = bic_r(v444, v447);
													v450 = and_r(clt_r(v441, v431), splat(1));
													v455 = bsl_r(v444, cne_r(bsl_r(v448, and_r(ceq_r(v441, v431), splat(1)), v450), R([vdupq_n_u32(0); 1])), v385);
													v456 = any(&v445);
													if v456 {
														v462 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v431, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v464 = and_r(v441, splat(0xffff));
														v465 = clt_r(v464, splat(512u32 as u32));
														v466 = v465;
														v467 = and_r(v445, v466);
														v472 = lda_u32(add64(v462, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v464.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v467);
														v478 = bsl_r(v445, and_r(v465, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v472.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v464, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v455);
														v481 = v478;
														break 'b120;
													} else {
														v481 = v455;
														break 'b120;
													}
												}
												'b145: {
													v482 = v481;
													v483 = bic_r(v417, v482);
													v484 = lo::<1, 2>(v428);
													v489 = bsl_r(v417, bsl_r(v483, (lo::<1, 2>(shr64(v428, (32u64 as u32) % 64))), v484), v381);
													v491 = mul_r(v382, splat(2u32 as u32));
													v493 = mul64(cat_w(v491, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v495 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v417, v491), 8);
													v497 = ld_u64((0u64.wrapping_add((v426 as u64))) as *const u8, ix_on(v417, v491), 8);
													v498 = lo::<1, 2>(v495);
													v500 = lo::<1, 2>(shr64(v495, (32u64 as u32) % 64));
													v501 = and_r(v498, splat(65535u32 as u32));
													v502 = R([{ let r = 0usize; vshlq_u32(v498.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
													v504 = clt_r(v501, splat(4u32 as u32));
													v505 = bic_r(v417, v504);
													v506 = bsl_r(v505, v217, v210);
													v510 = and_r(R([{ let r = 0usize; vshlq_u32(v506.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v501, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
													v512 = clt_r(v502, splat(2u32 as u32));
													v513 = and_r(v417, v512);
													v514 = bic_r(v417, v512);
													v516 = ceq_r(v502, splat(1u32 as u32));
													v517 = bic_r(v513, v516);
													v519 = and_r(clt_r(v510, v500), splat(1));
													v524 = bsl_r(v513, cne_r(bsl_r(v517, and_r(ceq_r(v510, v500), splat(1)), v519), R([vdupq_n_u32(0); 1])), v386);
													v525 = any(&v514);
													if v525 {
														v530 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v500, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v532 = and_r(v510, splat(0xffff));
														v533 = clt_r(v532, splat(512u32 as u32));
														v534 = v533;
														v535 = and_r(v514, v534);
														v540 = lda_u32(add64(v530, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v532.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v535);
														v546 = bsl_r(v514, and_r(v533, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v540.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v532, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v524);
														v549 = v546;
														break 'b145;
													} else {
														v549 = v524;
														break 'b145;
													}
												}
												'b174: {
													v550 = v549;
													v551 = bic_r(v417, v550);
													v552 = lo::<1, 2>(v497);
													v557 = bsl_r(v417, bsl_r(v551, (lo::<1, 2>(shr64(v497, (32u64 as u32) % 64))), v552), v382);
													v559 = mul_r(v383, splat(2u32 as u32));
													v561 = mul64(cat_w(v559, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v563 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v417, v559), 8);
													v565 = ld_u64((0u64.wrapping_add((v426 as u64))) as *const u8, ix_on(v417, v559), 8);
													v566 = lo::<1, 2>(v563);
													v568 = lo::<1, 2>(shr64(v563, (32u64 as u32) % 64));
													v569 = and_r(v566, splat(65535u32 as u32));
													v570 = R([{ let r = 0usize; vshlq_u32(v566.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
													v572 = clt_r(v569, splat(4u32 as u32));
													v573 = bic_r(v417, v572);
													v574 = bsl_r(v573, v217, v210);
													v578 = and_r(R([{ let r = 0usize; vshlq_u32(v574.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v569, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
													v580 = clt_r(v570, splat(2u32 as u32));
													v581 = and_r(v417, v580);
													v582 = bic_r(v417, v580);
													v584 = ceq_r(v570, splat(1u32 as u32));
													v585 = bic_r(v581, v584);
													v587 = and_r(clt_r(v578, v568), splat(1));
													v592 = bsl_r(v581, cne_r(bsl_r(v585, and_r(ceq_r(v578, v568), splat(1)), v587), R([vdupq_n_u32(0); 1])), v387);
													v593 = any(&v582);
													if v593 {
														v598 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v568, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v600 = and_r(v578, splat(0xffff));
														v601 = clt_r(v600, splat(512u32 as u32));
														v602 = v601;
														v603 = and_r(v582, v602);
														v608 = lda_u32(add64(v598, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v600.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v603);
														v614 = bsl_r(v582, and_r(v601, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v608.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v600, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v592);
														v617 = v614;
														break 'b174;
													} else {
														v617 = v592;
														break 'b174;
													}
												}
												'b191: {
													v618 = v617;
													v619 = bic_r(v417, v618);
													v620 = lo::<1, 2>(v565);
													v625 = bsl_r(v417, bsl_r(v619, (lo::<1, 2>(shr64(v565, (32u64 as u32) % 64))), v620), v383);
													v627 = mul_r(v384, splat(2u32 as u32));
													v629 = mul64(cat_w(v627, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v631 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v417, v627), 8);
													v633 = ld_u64((0u64.wrapping_add((v426 as u64))) as *const u8, ix_on(v417, v627), 8);
													v634 = lo::<1, 2>(v631);
													v636 = lo::<1, 2>(shr64(v631, (32u64 as u32) % 64));
													v637 = and_r(v634, splat(65535u32 as u32));
													v638 = R([{ let r = 0usize; vshlq_u32(v634.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
													v640 = clt_r(v637, splat(4u32 as u32));
													v641 = bic_r(v417, v640);
													v642 = bsl_r(v641, v217, v210);
													v646 = and_r(R([{ let r = 0usize; vshlq_u32(v642.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v637, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
													v648 = clt_r(v638, splat(2u32 as u32));
													v649 = and_r(v417, v648);
													v650 = bic_r(v417, v648);
													v652 = ceq_r(v638, splat(1u32 as u32));
													v653 = bic_r(v649, v652);
													v655 = and_r(clt_r(v646, v636), splat(1));
													v660 = bsl_r(v649, cne_r(bsl_r(v653, and_r(ceq_r(v646, v636), splat(1)), v655), R([vdupq_n_u32(0); 1])), v388);
													v661 = any(&v650);
													if v661 {
														v666 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v636, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v668 = and_r(v646, splat(0xffff));
														v669 = clt_r(v668, splat(512u32 as u32));
														v670 = v669;
														v671 = and_r(v650, v670);
														v676 = lda_u32(add64(v666, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v668.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v671);
														v682 = bsl_r(v650, and_r(v669, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v676.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v668, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v660);
														v685 = v682;
														break 'b191;
													} else {
														v685 = v660;
														break 'b191;
													}
												}
												v686 = v685;
												v687 = bic_r(v417, v686);
												v688 = lo::<1, 2>(v633);
												v693 = bsl_r(v417, bsl_r(v687, (lo::<1, 2>(shr64(v633, (32u64 as u32) % 64))), v688), v384);
												v694 = bic_r(v417, v124);
												v695 = any(&v694);
												if v695 {
													v698 = bsl_r(v694, add_r(v380, splat(1u32 as u32)), v380);
													(v379, v380, v381, v382, v383, v384, v385, v386, v387, v388) = (v694, v698, v489, v557, v625, v693, v481, v549, v617, v685);
													continue 'l65;
												} else {
													(v391, v392, v393, v394, v395, v396, v397, v398) = (v489, v557, v625, v693, v481, v549, v617, v685);
													break 'b83;
												}
											} else {
												(v391, v392, v393, v394, v395, v396, v397, v398) = (v381, v382, v383, v384, v385, v386, v387, v388);
												break 'b83;
											}
										} else {
											(v391, v392, v393, v394, v395, v396, v397, v398) = (v381, v382, v383, v384, v385, v386, v387, v388);
											break 'b83;
										}
									}
									v399 = bic_r(v354, v124);
									(v701, v702, v703, v704) = (v399, v380, v391, v336);
									'l89: loop {
										'b111: {
											v705 = any(&v701);
											if v705 {
												v710 = clt_r(v702, splat(v74 as u32));
												v713 = and_r(v710, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v703.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
												v714 = and_r(v701, v713);
												v715 = any(&v714);
												if v715 {
													'b134: {
														v719 = mul_r(v703, splat(2u32 as u32));
														v721 = mul64(cat_w(v719, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v723 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v714, v719), 8);
														v724 = v29.wrapping_add(8u64);
														v726 = ld_u64((0u64.wrapping_add((v724 as u64))) as *const u8, ix_on(v714, v719), 8);
														v727 = lo::<1, 2>(v723);
														v729 = lo::<1, 2>(shr64(v723, (32u64 as u32) % 64));
														v730 = and_r(v727, splat(65535u32 as u32));
														v731 = R([{ let r = 0usize; vshlq_u32(v727.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
														v733 = clt_r(v730, splat(4u32 as u32));
														v734 = bic_r(v714, v733);
														v735 = bsl_r(v734, v217, v210);
														v739 = and_r(R([{ let r = 0usize; vshlq_u32(v735.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v730, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
														v741 = clt_r(v731, splat(2u32 as u32));
														v742 = and_r(v714, v741);
														v743 = bic_r(v714, v741);
														v745 = ceq_r(v731, splat(1u32 as u32));
														v746 = bic_r(v742, v745);
														v748 = and_r(clt_r(v739, v729), splat(1));
														v753 = bsl_r(v742, cne_r(bsl_r(v746, and_r(ceq_r(v739, v729), splat(1)), v748), R([vdupq_n_u32(0); 1])), v704);
														v754 = any(&v743);
														if v754 {
															v760 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v729, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v762 = and_r(v739, splat(0xffff));
															v763 = clt_r(v762, splat(512u32 as u32));
															v764 = v763;
															v765 = and_r(v743, v764);
															v770 = lda_u32(add64(v760, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v762.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v765);
															v776 = bsl_r(v743, and_r(v763, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v770.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v762, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v753);
															v779 = v776;
															break 'b134;
														} else {
															v779 = v753;
															break 'b134;
														}
													}
													v780 = v779;
													v781 = bic_r(v714, v780);
													v782 = lo::<1, 2>(v726);
													v787 = bsl_r(v714, bsl_r(v781, (lo::<1, 2>(shr64(v726, (32u64 as u32) % 64))), v782), v703);
													v788 = bic_r(v714, v124);
													v789 = any(&v788);
													if v789 {
														v791 = add_r(v702, splat(1u32 as u32));
														(v701, v702, v703, v704) = (v788, v791, v787, v779);
														continue 'l89;
													} else {
														(v707, v708) = (v787, v779);
														break 'b111;
													}
												} else {
													(v707, v708) = (v703, v704);
													break 'b111;
												}
											} else {
												(v707, v708) = (v703, v704);
												break 'b111;
											}
										}
										(v794, v795, v796, v797) = (v399, v380, v392, v337);
										'l123: loop {
											'b150: {
												v798 = any(&v794);
												if v798 {
													v803 = clt_r(v795, splat(v74 as u32));
													v806 = and_r(v803, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v796.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
													v807 = and_r(v794, v806);
													v808 = any(&v807);
													if v808 {
														'b175: {
															v812 = mul_r(v796, splat(2u32 as u32));
															v814 = mul64(cat_w(v812, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
															v816 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v807, v812), 8);
															v817 = v29.wrapping_add(8u64);
															v819 = ld_u64((0u64.wrapping_add((v817 as u64))) as *const u8, ix_on(v807, v812), 8);
															v820 = lo::<1, 2>(v816);
															v822 = lo::<1, 2>(shr64(v816, (32u64 as u32) % 64));
															v823 = and_r(v820, splat(65535u32 as u32));
															v824 = R([{ let r = 0usize; vshlq_u32(v820.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
															v826 = clt_r(v823, splat(4u32 as u32));
															v827 = bic_r(v807, v826);
															v828 = bsl_r(v827, v217, v210);
															v832 = and_r(R([{ let r = 0usize; vshlq_u32(v828.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v823, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
															v834 = clt_r(v824, splat(2u32 as u32));
															v835 = and_r(v807, v834);
															v836 = bic_r(v807, v834);
															v838 = ceq_r(v824, splat(1u32 as u32));
															v839 = bic_r(v835, v838);
															v841 = and_r(clt_r(v832, v822), splat(1));
															v846 = bsl_r(v835, cne_r(bsl_r(v839, and_r(ceq_r(v832, v822), splat(1)), v841), R([vdupq_n_u32(0); 1])), v797);
															v847 = any(&v836);
															if v847 {
																v853 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v822, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v855 = and_r(v832, splat(0xffff));
																v856 = clt_r(v855, splat(512u32 as u32));
																v857 = v856;
																v858 = and_r(v836, v857);
																v863 = lda_u32(add64(v853, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v855.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v858);
																v869 = bsl_r(v836, and_r(v856, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v863.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v855, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v846);
																v872 = v869;
																break 'b175;
															} else {
																v872 = v846;
																break 'b175;
															}
														}
														v873 = v872;
														v874 = bic_r(v807, v873);
														v875 = lo::<1, 2>(v819);
														v880 = bsl_r(v807, bsl_r(v874, (lo::<1, 2>(shr64(v819, (32u64 as u32) % 64))), v875), v796);
														v881 = bic_r(v807, v124);
														v882 = any(&v881);
														if v882 {
															v884 = add_r(v795, splat(1u32 as u32));
															(v794, v795, v796, v797) = (v881, v884, v880, v872);
															continue 'l123;
														} else {
															(v800, v801) = (v880, v872);
															break 'b150;
														}
													} else {
														(v800, v801) = (v796, v797);
														break 'b150;
													}
												} else {
													(v800, v801) = (v796, v797);
													break 'b150;
												}
											}
											(v887, v888, v889, v890) = (v399, v380, v393, v338);
											'l163: loop {
												'b189: {
													v891 = any(&v887);
													if v891 {
														v896 = clt_r(v888, splat(v74 as u32));
														v899 = and_r(v896, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v889.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v900 = and_r(v887, v899);
														v901 = any(&v900);
														if v901 {
															'b199: {
																v905 = mul_r(v889, splat(2u32 as u32));
																v907 = mul64(cat_w(v905, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
																v909 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v900, v905), 8);
																v910 = v29.wrapping_add(8u64);
																v912 = ld_u64((0u64.wrapping_add((v910 as u64))) as *const u8, ix_on(v900, v905), 8);
																v913 = lo::<1, 2>(v909);
																v915 = lo::<1, 2>(shr64(v909, (32u64 as u32) % 64));
																v916 = and_r(v913, splat(65535u32 as u32));
																v917 = R([{ let r = 0usize; vshlq_u32(v913.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
																v919 = clt_r(v916, splat(4u32 as u32));
																v920 = bic_r(v900, v919);
																v921 = bsl_r(v920, v217, v210);
																v925 = and_r(R([{ let r = 0usize; vshlq_u32(v921.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v916, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
																v927 = clt_r(v917, splat(2u32 as u32));
																v928 = and_r(v900, v927);
																v929 = bic_r(v900, v927);
																v931 = ceq_r(v917, splat(1u32 as u32));
																v932 = bic_r(v928, v931);
																v934 = and_r(clt_r(v925, v915), splat(1));
																v939 = bsl_r(v928, cne_r(bsl_r(v932, and_r(ceq_r(v925, v915), splat(1)), v934), R([vdupq_n_u32(0); 1])), v890);
																v940 = any(&v929);
																if v940 {
																	v946 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v915, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v948 = and_r(v925, splat(0xffff));
																	v949 = clt_r(v948, splat(512u32 as u32));
																	v950 = v949;
																	v951 = and_r(v929, v950);
																	v956 = lda_u32(add64(v946, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v948.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v951);
																	v962 = bsl_r(v929, and_r(v949, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v956.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v948, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v939);
																	v965 = v962;
																	break 'b199;
																} else {
																	v965 = v939;
																	break 'b199;
																}
															}
															v966 = v965;
															v967 = bic_r(v900, v966);
															v968 = lo::<1, 2>(v912);
															v973 = bsl_r(v900, bsl_r(v967, (lo::<1, 2>(shr64(v912, (32u64 as u32) % 64))), v968), v889);
															v974 = bic_r(v900, v124);
															v975 = any(&v974);
															if v975 {
																v977 = add_r(v888, splat(1u32 as u32));
																(v887, v888, v889, v890) = (v974, v977, v973, v965);
																continue 'l163;
															} else {
																(v893, v894) = (v973, v965);
																break 'b189;
															}
														} else {
															(v893, v894) = (v889, v890);
															break 'b189;
														}
													} else {
														(v893, v894) = (v889, v890);
														break 'b189;
													}
												}
												(v980, v981, v982, v983) = (v399, v380, v394, v339);
												'l194: loop {
													'b206: {
														v984 = any(&v980);
														if v984 {
															v1006 = clt_r(v981, splat(v74 as u32));
															v1009 = and_r(v1006, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v982.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
															v1010 = and_r(v980, v1009);
															v1011 = any(&v1010);
															if v1011 {
																'b211: {
																	v1015 = mul_r(v982, splat(2u32 as u32));
																	v1017 = mul64(cat_w(v1015, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
																	v1019 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1010, v1015), 8);
																	v1020 = v29.wrapping_add(8u64);
																	v1022 = ld_u64((0u64.wrapping_add((v1020 as u64))) as *const u8, ix_on(v1010, v1015), 8);
																	v1023 = lo::<1, 2>(v1019);
																	v1025 = lo::<1, 2>(shr64(v1019, (32u64 as u32) % 64));
																	v1026 = and_r(v1023, splat(65535u32 as u32));
																	v1027 = R([{ let r = 0usize; vshlq_u32(v1023.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
																	v1029 = clt_r(v1026, splat(4u32 as u32));
																	v1030 = bic_r(v1010, v1029);
																	v1031 = bsl_r(v1030, v217, v210);
																	v1035 = and_r(R([{ let r = 0usize; vshlq_u32(v1031.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v1026, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
																	v1037 = clt_r(v1027, splat(2u32 as u32));
																	v1038 = and_r(v1010, v1037);
																	v1039 = bic_r(v1010, v1037);
																	v1041 = ceq_r(v1027, splat(1u32 as u32));
																	v1042 = bic_r(v1038, v1041);
																	v1044 = and_r(clt_r(v1035, v1025), splat(1));
																	v1049 = bsl_r(v1038, cne_r(bsl_r(v1042, and_r(ceq_r(v1035, v1025), splat(1)), v1044), R([vdupq_n_u32(0); 1])), v983);
																	v1050 = any(&v1039);
																	if v1050 {
																		v1056 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1025, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v1058 = and_r(v1035, splat(0xffff));
																		v1059 = clt_r(v1058, splat(512u32 as u32));
																		v1060 = v1059;
																		v1061 = and_r(v1039, v1060);
																		v1066 = lda_u32(add64(v1056, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v1058.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1061);
																		v1072 = bsl_r(v1039, and_r(v1059, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v1066.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1058, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v1049);
																		v1075 = v1072;
																		break 'b211;
																	} else {
																		v1075 = v1049;
																		break 'b211;
																	}
																}
																v1076 = v1075;
																v1077 = bic_r(v1010, v1076);
																v1078 = lo::<1, 2>(v1022);
																v1083 = bsl_r(v1010, bsl_r(v1077, (lo::<1, 2>(shr64(v1022, (32u64 as u32) % 64))), v1078), v982);
																v1084 = bic_r(v1010, v124);
																v1085 = any(&v1084);
																if v1085 {
																	v1087 = add_r(v981, splat(1u32 as u32));
																	(v980, v981, v982, v983) = (v1084, v1087, v1083, v1075);
																	continue 'l194;
																} else {
																	(v986, v987) = (v1083, v1075);
																	break 'b206;
																}
															} else {
																(v986, v987) = (v982, v983);
																break 'b206;
															}
														} else {
															(v986, v987) = (v982, v983);
															break 'b206;
														}
													}
													'b212: {
														v988 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v707.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
														v990 = orr_r(v988, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v800.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v992 = orr_r(v990, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v893.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v995 = orr_r(v992, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v986.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v996 = and_r(v399, v995);
														v997 = f32::from_bits(2143289344u32 as u32);
														v998 = bsl_r(v996, splat(v997.to_bits()), v340);
														v999 = bsl_r(v996, splat(v997.to_bits()), v341);
														v1000 = bsl_r(v996, splat(if true { u32::MAX } else { 0 }), v342);
														v1001 = orr_r(v331, v996);
														v1002 = bic_r(v399, v1001);
														v1003 = bic_r(v1002, v124);
														v1004 = any(&v1003);
														if v1004 {
															v1091 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v330.0[r], v1003.0[r]) }]);
															v1093 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v362.0[r], v1003.0[r]) }]);
															v1095 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v367.0[r], v1003.0[r]) }]);
															v1097 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v372.0[r], v1003.0[r]) }]);
															v1100 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v707, splat((1i64 as i32) as u32)));
															v1104 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1003, v1100), 8);
															v1107 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v800, splat((1i64 as i32) as u32)));
															v1111 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1003, v1107), 8);
															v1114 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v893, splat((1i64 as i32) as u32)));
															v1118 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1003, v1114), 8);
															v1121 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v986, splat((1i64 as i32) as u32)));
															v1125 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1003, v1121), 8);
															v1128 = ((lo::<1, 2>(v1104)));
															v1129 = R([{ let r = 0usize; vfmaq_f32_bits(v1091.0[r], v1128.0[r], v999.0[r]) }]);
															v1130 = bsl_r(v1003, v1129, v999);
															v1134 = ((lo::<1, 2>(shr64(v1104, (32u64 as u32) % 64))));
															v1135 = R([{ let r = 0usize; vfmaq_f32_bits(v1091.0[r], v1134.0[r], v998.0[r]) }]);
															v1136 = bsl_r(v1003, v1135, v998);
															v1139 = ((lo::<1, 2>(v1111)));
															v1140 = R([{ let r = 0usize; vfmaq_f32_bits(v1093.0[r], v1139.0[r], v1130.0[r]) }]);
															v1141 = bsl_r(v1003, v1140, v999);
															v1145 = ((lo::<1, 2>(shr64(v1111, (32u64 as u32) % 64))));
															v1146 = R([{ let r = 0usize; vfmaq_f32_bits(v1093.0[r], v1145.0[r], v1136.0[r]) }]);
															v1147 = bsl_r(v1003, v1146, v998);
															v1150 = ((lo::<1, 2>(v1118)));
															v1151 = R([{ let r = 0usize; vfmaq_f32_bits(v1095.0[r], v1150.0[r], v1141.0[r]) }]);
															v1152 = bsl_r(v1003, v1151, v999);
															v1156 = ((lo::<1, 2>(shr64(v1118, (32u64 as u32) % 64))));
															v1157 = R([{ let r = 0usize; vfmaq_f32_bits(v1095.0[r], v1156.0[r], v1147.0[r]) }]);
															v1158 = bsl_r(v1003, v1157, v998);
															v1161 = ((lo::<1, 2>(v1125)));
															v1162 = R([{ let r = 0usize; vfmaq_f32_bits(v1097.0[r], v1161.0[r], v1152.0[r]) }]);
															v1163 = bsl_r(v1003, v1162, v999);
															v1167 = ((lo::<1, 2>(shr64(v1125, (32u64 as u32) % 64))));
															v1168 = R([{ let r = 0usize; vfmaq_f32_bits(v1097.0[r], v1167.0[r], v1158.0[r]) }]);
															v1169 = bsl_r(v1003, v1168, v998);
															(v1172, v1173) = (v1169, v1163);
															break 'b212;
														} else {
															(v1172, v1173) = (v998, v999);
															break 'b212;
														}
													}
													v1174 = bic_r(v354, v1001);
													v1175 = bic_r(v1174, v124);
													v1176 = any(&v1175);
													if v1176 {
														v1178 = bsl_r(v1175, v351, v330);
														(v329, v330, v331, v332, v333, v334, v335, v336, v337, v338, v339, v340, v341, v342) = (v1175, v1178, v1001, v395, v396, v397, v398, v708, v801, v894, v987, v1172, v1173, v1000);
														continue 'l49;
													} else {
														(v345, v346, v347) = (v1000, v1172, v1173);
														break 'b60;
													}
												}
											}
										}
									}
								}
							} else {
								(v345, v346, v347) = (v342, v340, v341);
								break 'b60;
							}
						} else {
							(v345, v346, v347) = (v342, v340, v341);
							break 'b60;
						}
					}
					v348 = bic_r(v202, v124);
					v349 = any(&v348);
					if v349 {
						v1182 = ceq_r(v345, R([vdupq_n_u32(0); 1]));
						v1183 = and_r(v348, v1182);
						v1184 = any(&v1183);
						if v1184 {
							(v1189, v1190, v1191, v1192, v1193, v1194) = (v1183, v330, v43, splat(if v66 { u32::MAX } else { 0 }), v346, v347);
							'l84: loop {
								v1195 = any(&v1189);
								if v1195 {
									v1198 = clt_r(v1190, v251);
									v1199 = and_r(v1189, v1198);
									v1200 = any(&v1199);
									if v1200 {
										v1204 = mul64(cat_w(v1190, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
										v1206 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v1190.0[r], v1199.0[r]) }]);
										(v1209, v1210, v1211, v1212) = (v1199, (0i64 as i32), v1206, v1192);
										'l112: loop {
											'b139: {
												v1213 = any(&v1209);
												if v1213 {
													'b151: {
														v1229 = (v1210 as u32);
														v1230 = (v1229 < v74);
														if v1230 {
															v1234 = bsl_r(v1209, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1211.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v1230 { u32::MAX } else { 0 }));
															v1237 = v1234;
															break 'b151;
														} else {
															v1237 = splat(if v1230 { u32::MAX } else { 0 });
															break 'b151;
														}
													}
													v1238 = v1237;
													v1239 = and_r(v1209, v1238);
													v1240 = any(&v1239);
													if v1240 {
														'b190: {
															v1243 = mul_r(v1211, splat(2u32 as u32));
															v1245 = mul64(cat_w(v1243, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
															v1247 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1239, v1243), 8);
															v1248 = v29.wrapping_add(8u64);
															v1250 = ld_u64((0u64.wrapping_add((v1248 as u64))) as *const u8, ix_on(v1239, v1243), 8);
															v1251 = lo::<1, 2>(v1247);
															v1253 = lo::<1, 2>(shr64(v1247, (32u64 as u32) % 64));
															v1254 = and_r(v1251, splat(65535u32 as u32));
															v1255 = R([{ let r = 0usize; vshlq_u32(v1251.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
															v1257 = clt_r(v1254, splat(4u32 as u32));
															v1258 = bic_r(v1239, v1257);
															v1259 = bsl_r(v1258, v217, v210);
															v1263 = and_r(R([{ let r = 0usize; vshlq_u32(v1259.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v1254, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
															v1265 = clt_r(v1255, splat(2u32 as u32));
															v1266 = and_r(v1239, v1265);
															v1267 = bic_r(v1239, v1265);
															v1269 = ceq_r(v1255, splat(1u32 as u32));
															v1270 = bic_r(v1266, v1269);
															v1272 = and_r(clt_r(v1263, v1253), splat(1));
															v1277 = bsl_r(v1266, cne_r(bsl_r(v1270, and_r(ceq_r(v1263, v1253), splat(1)), v1272), R([vdupq_n_u32(0); 1])), v1212);
															v1278 = any(&v1267);
															if v1278 {
																v1284 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1253, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v1286 = and_r(v1263, splat(0xffff));
																v1287 = clt_r(v1286, splat(512u32 as u32));
																v1288 = v1287;
																v1289 = and_r(v1267, v1288);
																v1294 = lda_u32(add64(v1284, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v1286.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1289);
																v1300 = bsl_r(v1267, and_r(v1287, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v1294.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1286, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v1277);
																v1303 = v1300;
																break 'b190;
															} else {
																v1303 = v1277;
																break 'b190;
															}
														}
														v1304 = v1303;
														v1305 = bic_r(v1239, v1304);
														v1306 = lo::<1, 2>(v1250);
														v1311 = bsl_r(v1239, bsl_r(v1305, (lo::<1, 2>(shr64(v1250, (32u64 as u32) % 64))), v1306), v1211);
														v1312 = bic_r(v1239, v124);
														v1313 = any(&v1312);
														if v1313 {
															v1316 = (v1229.wrapping_add(1u32) as i32);
															(v1209, v1210, v1211, v1212) = (v1312, v1316, v1311, v1303);
															continue 'l112;
														} else {
															(v1215, v1216) = (v1311, v1303);
															break 'b139;
														}
													} else {
														(v1215, v1216) = (v1211, v1212);
														break 'b139;
													}
												} else {
													(v1215, v1216) = (v1211, v1212);
													break 'b139;
												}
											}
											'b166: {
												v1217 = bic_r(v1199, v124);
												v1219 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1215.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v1220 = and_r(v1217, v1219);
												v1221 = f32::from_bits(2143289344u32 as u32);
												v1222 = bsl_r(v1220, splat(v1221.to_bits()), v1193);
												v1223 = bsl_r(v1220, splat(v1221.to_bits()), v1194);
												v1224 = orr_r(v1191, v1220);
												v1225 = bic_r(v1217, v1224);
												v1226 = bic_r(v1225, v124);
												v1227 = any(&v1226);
												if v1227 {
													v1322 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v1215, splat((1i64 as i32) as u32)));
													v1324 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v1190.0[r], v1226.0[r]) }]);
													v1325 = v1322;
													v1329 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1226, v1325), 8);
													v1332 = ((lo::<1, 2>(v1329)));
													v1333 = R([{ let r = 0usize; vfmaq_f32_bits(v1324.0[r], v1332.0[r], v1223.0[r]) }]);
													v1334 = bsl_r(v1226, v1333, v1223);
													v1338 = ((lo::<1, 2>(shr64(v1329, (32u64 as u32) % 64))));
													v1339 = R([{ let r = 0usize; vfmaq_f32_bits(v1324.0[r], v1338.0[r], v1222.0[r]) }]);
													v1340 = bsl_r(v1226, v1339, v1222);
													(v1343, v1344) = (v1340, v1334);
													break 'b166;
												} else {
													(v1343, v1344) = (v1222, v1223);
													break 'b166;
												}
											}
											v1345 = bic_r(v1199, v1224);
											v1346 = bic_r(v1345, v124);
											v1347 = any(&v1346);
											if v1347 {
												v1350 = bsl_r(v1346, add_r(v1190, splat(1u32 as u32)), v1190);
												(v1189, v1190, v1191, v1192, v1193, v1194) = (v1346, v1350, v1224, v1216, v1343, v1344);
												continue 'l84;
											} else {
												(v326, v327) = (v1343, v1344);
												break 'b50;
											}
										}
									} else {
										(v326, v327) = (v1193, v1194);
										break 'b50;
									}
								} else {
									(v326, v327) = (v1193, v1194);
									break 'b50;
								}
							}
						} else {
							(v326, v327) = (v346, v347);
							break 'b50;
						}
					} else {
						(v326, v327) = (v346, v347);
						break 'b50;
					}
				}
			} else {
				(v326, v327) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b50;
			}
		}
		'b62: {
			if v218 {
				(v1358, v1359, v1360, v1361, v1362, v1363) = (v203, v246, v43, splat(if v66 { u32::MAX } else { 0 }), v326, v327);
				'l61: loop {
					v1364 = any(&v1358);
					if v1364 {
						v1367 = clt_r(v1359, v251);
						v1368 = and_r(v1358, v1367);
						v1369 = any(&v1368);
						if v1369 {
							'b94: {
								v1373 = mul64(cat_w(v1359, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v1375 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v1359.0[r], v1368.0[r]) }]);
								if v1369 {
									if ((0u32 < v74)) {
										(v1378, v1379, v1380, v1381, v1382) = (v1368, v1375, v43, v1361, (0i64 as i32));
										'l103: loop {
											'b128: {
												v1384 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v1379.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v1385 = and_r(v1378, v1384);
												v1386 = orr_r(v1380, v1385);
												v1387 = bic_r(v1378, v1386);
												v1388 = bic_r(v1387, v124);
												v1389 = any(&v1388);
												if v1389 {
													'b140: {
														v1404 = mul_r(v1379, splat(2u32 as u32));
														v1406 = mul64(cat_w(v1404, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v1408 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1388, v1404), 8);
														v1409 = v29.wrapping_add(8u64);
														v1411 = ld_u64((0u64.wrapping_add((v1409 as u64))) as *const u8, ix_on(v1388, v1404), 8);
														v1412 = lo::<1, 2>(v1408);
														v1414 = lo::<1, 2>(shr64(v1408, (32u64 as u32) % 64));
														v1415 = and_r(v1412, splat(65535u32 as u32));
														v1416 = R([{ let r = 0usize; vshlq_u32(v1412.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
														if v130 {
															v1422 = R([{ let r = 0usize; vshlq_u32(v1415.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
															v1426 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1422, splat(0u32 as u32)), splat(1))), v235);
															v1431 = orr_r(v1426, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1422, splat(1u32 as u32)), splat(1))), v236));
															v1436 = orr_r(v1431, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1422, splat(2u32 as u32)), splat(1))), v237));
															v1441 = orr_r(v1436, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1422, splat(3u32 as u32)), splat(1))), v238));
															v1445 = and_r(R([{ let r = 0usize; vshlq_u32(v1441.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v1415, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
															v1492 = v1445;
															break 'b140;
														} else {
															v1447 = R([{ let r = 0usize; vshlq_u32(v1415.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
															v1451 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1447, splat(0u32 as u32)), splat(1))), v235);
															v1456 = orr_r(v1451, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1447, splat(1u32 as u32)), splat(1))), v236));
															v1461 = orr_r(v1456, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1447, splat(2u32 as u32)), splat(1))), v237));
															v1466 = orr_r(v1461, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1447, splat(3u32 as u32)), splat(1))), v238));
															v1471 = orr_r(v1466, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1447, splat(4u32 as u32)), splat(1))), v239));
															v1476 = orr_r(v1471, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1447, splat(5u32 as u32)), splat(1))), v240));
															v1481 = orr_r(v1476, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1447, splat(6u32 as u32)), splat(1))), v241));
															v1486 = orr_r(v1481, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1447, splat(7u32 as u32)), splat(1))), v242));
															v1490 = and_r(R([{ let r = 0usize; vshlq_u32(v1486.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v1415, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
															v1492 = v1490;
															break 'b140;
														}
													}
													'b169: {
														v1494 = ceq_r(v1416, splat(1u32 as u32));
														v1495 = and_r(v1388, v1494);
														v1496 = bic_r(v1388, v1494);
														v1498 = bsl_r(v1495, clt_r(v1492, v1414), v1381);
														v1499 = any(&v1496);
														if v1499 {
															v1502 = ceq_r(v1416, splat(0u32 as u32));
															v1503 = and_r(v1496, v1502);
															v1504 = bic_r(v1496, v1502);
															v1506 = bsl_r(v1503, ceq_r(v1492, v1414), v1498);
															v1507 = any(&v1504);
															if v1507 {
																v1523 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1414, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v1525 = and_r(v1492, splat(0xffff));
																v1526 = clt_r(v1525, splat(512u32 as u32));
																v1527 = v1526;
																v1528 = and_r(v1504, v1527);
																v1533 = lda_u32(add64(v1523, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v1525.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1528);
																v1539 = bsl_r(v1504, and_r(v1526, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v1533.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1525, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v1506);
																v1510 = v1539;
																break 'b169;
															} else {
																v1510 = v1506;
																break 'b169;
															}
														} else {
															v1510 = v1498;
															break 'b169;
														}
													}
													v1511 = v1510;
													v1512 = bic_r(v1388, v1511);
													v1513 = lo::<1, 2>(v1411);
													v1518 = bsl_r(v1388, bsl_r(v1512, (lo::<1, 2>(shr64(v1411, (32u64 as u32) % 64))), v1513), v1379);
													(v1419, v1420) = (v1518, v1510);
													break 'b128;
												} else {
													(v1419, v1420) = (v1379, v1381);
													break 'b128;
												}
											}
											if v1389 {
												v1544 = ((((v1382 as u32)).wrapping_add(1u32)) as i32);
												if v1389 {
													if ((((v1544 as u32)) < v74)) {
														(v1378, v1379, v1380, v1381, v1382) = (v1388, v1419, v1386, v1420, v1544);
														continue 'l103;
													} else {
														(v1391, v1392) = (v1419, v1420);
														break 'b94;
													}
												} else {
													(v1391, v1392) = (v1419, v1420);
													break 'b94;
												}
											} else {
												(v1391, v1392) = (v1419, v1420);
												break 'b94;
											}
										}
									} else {
										(v1391, v1392) = (v1375, v1361);
										break 'b94;
									}
								} else {
									(v1391, v1392) = (v1375, v1361);
									break 'b94;
								}
							}
							'b117: {
								v1393 = bic_r(v1368, v124);
								v1394 = any(&v1393);
								if v1394 {
									v1554 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1391.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v1555 = and_r(v1393, v1554);
									v1556 = f32::from_bits(2143289344u32 as u32);
									v1557 = bsl_r(v1555, splat(v1556.to_bits()), v1362);
									v1558 = bsl_r(v1555, splat(v1556.to_bits()), v1363);
									v1559 = orr_r(v1360, v1555);
									v1560 = bic_r(v1393, v1559);
									v1561 = bic_r(v1560, v124);
									v1562 = any(&v1561);
									if v1562 {
										v1575 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v1391, splat((1i64 as i32) as u32)));
										v1577 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v1359.0[r], v1561.0[r]) }]);
										v1578 = v1575;
										v1582 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1561, v1578), 8);
										v1585 = ((lo::<1, 2>(v1582)));
										v1586 = R([{ let r = 0usize; vfmaq_f32_bits(v1577.0[r], v1585.0[r], v1558.0[r]) }]);
										v1587 = bsl_r(v1561, v1586, v1558);
										v1591 = ((lo::<1, 2>(shr64(v1582, (32u64 as u32) % 64))));
										v1592 = R([{ let r = 0usize; vfmaq_f32_bits(v1577.0[r], v1591.0[r], v1557.0[r]) }]);
										v1593 = bsl_r(v1561, v1592, v1557);
										(v1565, v1566, v1567) = (v1559, v1593, v1587);
										break 'b117;
									} else {
										(v1565, v1566, v1567) = (v1559, v1557, v1558);
										break 'b117;
									}
								} else {
									(v1565, v1566, v1567) = (v1360, v1362, v1363);
									break 'b117;
								}
							}
							v1568 = bic_r(v1368, v1565);
							v1569 = bic_r(v1568, v124);
							v1570 = any(&v1569);
							if v1570 {
								v1596 = add_r(v1359, splat(1u32 as u32));
								(v1358, v1359, v1360, v1361, v1362, v1363) = (v1569, v1596, v1565, v1392, v1566, v1567);
								continue 'l61;
							} else {
								(v1355, v1356) = (v1567, v1566);
								break 'b62;
							}
						} else {
							(v1355, v1356) = (v1363, v1362);
							break 'b62;
						}
					} else {
						(v1355, v1356) = (v1363, v1362);
						break 'b62;
					}
				}
			} else {
				(v1355, v1356) = (v327, v326);
				break 'b62;
			}
		}
		if v126 {
			v1599 = mul_r(splat(2u32 as u32), v129);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v1355, v1599, v125); for r in 0..1 { scatter_u32((0u64.wrapping_add((v35 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v1604 = add_r(v1599, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v1356, v1604, v125); for r in 0..1 { scatter_u32((0u64.wrapping_add((v35 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

