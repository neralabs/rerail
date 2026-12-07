//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w16::*;
use super::shared::*;

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn ia0213fb9888d3c61(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<4>;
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
	let mut v42: R<4>;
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
	let mut v105: R<4>;
	let mut v106: u32;
	let mut v107: R<4>;
	let mut v110: u32;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v116: u32;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: u32;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v130: bool;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v502: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v153: R<4>;
	let mut v156: R<4>;
	let mut v160: R<4>;
	let mut v163: R<4>;
	let mut v167: R<4>;
	let mut v170: R<4>;
	let mut v174: R<4>;
	let mut v177: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v188: R<4>;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v209: R<4>;
	let mut v213: R<4>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v288: bool;
	let mut v228: R<4>;
	let mut v231: R<4>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v293: bool;
	let mut v297: R<8>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v303: R<4>;
	let mut v304: u32;
	let mut v305: R<4>;
	let mut v235: R<4>;
	let mut v238: R<4>;
	let mut v306: bool;
	let mut v320: bool;
	let mut v308: R<4>;
	let mut v242: R<4>;
	let mut v245: R<4>;
	let mut v325: R<4>;
	let mut v328: R<4>;
	let mut v309: R<4>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v313: f32;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v317: R<4>;
	let mut v318: bool;
	let mut v329: R<4>;
	let mut v330: R<4>;
	let mut v331: bool;
	let mut v476: R<4>;
	let mut v478: R<4>;
	let mut v479: R<4>;
	let mut v483: R<4>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v492: R<4>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v249: R<4>;
	let mut v252: R<4>;
	let mut v335: R<4>;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v346: R<4>;
	let mut v349: R<4>;
	let mut v353: R<4>;
	let mut v358: R<4>;
	let mut v363: R<4>;
	let mut v368: R<4>;
	let mut v372: R<4>;
	let mut v419: R<4>;
	let mut v374: R<4>;
	let mut v378: R<4>;
	let mut v383: R<4>;
	let mut v388: R<4>;
	let mut v393: R<4>;
	let mut v398: R<4>;
	let mut v403: R<4>;
	let mut v408: R<4>;
	let mut v413: R<4>;
	let mut v417: R<4>;
	let mut v498: R<4>;
	let mut v256: R<4>;
	let mut v259: R<4>;
	let mut v420: R<4>;
	let mut v421: R<4>;
	let mut v422: R<4>;
	let mut v424: R<4>;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v431: R<4>;
	let mut v433: R<4>;
	let mut v434: R<4>;
	let mut v435: bool;
	let mut v440: R<8>;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v444: R<4>;
	let mut v445: R<4>;
	let mut v450: R<4>;
	let mut v456: R<4>;
	let mut v459: R<4>;
	let mut v263: R<4>;
	let mut v266: R<4>;
	let mut v462: R<4>;
	let mut v466: R<4>;
	let mut v469: R<4>;
	let mut v471: u32;
	let mut v270: R<4>;
	let mut v273: R<4>;
	let mut v275: R<4>;
	let mut v277: R<4>;
	let mut v279: R<4>;
	let mut v281: R<4>;
	'b5: {
		v19 = R([vdupq_n_u32(u32::MAX); 4]);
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
		v42 = R([vdupq_n_u32(0); 4]);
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
		v112 = { let w0 = words4(v111); let w1 = words4(splat(v110 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v113 = { let w0 = words4(v111); let w1 = words4(splat(v110 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = { let w0 = words4(v115); let w1 = words4(splat(v116 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v119 = sub_r(v115, mul_r(v117, splat(v116 as u32)));
		v121 = add_r(mul_r(v119, splat(v67 as u32)), v117);
		v123 = (((v21.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v124 = clt_r(v115, splat(v65 as u32));
		v126 = and_r(v124, clt_r(v119, splat(v123 as u32)));
		v127 = v126;
		v128 = any(&v127);
		if v128 {
			'b15: {
				v130 = (v69 <= 8u32);
				if ((0u32 < v69)) {
					v139 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(0u64), v119[0], v119[1], v119[2], v119[3]);
					v142 = v139;
					break 'b15;
				} else {
					v142 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				if ((1u32 < v69)) {
					v146 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(32u64), v119[0], v119[1], v119[2], v119[3]);
					v149 = v146;
					break 'b21;
				} else {
					v149 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v153 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(64u64), v119[0], v119[1], v119[2], v119[3]);
					v156 = v153;
					break 'b24;
				} else {
					v156 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v160 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(96u64), v119[0], v119[1], v119[2], v119[3]);
					v163 = v160;
					break 'b27;
				} else {
					v163 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v167 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(128u64), v119[0], v119[1], v119[2], v119[3]);
					v170 = v167;
					break 'b30;
				} else {
					v170 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v174 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(160u64), v119[0], v119[1], v119[2], v119[3]);
					v177 = v174;
					break 'b33;
				} else {
					v177 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v181 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(192u64), v119[0], v119[1], v119[2], v119[3]);
					v184 = v181;
					break 'b36;
				} else {
					v184 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v188 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(224u64), v119[0], v119[1], v119[2], v119[3]);
					v191 = v188;
					break 'b39;
				} else {
					v191 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v193 = orr_r(v142, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v149.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v195 = orr_r(v156, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v163.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v197 = orr_r(v170, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v199 = orr_r(v184, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v191.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				if ((!v130)) {
					'b45: {
						if ((8u32 < v69)) {
							v221 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(256u64), v119[0], v119[1], v119[2], v119[3]);
							v224 = v221;
							break 'b45;
						} else {
							v224 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v228 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(288u64), v119[0], v119[1], v119[2], v119[3]);
							v231 = v228;
							break 'b51;
						} else {
							v231 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v235 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(320u64), v119[0], v119[1], v119[2], v119[3]);
							v238 = v235;
							break 'b57;
						} else {
							v238 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v242 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(352u64), v119[0], v119[1], v119[2], v119[3]);
							v245 = v242;
							break 'b65;
						} else {
							v245 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						if ((12u32 < v69)) {
							v249 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(384u64), v119[0], v119[1], v119[2], v119[3]);
							v252 = v249;
							break 'b74;
						} else {
							v252 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						if ((13u32 < v69)) {
							v256 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(416u64), v119[0], v119[1], v119[2], v119[3]);
							v259 = v256;
							break 'b82;
						} else {
							v259 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v263 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(448u64), v119[0], v119[1], v119[2], v119[3]);
							v266 = v263;
							break 'b88;
						} else {
							v266 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v270 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v127[0], v127[1], v127[2], v127[3], v21.wrapping_add(480u64), v119[0], v119[1], v119[2], v119[3]);
							v273 = v270;
							break 'b93;
						} else {
							v273 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v275 = orr_r(v224, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v231.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v277 = orr_r(v238, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v245.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v279 = orr_r(v252, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v259.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v281 = orr_r(v266, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v273.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					(v205, v206, v207, v208) = (v275, v277, v279, v281);
					break 'b44;
				} else {
					(v205, v206, v207, v208) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v209 = add_r(v117, splat(1u32 as u32));
			v213 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v127, v209), 4);
			v217 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v127, v117), 4);
			v218 = add_r(v217, v113);
			(v283, v284, v285, v286, v287) = (v127, v218, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v288 = any(&v283);
				if v288 {
					v291 = clt_r(v284, v213);
					v292 = and_r(v283, v291);
					v293 = any(&v292);
					if v293 {
						v297 = mul64(cat_w(v284, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
						v299 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v292, v284), 4);
						v300 = v299;
						(v303, v304, v305) = (v292, 0u32, v300);
						'l56: loop {
							'b64: {
								v306 = any(&v303);
								if v306 {
									'b66: {
										v320 = (v304 < v71);
										if v320 {
											v325 = bsl_r(v303, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v305.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v320 { u32::MAX } else { 0 }));
											v328 = v325;
											break 'b66;
										} else {
											v328 = splat(if v320 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v329 = v328;
									v330 = and_r(v303, v329);
									v331 = any(&v330);
									if v331 {
										'b81: {
											v335 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v305.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v339 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v330, v335), 4);
											v340 = add_r(v335, splat(1u32 as u32));
											v344 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v330, v340), 4);
											v345 = and_r(v339, splat(65535u32 as u32));
											v346 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v339.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											if v130 {
												v349 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v345.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v353 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v349, splat(0u32 as u32)), splat(1))), v193);
												v358 = orr_r(v353, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v349, splat(1u32 as u32)), splat(1))), v195));
												v363 = orr_r(v358, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v349, splat(2u32 as u32)), splat(1))), v197));
												v368 = orr_r(v363, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v349, splat(3u32 as u32)), splat(1))), v199));
												v372 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v368.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v345, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v419 = v372;
												break 'b81;
											} else {
												v374 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v345.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v378 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(0u32 as u32)), splat(1))), v193);
												v383 = orr_r(v378, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(1u32 as u32)), splat(1))), v195));
												v388 = orr_r(v383, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(2u32 as u32)), splat(1))), v197));
												v393 = orr_r(v388, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(3u32 as u32)), splat(1))), v199));
												v398 = orr_r(v393, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(4u32 as u32)), splat(1))), v205));
												v403 = orr_r(v398, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(5u32 as u32)), splat(1))), v206));
												v408 = orr_r(v403, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(6u32 as u32)), splat(1))), v207));
												v413 = orr_r(v408, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v374, splat(7u32 as u32)), splat(1))), v208));
												v417 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v413.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v345, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v419 = v417;
												break 'b81;
											}
										}
										'b87: {
											v420 = ceq_r(v346, splat(1u32 as u32));
											v421 = clt_r(v419, v344);
											v422 = and_r(v420, splat(1));
											v424 = and_r(v422, and_r(v421, splat(1)));
											v425 = ceq_r(v346, splat(0u32 as u32));
											v426 = ceq_r(v419, v344);
											v427 = and_r(v425, splat(1));
											v431 = cne_r(orr_r(v424, and_r(v427, and_r(v426, splat(1)))), R([vdupq_n_u32(0); 4]));
											v433 = ceq_r(v346, splat(2u32 as u32));
											v434 = and_r(v330, v433);
											v435 = any(&v434);
											if v435 {
												v440 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v344, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
												v442 = and_r(v419, splat(0xffff));
												v443 = clt_r(v442, splat(512u32 as u32));
												v444 = v443;
												v445 = and_r(v434, v444);
												v450 = lda_u32(add64(v440, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v442.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v445);
												v456 = bsl_r(v434, and_r(v443, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v450.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v442, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v431);
												v459 = v456;
												break 'b87;
											} else {
												v459 = v431;
												break 'b87;
											}
										}
										v462 = add_r(v335, sub_r(splat(3u32 as u32), and_r(v459, splat(1))));
										v466 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v330, v462), 4);
										v469 = bsl_r(v330, v466, v305);
										if v331 {
											v471 = v304.wrapping_add(1u32);
											(v303, v304, v305) = (v330, v471, v469);
											continue 'l56;
										} else {
											v308 = v469;
											break 'b64;
										}
									} else {
										v308 = v305;
										break 'b64;
									}
								} else {
									v308 = v305;
									break 'b64;
								}
							}
							'b73: {
								v309 = v308;
								v311 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v309.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v312 = and_r(v292, v311);
								v313 = f32::from_bits(2143289344u32 as u32);
								v314 = bsl_r(v312, splat(v313.to_bits()), v286);
								v315 = bsl_r(v312, splat(v313.to_bits()), v287);
								v316 = orr_r(v285, v312);
								v317 = bic_r(v292, v316);
								v318 = any(&v317);
								if v318 {
									v476 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v309, splat((1i64 as i32) as u32)));
									v478 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v317, v284), 4);
									v479 = mul_r(splat(2u32 as u32), v476);
									v483 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v317, v479), 4);
									v484 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v478.0[r], v483.0[r], v315.0[r]); r += 1; } R(_o) };
									v485 = bsl_r(v317, v484, v315);
									v486 = add_r(v479, splat(1u32 as u32));
									v490 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v317, v486), 4);
									v491 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v478.0[r], v490.0[r], v314.0[r]); r += 1; } R(_o) };
									v492 = bsl_r(v317, v491, v314);
									(v495, v496) = (v492, v485);
									break 'b73;
								} else {
									(v495, v496) = (v314, v315);
									break 'b73;
								}
							}
							if v318 {
								v498 = add_r(v284, splat(v73 as u32));
								(v283, v284, v285, v286, v287) = (v317, v498, v316, v495, v496);
								continue 'l46;
							} else {
								(v134, v135) = (v496, v495);
								break 'b14;
							}
						}
					} else {
						(v134, v135) = (v287, v286);
						break 'b14;
					}
				} else {
					(v134, v135) = (v287, v286);
					break 'b14;
				}
			}
		} else {
			(v134, v135) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v502 = mul_r(splat((2i64 as i32) as u32), v107);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(v502), splat64(4u64 as u64))), v134);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v502, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v135);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(576) as *mut u32).write_unaligned(v73);
	(st.add(592) as *mut u32).write_unaligned(v110);
	(st.add(608) as *mut R<4>).write_unaligned(v112);
	(st.add(672) as *mut R<4>).write_unaligned(v113);
	(st.add(736) as *mut R<4>).write_unaligned(v121);
	(st.add(800) as *mut R<4>).write_unaligned(v126);
	(st.add(864) as *mut R<4>).write_unaligned(v127);
	(st.add(928) as *mut bool).write_unaligned(v128);
	(st.add(944) as *mut R<4>).write_unaligned(v134);
	(st.add(1008) as *mut R<4>).write_unaligned(v135);
	return 1;
}

/// `updatePartitionNumbersBatchKernel`'s chunk of every lane.
pub(super) unsafe fn ia3df4d34b0aad003(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<4>;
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
	let mut v38: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v81: R<4>;
	let mut v71: u32;
	let mut v76: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v90: u32;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v107: u32;
	let mut v111: u64;
	let mut v112: u32;
	let mut v114: u16;
	let mut v116: u16;
	let mut v117: u32;
	let mut v119: u32;
	let mut v123: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v148: u64;
	let mut v150: R<4>;
	let mut v151: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v157: u32;
	let mut v159: bool;
	let mut v170: u32;
	let mut v179: u32;
	let mut v180: u32;
	let mut v182: u32;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v189: R<8>;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v163: u32;
	let mut v195: R<4>;
	let mut v199: R<4>;
	let mut v197: bool;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: u16;
	let mut v203: i32;
	let mut v206: R<4>;
	let mut v207: bool;
	let mut v209: R<4>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v225: R<4>;
	let mut v228: R<4>;
	let mut v237: R<8>;
	let mut v238: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v248: bool;
	let mut v251: R<4>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v265: R<8>;
	let mut v267: R<4>;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v271: R<8>;
	let mut v273: R<4>;
	let mut v275: R<4>;
	let mut v278: R<8>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v297: R<4>;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<4>;
	let mut v310: bool;
	let mut v252: R<4>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v260: R<4>;
	let mut v261: bool;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v317: bool;
	let mut v320: R<4>;
	let mut v329: R<4>;
	let mut v333: R<8>;
	let mut v335: R<4>;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v343: R<4>;
	let mut v350: R<4>;
	let mut v353: R<4>;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v326: R<4>;
	let mut v364: R<4>;
	let mut v365: u32;
	let mut v366: u32;
	let mut v367: R<4>;
	let mut v368: u32;
	let mut v370: u32;
	let mut v371: u32;
	let mut v373: u32;
	let mut v357: R<4>;
	let mut v377: R<4>;
	let mut v378: bool;
	let mut v381: R<4>;
	let mut v382: u32;
	let mut v383: R<4>;
	let mut v386: R<4>;
	let mut v426: u32;
	let mut v387: R<4>;
	let mut v393: R<4>;
	let mut v394: bool;
	let mut v430: bool;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v400: R<4>;
	let mut v403: R<8>;
	let mut v409: R<8>;
	let mut v410: R<8>;
	let mut v411: R<4>;
	let mut v415: R<4>;
	let mut v417: R<8>;
	let mut v418: R<4>;
	let mut v422: R<4>;
	let mut v432: R<4>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v437: bool;
	let mut v442: u64;
	let mut v446: R<4>;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 4]);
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
		v38 = 0u32;
		v44 = (((v3 as u64)) as *const u32).read_unaligned();
		v46 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v51 = (v19 != 0);
		if v51 {
			v53 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v57 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v53 >= v57)) {
				return;
			} else {
				v62 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v67 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v62 >= v67)) {
					return;
				} else {
					v71 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v76 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v71 >= v76)) {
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
		v81 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v51 {
			v86 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v88 = v86.wrapping_mul(v87);
			v92 = v88;
			break 'b12;
		} else {
			v90 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v92 = v90;
			break 'b12;
		}
	}
	v93 = iota(cx.lid0);
	v94 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	if ((v94 >= v44)) {
		return;
	} else {
		v98 = (v94 as u64);
		v99 = v98.wrapping_mul(28u64);
		v100 = v5.wrapping_add(v99);
		v102 = (((v100.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v102 != 0u32)) {
			return;
		} else {
			v107 = (((v100.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v107 == 0u32)) {
				return;
			} else {
				v111 = v4.wrapping_add(v99);
				v112 = (((v100 as u64)) as *const u32).read_unaligned();
				v114 = (v112.wrapping_sub(1u32) as u16);
				v116 = (((v111.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
				v117 = (v116 as u32);
				v119 = v46.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
				v123 = v6.wrapping_add((((v94.wrapping_mul(v46) as u64)).wrapping_mul(2u64)));
				v127 = v7.wrapping_add((((v94.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
				v129 = v8.wrapping_add(v98.wrapping_mul(4u64));
				v133 = v9.wrapping_add((((v94.wrapping_mul(v119) as u64)).wrapping_mul(16u64)));
				v135 = (v94.wrapping_mul(v48) as u64);
				v136 = v10.wrapping_add(v135);
				v138 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v141 = v11.wrapping_add((((v138 as u64)).wrapping_mul(40u64)));
				v143 = v13.wrapping_add(v135.wrapping_mul(8u64));
				v148 = v18.wrapping_add((((v117.wrapping_mul(v46).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				v150 = { let mut _a = [0u32; 4]; vst1q_u32(_a.as_mut_ptr(), ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v81.0[r], vdupq_n_s32(-4)); r += 1; } R(_o) }).0[0]); splat(_a[0]) };
				v151 = v92.checked_div(16u32).unwrap_or(0);
				v153 = v46.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v154 = (words4(v150)[first(&v2) & 15] as u32);
				if ((v154 < v153)) {
					v157 = v154;
					'l21: loop {
						'b27: {
							'b26: {
								v159 = (((v114 as u32)) != 0u32);
								if v159 {
									v170 = (((v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v170.wrapping_shr(((v157 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										(v179, v180) = (0u32, 0u32);
										break 'b26;
									}
								} else {
									(v179, v180) = (0u32, 0u32);
									break 'b26;
								}
							}
							'l26: loop {
								'b32: {
									v182 = v157.wrapping_mul(32u32).wrapping_add(v179);
									v183 = add_r(splat(v182 as u32), v93);
									v184 = clt_r(v183, splat(v46 as u32));
									v185 = v184;
									v186 = bic_r(v2, v185);
									v189 = add64(splat64(v123 as u64), mul64(cat_w(v183, R([vdupq_n_u32(0); 4])), splat64(2u64 as u64)));
									v190 = ld_i16(base_on(&v185, 0u64.wrapping_add((v123 as u64))), ix_on(v185, v183), 2);
									v193 = and_r(bsl_r(v186, splat(0u32 as u32), v190), splat(0xffff));
									if v159 {
										v195 = v193;
										v199 = v195;
										break 'b32;
									} else {
										'b37: {
											v197 = any(&v185);
											if v197 {
												v209 = mul_r(splat(2u32 as u32), v183);
												v213 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v185, v209), 4);
												v214 = v213;
												v215 = and_r(v214, splat((2147483647i64 as i32) as u32));
												v216 = add_r(v209, splat(1u32 as u32));
												v220 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v185, v216), 4);
												v221 = v220;
												v225 = bsl_r(v185, ceq_r(orr_r(v215, and_r(v221, splat((2147483647i64 as i32) as u32))), splat((0i64 as i32) as u32)), v184);
												v228 = v225;
												break 'b37;
											} else {
												v228 = v184;
												break 'b37;
											}
										}
										v229 = v228;
										v230 = bic_r(v2, v229);
										v233 = bsl_r(v230, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
										v199 = v233;
										break 'b32;
									}
								}
								'b40: {
									v200 = and_r(v199, splat(0xffff));
									v201 = v200;
									v202 = ((-1i64 as i32) as u16);
									v203 = (v202 as i32);
									v206 = and_r(v184, cne_r(v201, splat(v203 as u32)));
									v207 = any(&v206);
									if v207 {
										v237 = add64(splat64(v143 as u64), mul64(cat_w(v200, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64)));
										v238 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v206, v200), 8);
										v240 = ld_u32((0u64.wrapping_add((v143 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v206, v200), 8);
										v241 = ceq_r(v238, splat((-1i64 as i32) as u32));
										v244 = orr_r(v241, ceq_r(v240, splat((-1i64 as i32) as u32)));
										v245 = and_r(v206, v244);
										v246 = bic_r(v206, v244);
										v247 = bsl_r(v245, splat(v202 as u32), v200);
										v248 = any(&v246);
										if v248 {
											'b47: {
												v265 = add64(splat64(v141 as u64), mul64(cat_w(v247, R([vdupq_n_u32(0); 4])), splat64(40u64 as u64)));
												v267 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v246, v247), 40);
												v268 = and_r(v267, splat(65535u32 as u32));
												v269 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v267.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v271 = mul64(cat_w(v268, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
												v273 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v246, v268), 4);
												v275 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v246, v268), 4);
												v278 = add64(splat64(v14 as u64), mul64(cat_w(v275, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
												v280 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v246, v268), 4);
												v281 = mul_r(v280, v183);
												v282 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v281.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v283 = and_r(v281, splat(31u32 as u32));
												v287 = lda_u32(add64(v278, mul64(cat_w(v282, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v246);
												v288 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v287.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v283.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
												v291 = cgt_r(add_r(v283, v280), splat(32u32 as u32));
												v292 = and_r(v246, v291);
												v297 = lda_u32(add64(v278, mul64(cat_w(add_r(v282, splat(1u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v292);
												v301 = bsl_r(v292, orr_r(v288, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v297.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v283).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v288);
												v304 = and_r(v301, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v280.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)));
												v306 = ceq_r(v273, splat(1u32 as u32));
												v307 = bic_r(v246, v306);
												v309 = and_r(cge_r(v304, v269), splat(1));
												v310 = any(&v307);
												if v310 {
													'b49: {
														v314 = ceq_r(v273, splat(2u32 as u32));
														v315 = and_r(v307, v314);
														v316 = bic_r(v307, v314);
														v317 = any(&v315);
														if v317 {
															v329 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v315, v247), 40);
															v333 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v329, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
															v335 = and_r(v304, splat(0xffff));
															v336 = clt_r(v335, splat(512u32 as u32));
															v337 = v336;
															v338 = and_r(v315, v337);
															v343 = lda_u32(add64(v333, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v335.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v338);
															v350 = and_r(ceq_r(and_r(v336, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v343.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v335, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 4])), splat(1));
															v353 = v350;
															break 'b49;
														} else {
															v353 = splat(v38 as u32);
															break 'b49;
														}
													}
													v357 = bsl_r(v307, bsl_r(v316, and_r(cne_r(v304, v269), splat(1)), v353), v309);
													v320 = v357;
													break 'b47;
												} else {
													v320 = v309;
													break 'b47;
												}
											}
											v322 = cne_r(v320, R([vdupq_n_u32(0); 4]));
											v323 = bic_r(v246, v322);
											v326 = bsl_r(v246, and_r(bsl_r(v323, v238, v240), splat(0xffff)), v247);
											v251 = v326;
											break 'b40;
										} else {
											v251 = v247;
											break 'b40;
										}
									} else {
										v251 = v200;
										break 'b40;
									}
								}
								'b48: {
									v252 = v251;
									v254 = and_r(v184, cne_r(v252, v201));
									v255 = cne_r(v252, splat(v203 as u32));
									v256 = and_r(v254, v255);
									v260 = and_r(v184, cne_r(v252, v193));
									v261 = any(&v260);
									if v261 {
										stj_u16(v260, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v251.0[r])))); r += 1; } R(_o) }), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(((((v182 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
										break 'b48;
									} else {
										break 'b48;
									}
								}
								'b54: {
									v364 = and_r(v184, v255);
									v365 = bits(&v364) as u32;
									v366 = (v180 | v365);
									v367 = v256;
									v368 = bits(&v367) as u32;
									v370 = (((v368 as i32)) as u32);
									v371 = (v370.count_ones() as u32);
									v373 = (((v371 as u16)) as u32);
									if ((v373 != 0u32)) {
										'b55: {
											v377 = ceq_r(v93, splat(0u32 as u32));
											v378 = any(&v377);
											if v378 {
												v381 = { let b = bits(&v377); let x = (v373 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v129 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
												v382 = (words4(v381)[first(&v377) & 15] as u32);
												v383 = bsl_r(v377, splat(v382 as u32), splat(0u32 as u32));
												v386 = v383;
												break 'b55;
											} else {
												v386 = splat(0u32 as u32);
												break 'b55;
											}
										}
										v387 = { let mut _a = [0u32; 4]; vst1q_u32(_a.as_mut_ptr(), v386.0[0]); splat(_a[0]) };
										v393 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vpopcntq_u32(and_r(splat(v370 as u32), sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v93, splat(0xffff)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))).0[r]); r += 1; } R(_o) };
										v394 = any(&v367);
										if v394 {
											v398 = ld_u8((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v367, v251), 1);
											v399 = v398;
											v400 = add_r(v387, v393);
											v403 = add64(splat64(v133 as u64), mul64(cat_w(v400, R([vdupq_n_u32(0); 4])), splat64(16u64 as u64)));
											{ let i = words4(v400); stj_u32(v367, v183, |j| ((0u64.wrapping_add((v133 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											{ let i = words4(v400); stj_u16(v367, v251, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											{ let i = words4(v400); stj_u16(v367, v399, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v409 = add64(v403, splat64(8u64 as u64));
											v410 = add64(v409, splat64(0u64 as u64));
											v411 = mul_r(splat(2u32 as u32), v183);
											v415 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v367, v411), 4);
											{ let i = words4(v400); stj_u32(v367, v415, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v417 = add64(v409, splat64(4u64 as u64));
											v418 = add_r(v411, splat(1u32 as u32));
											v422 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v367, v418), 4);
											{ let i = words4(v400); stj_u32(v367, v422, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											break 'b54;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								}
								v426 = v179.wrapping_add(16u32);
								if ((v426 < 32u32)) {
									(v179, v180) = (v426, v366);
									continue 'l26;
								} else {
									'b62: {
										v430 = (v366 == 0u32);
										if v430 {
											v432 = ceq_r(v93, splat(0u32 as u32));
											v435 = v432;
											break 'b62;
										} else {
											v435 = splat(if v430 { u32::MAX } else { 0 });
											break 'b62;
										}
									}
									v436 = v435;
									v437 = any(&v436);
									if v437 {
										v442 = v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
										{ let b = bits(&v436); let xs = words4(splat(((!1u32.wrapping_shl(((v157 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r & x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v442 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
										break 'b27;
									} else {
										break 'b27;
									}
								}
							}
						}
						v163 = v157.wrapping_add(v151);
						if ((v163 < v153)) {
							v157 = v163;
							continue 'l21;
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

/// `bestSplitAndAssignBatchKernel`'s chunk of every lane.
pub(super) unsafe fn iaa27a87c10f9a000(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v8: R<4>;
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
	let mut v38: R<4>;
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
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v96: u32;
	let mut v101: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v122: u32;
	let mut v128: R<4>;
	let mut v129: bool;
	let mut v132: bool;
	let mut v145: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v146: u16;
	let mut v147: u32;
	let mut v152: R<4>;
	let mut v153: bool;
	let mut v156: u16;
	let mut v158: u16;
	let mut v159: u32;
	let mut v163: u64;
	let mut v164: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v169: u64;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v180: bool;
	let mut v191: u32;
	let mut v194: u64;
	let mut v195: i32;
	let mut v196: bool;
	let mut v203: R<4>;
	let mut v206: R<8>;
	let mut v209: R<8>;
	let mut v216: u64;
	let mut v219: u16;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v224: u32;
	let mut v234: u32;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v225: i32;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v232: bool;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v569: u32;
	let mut v258: R<4>;
	let mut v256: R<4>;
	let mut v575: u32;
	let mut v259: f32;
	let mut v260: i16;
	let mut v261: R<8>;
	let mut v265: R<8>;
	let mut v267: R<8>;
	let mut v269: R<8>;
	let mut v273: R<8>;
	let mut v275: R<8>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v280: bool;
	let mut v530: R<4>;
	let mut v531: u32;
	let mut v532: u32;
	let mut v533: u32;
	let mut v537: R<4>;
	let mut v524: u32;
	let mut v577: u32;
	let mut v580: u32;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v540: R<4>;
	let mut v541: R<4>;
	let mut v542: bool;
	let mut v526: u16;
	let mut v587: u32;
	let mut v585: u32;
	let mut v581: u32;
	let mut v318: u32;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v548: R<8>;
	let mut v551: u32;
	let mut v552: R<4>;
	let mut v545: u32;
	let mut v588: u32;
	let mut v590: bool;
	let mut v289: u32;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v359: bool;
	let mut v559: bool;
	let mut v598: bool;
	let mut v593: u32;
	let mut v595: u32;
	let mut v596: bool;
	let mut v296: R<8>;
	let mut v299: R<8>;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v335: bool;
	let mut v363: R<4>;
	let mut v366: R<4>;
	let mut v599: bool;
	let mut v324: u32;
	let mut v342: R<8>;
	let mut v346: R<8>;
	let mut v348: R<4>;
	let mut v349: R<4>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v372: R<4>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v377: bool;
	let mut v381: R<4>;
	let mut v611: u64;
	let mut v402: R<4>;
	let mut v383: R<4>;
	let mut v384: u32;
	let mut v385: R<4>;
	let mut v386: R<4>;
	let mut v454: R<8>;
	let mut v468: R<8>;
	let mut v471: R<8>;
	let mut v474: R<4>;
	let mut v480: R<4>;
	let mut v481: R<4>;
	let mut v482: R<4>;
	let mut v483: R<4>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v489: R<4>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v492: R<4>;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v622: u32;
	let mut v392: u32;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v400: bool;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v424: R<4>;
	let mut v427: R<8>;
	let mut v428: R<4>;
	let mut v431: R<8>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: bool;
	let mut v625: i16;
	let mut v626: u32;
	let mut v627: u32;
	let mut v643: u32;
	let mut v644: u32;
	let mut v409: u32;
	let mut v434: u32;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v515: R<4>;
	let mut v517: R<4>;
	let mut v518: R<4>;
	let mut v519: R<4>;
	let mut v521: R<4>;
	let mut v629: i32;
	let mut v634: R<4>;
	let mut v635: R<8>;
	let mut v637: R<8>;
	let mut v638: R<4>;
	let mut v640: R<4>;
	let mut v641: bool;
	let mut v645: R<4>;
	let mut v866: R<4>;
	let mut v867: R<4>;
	let mut v922: u64;
	let mut v436: u64;
	let mut v437: R<8>;
	let mut v439: R<4>;
	let mut v652: R<4>;
	let mut v653: R<4>;
	let mut v654: R<4>;
	let mut v655: R<4>;
	let mut v868: bool;
	let mut v928: u32;
	let mut v926: u32;
	let mut v444: u32;
	let mut v668: R<4>;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v671: R<4>;
	let mut v672: bool;
	let mut v675: R<8>;
	let mut v677: R<4>;
	let mut v678: R<8>;
	let mut v681: R<8>;
	let mut v685: R<4>;
	let mut v686: R<4>;
	let mut v687: R<4>;
	let mut v688: R<4>;
	let mut v689: R<4>;
	let mut v690: R<4>;
	let mut v691: R<4>;
	let mut v692: R<8>;
	let mut v693: R<4>;
	let mut v695: R<4>;
	let mut v696: R<4>;
	let mut v697: R<4>;
	let mut v698: R<4>;
	let mut v699: R<4>;
	let mut v700: R<4>;
	let mut v701: R<4>;
	let mut v702: R<8>;
	let mut v703: R<4>;
	let mut v708: R<4>;
	let mut v709: R<4>;
	let mut v710: R<4>;
	let mut v711: R<4>;
	let mut v712: bool;
	let mut v656: u32;
	let mut v658: R<4>;
	let mut v659: u32;
	let mut v660: u32;
	let mut v661: u32;
	let mut v665: R<4>;
	let mut v666: bool;
	let mut v874: R<4>;
	let mut v875: R<4>;
	let mut v876: bool;
	let mut v748: u32;
	let mut v749: R<4>;
	let mut v751: R<4>;
	let mut v752: R<4>;
	let mut v753: R<4>;
	let mut v755: R<8>;
	let mut v757: R<4>;
	let mut v758: R<4>;
	let mut v761: R<4>;
	let mut v762: R<8>;
	let mut v763: R<4>;
	let mut v767: R<4>;
	let mut v769: R<4>;
	let mut v770: R<4>;
	let mut v771: R<4>;
	let mut v772: bool;
	let mut v882: R<4>;
	let mut v883: R<8>;
	let mut v871: u32;
	let mut v894: R<4>;
	let mut v895: R<4>;
	let mut v939: R<4>;
	let mut v941: R<4>;
	let mut v943: R<4>;
	let mut v945: R<4>;
	let mut v720: R<4>;
	let mut v721: R<4>;
	let mut v722: R<4>;
	let mut v729: bool;
	let mut v785: R<8>;
	let mut v775: u32;
	let mut v776: u32;
	let mut v779: i16;
	let mut v891: R<4>;
	let mut v896: bool;
	let mut v732: R<4>;
	let mut v734: R<4>;
	let mut v735: R<8>;
	let mut v736: R<4>;
	let mut v737: R<8>;
	let mut v738: R<4>;
	let mut v739: R<4>;
	let mut v741: R<4>;
	let mut v742: R<4>;
	let mut v743: R<4>;
	let mut v745: R<4>;
	let mut v794: bool;
	let mut v899: R<4>;
	let mut v900: R<4>;
	let mut v901: bool;
	let mut v797: R<8>;
	let mut v904: R<4>;
	let mut v803: R<4>;
	let mut v804: R<4>;
	let mut v805: R<4>;
	let mut v806: bool;
	let mut v911: R<4>;
	let mut v809: R<8>;
	let mut v814: bool;
	let mut v822: R<4>;
	let mut v825: R<8>;
	let mut v826: R<4>;
	let mut v828: R<4>;
	let mut v829: R<4>;
	let mut v830: u32;
	let mut v831: R<4>;
	let mut v834: R<4>;
	let mut v839: R<8>;
	let mut v840: R<4>;
	let mut v843: R<8>;
	let mut v848: R<8>;
	let mut v850: R<4>;
	let mut v853: R<8>;
	let mut v854: R<4>;
	let mut v858: R<4>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 4]);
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
		v38 = R([vdupq_n_u32(0); 4]);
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
					v129 = any(&v128);
					if v129 {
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
			v132 = (v118 == 0u32);
			if v132 {
				v145 = 1u32;
				break 'b21;
			} else {
				v141 = (((v115.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v143 = (((v141 as u16)) as u32);
				v145 = v143;
				break 'b21;
			}
		}
		v146 = (v145 as u16);
		v147 = (v146 as u32);
		if ((v147 == 0u32)) {
			v152 = ceq_r(v108, splat(0u32 as u32));
			v153 = any(&v152);
			if v153 {
				(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v156 = (((v114.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v158 = (((v114.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v159 = v106.wrapping_mul(v71);
				v163 = v14.wrapping_add((((v159.wrapping_mul(v67) as u64)).wrapping_mul(32u64)));
				v164 = (v159 as u64);
				v166 = v16.wrapping_add(v164.wrapping_mul(4u64));
				v168 = v21.wrapping_add(v164.wrapping_mul(8u64));
				v169 = v22.wrapping_add(v164);
				v173 = v23.wrapping_add((((v106.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v174 = v164.wrapping_mul(2u64);
				v175 = v24.wrapping_add(v174);
				v176 = v25.wrapping_add(v174);
				v177 = v108;
				v179 = ceq_r(v177, splat(0u32 as u32));
				v180 = any(&v179);
				if v180 {
					'b31: {
						if v132 {
							(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v203 = { let b = bits(&v179); let x = (v147 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
					(((v39.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words4(v203)[last(&v179)] as u32));
					v206 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v179, 8);
					{ let i = words4(iota(0)); stj_u32(v179, v203, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v209 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words4(iota(0)); stj_u32(v179, splat(v147 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v216 = v20.wrapping_add((((v63.wrapping_add(v106).wrapping_mul(v65).wrapping_add(v118) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v179) & 15] as *const u8, (v216 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v191 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v194 = v17.wrapping_add((((v191 as u64)).wrapping_mul(40u64)));
				v195 = (v146 as i32);
				v196 = ((0i64 as i32) < v195);
				if v196 {
					(v219, v220, v221, v222, v223, v224) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v225 = (v219 as i32);
							v228 = and_r(add_r(splat(v225 as u32), v108), splat(0xffff));
							v229 = v228;
							v231 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v229.0[r]), vreinterpretq_s32_u32(splat(v195 as u32).0[r])); r += 1; } R(_o) });
							v232 = any(&v231);
							if v232 {
								'b45: {
									if v132 {
										v258 = splat(1u32 as u32);
										break 'b45;
									} else {
										v256 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v231, v228), 4);
										v258 = v256;
										break 'b45;
									}
								}
								'b61: {
									v259 = f32::from_bits(2139095040u32 as u32);
									v260 = ((-1i64 as i32) as i16);
									v261 = fla((fp as u64).wrapping_add(31232), 12);
									zrob((fp as u64).wrapping_add(31232), &v231, 12);
									zro(at((fp as u64).wrapping_add(31232), iota(0), 12), &v231, 8);
									{ let i = words4(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v265 = fla((fp as u64).wrapping_add(31236), 12);
									{ let i = words4(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31236)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v267 = fla((fp as u64).wrapping_add(31240), 12);
									{ let i = words4(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31240)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v269 = fla((fp as u64).wrapping_add(31744), 12);
									zrob((fp as u64).wrapping_add(31744), &v231, 12);
									zro(at((fp as u64).wrapping_add(31744), iota(0), 12), &v231, 8);
									{ let i = words4(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31744)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v273 = fla((fp as u64).wrapping_add(31748), 12);
									{ let i = words4(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31748)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v275 = fla((fp as u64).wrapping_add(31752), 12);
									{ let i = words4(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31752)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v278 = cne_r(v258, splat(0u32 as u32));
									v279 = and_r(v231, v278);
									v280 = any(&v279);
									if v280 {
										'b70: {
											if v280 {
												v318 = (v156 as u32);
												if ((0u32 < v318)) {
													(v289, v290, v291) = (0u32, splat(v259.to_bits()), splat((-1i64 as i32) as u32));
													'l76: loop {
														v296 = add64(splat64(v163 as u64), mul64(sx64(mul_r(v229, splat(((v156 as i32)) as u32))), splat64(32u64 as u64)));
														v299 = add64(v296, splat64((((v289 as u64)).wrapping_mul(32u64)) as u64));
														v301 = lda_i16(add64(v299, splat64(6u64 as u64)), v279);
														v304 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v301.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
														v305 = and_r(v279, v304);
														v306 = bic_r(v279, v305);
														v307 = lda_u32(v299, v306);
														v309 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfcmpltq_f32_bits(v307.0[r], v290.0[r]); r += 1; } R(_o) });
														v310 = and_r(v306, v309);
														v311 = bsl_r(v310, v307, v290);
														v313 = bsl_r(v310, splat(((v289 as i32)) as u32), v291);
														if v280 {
															v324 = v289.wrapping_add(1u32);
															if v280 {
																if ((v324 < v318)) {
																	(v289, v290, v291) = (v324, v311, v313);
																	continue 'l76;
																} else {
																	(v315, v316) = (v313, v311);
																	break 'b70;
																}
															} else {
																(v315, v316) = (v313, v311);
																break 'b70;
															}
														} else {
															(v315, v316) = (v313, v311);
															break 'b70;
														}
													}
												} else {
													(v315, v316) = (splat((-1i64 as i32) as u32), splat(v259.to_bits()));
													break 'b70;
												}
											} else {
												(v315, v316) = (splat((-1i64 as i32) as u32), splat(v259.to_bits()));
												break 'b70;
											}
										}
										if v280 {
											v333 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v315.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v334 = and_r(v279, v333);
											v335 = any(&v334);
											if v335 {
												v342 = add64(splat64(v163 as u64), mul64(sx64(mul_r(v229, splat(((v156 as i32)) as u32))), splat64(32u64 as u64)));
												v346 = add64(v342, mul64(cat_w(v315, R([vdupq_n_u32(0); 4])), splat64(32u64 as u64)));
												v348 = lda_i16(add64(v346, splat64(4u64 as u64)), v334);
												v349 = bsl_r(v334, v348, splat(v260 as i32 as u32));
												v351 = lda_i16(add64(v346, splat64(6u64 as u64)), v334);
												v352 = bsl_r(v334, v351, splat(v260 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(31232), iota(0), 12), l64(add64(v346, splat64(8u64 as u64))), &v334, 12);
												cpy(at((fp as u64).wrapping_add(31744), iota(0), 12), l64(add64(v346, splat64(20u64 as u64))), &v334, 12);
												(v284, v285, v286, v287) = (v315, v349, v316, v352);
												break 'b61;
											} else {
												(v284, v285, v286, v287) = (v315, splat(v260 as i32 as u32), v316, splat(v260 as i32 as u32));
												break 'b61;
											}
										} else {
											(v284, v285, v286, v287) = (v315, splat(v260 as i32 as u32), v316, splat(v260 as i32 as u32));
											break 'b61;
										}
									} else {
										(v284, v285, v286, v287) = (splat((-1i64 as i32) as u32), splat(v260 as i32 as u32), splat(v259.to_bits()), splat(v260 as i32 as u32));
										break 'b61;
									}
								}
								if v232 {
									'b88: {
										v359 = (v75 != 0u32);
										if v359 {
											v363 = bsl_r(v231, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v284.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v359 { u32::MAX } else { 0 }));
											v366 = v363;
											break 'b88;
										} else {
											v366 = splat(if v359 { u32::MAX } else { 0 });
											break 'b88;
										}
									}
									'b103: {
										v367 = v366;
										v368 = and_r(v231, v367);
										v372 = lda_u32(add64(splat64(v12 as u64), mul64(sx64(v285), splat64(4u64 as u64))), v368);
										v375 = and_r(v366, ceq_r(v372, splat(2u32 as u32)));
										v376 = and_r(v231, v375);
										v377 = any(&v376);
										if v377 {
											'b107: {
												if v377 {
													if ((0u32 < v69)) {
														(v383, v384, v385, v386) = (v376, 0u32, splat(0u32 as u32), v38);
														'l112: loop {
															v392 = (((base_on(&v383, (v11.wrapping_add((((v106.wrapping_mul(v69).wrapping_add(v384) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v395 = ceq_r(splat(v392 as u32), v284);
															v396 = and_r(v383, v395);
															v397 = bsl_r(v396, splat(v384 as u32), v385);
															v398 = orr_r(v386, v396);
															v399 = bic_r(v383, v398);
															v400 = any(&v399);
															if v400 {
																v409 = v384.wrapping_add(1u32);
																if v400 {
																	if ((v409 < v69)) {
																		(v383, v384, v385, v386) = (v399, v409, v397, v398);
																		continue 'l112;
																	} else {
																		v402 = v397;
																		break 'b107;
																	}
																} else {
																	v402 = v397;
																	break 'b107;
																}
															} else {
																v402 = v397;
																break 'b107;
															}
														}
													} else {
														v402 = splat(0u32 as u32);
														break 'b107;
													}
												} else {
													v402 = splat(0u32 as u32);
													break 'b107;
												}
											}
											if v377 {
												v418 = { let b = bits(&v376); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
												v419 = bsl_r(v376, v418, splat(4294967295u32 as u32));
												v424 = mul_r(add_r(mul_r(add_r(splat(v159 as u32), v228), splat(v69 as u32)), v402), splat(16u32 as u32));
												v427 = add64(splat64(v15 as u64), mul64(cat_w(v424, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
												v428 = mul_r(v419, splat(16u32 as u32));
												v431 = add64(splat64(v18 as u64), mul64(cat_w(v428, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
												if v377 {
													v434 = 0u32;
													'l132: loop {
														v436 = ((v434 as u64)).wrapping_mul(4u64);
														v437 = add64(v431, splat64(v436 as u64));
														v439 = ld_u32((0u64.wrapping_add((v15 as u64)).wrapping_add((v436 as u64))) as *const u8, ix_on(v376, v424), 4);
														{ let i = words4(v428); stj_u32(v376, v439, |j| ((0u64.wrapping_add((v18 as u64)).wrapping_add((v436 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v377 {
															v444 = v434.wrapping_add(1u32);
															if v377 {
																if ((v444 < 16u32)) {
																	v434 = v444;
																	continue 'l132;
																} else {
																	v381 = v419;
																	break 'b103;
																}
															} else {
																v381 = v419;
																break 'b103;
															}
														} else {
															v381 = v419;
															break 'b103;
														}
													}
												} else {
													v381 = v419;
													break 'b103;
												}
											} else {
												v381 = splat(4294967295u32 as u32);
												break 'b103;
											}
										} else {
											v381 = splat(4294967295u32 as u32);
											break 'b103;
										}
									}
									if v232 {
										v454 = add64(splat64(v194 as u64), mul64(cat_w(v228, R([vdupq_n_u32(0); 4])), splat64(40u64 as u64)));
										{ let i = words4(v228); stj_u32(v231, v286, |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words4(v228); stj_u16(v231, v285, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words4(v228); stj_u16(v231, v287, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										cpy(at(0u64.wrapping_add((v194 as u64)).wrapping_add(8u64), v228, 40), at((fp as u64).wrapping_add(31232), iota(0), 12), &v231, 12);
										cpy(at(0u64.wrapping_add((v194 as u64)).wrapping_add(20u64), v228, 40), at((fp as u64).wrapping_add(31744), iota(0), 12), &v231, 12);
										{ let i = words4(v228); stj_u32(v231, v258, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words4(v228); stj_u32(v231, v381, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										v468 = fla((fp as u64).wrapping_add(34048), 4);
										zrob((fp as u64).wrapping_add(34048), &v231, 4);
										{ let i = words4(iota(0)); stj_u16(v231, splat(v260 as i32 as u32), |j| (((fp as u64).wrapping_add(34048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v471 = fla((fp as u64).wrapping_add(34050), 4);
										{ let i = words4(iota(0)); stj_u16(v231, splat(v260 as i32 as u32), |j| (((fp as u64).wrapping_add(34050)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v474 = add_r(splat(v191 as u32), v228);
										cpy(at(0u64.wrapping_add((v19 as u64)), v474, 4), at((fp as u64).wrapping_add(34048), iota(0), 4), &v231, 4);
										v480 = ceq_r(v285, splat((-1i64 as i32) as u32));
										v481 = v480;
										v482 = bic_r(v231, v481);
										v483 = ld_u32(((fp as u64).wrapping_add(31232)) as *const u8, iota(0), 12);
										v484 = ceq_r(v483, splat((0i64 as i32) as u32));
										v485 = v484;
										v486 = bic_r(v482, v485);
										v487 = ld_u32(((fp as u64).wrapping_add(31236)) as *const u8, iota(0), 12);
										v489 = orr_r(v484, ceq_r(v487, splat((0i64 as i32) as u32)));
										v490 = v489;
										v491 = and_r(v482, v490);
										v492 = ld_u32(((fp as u64).wrapping_add(31744)) as *const u8, iota(0), 12);
										v493 = ceq_r(v492, splat((0i64 as i32) as u32));
										v494 = v493;
										v495 = bic_r(v491, v494);
										v496 = ld_u32(((fp as u64).wrapping_add(31748)) as *const u8, iota(0), 12);
										v500 = orr_r(v480, and_r(v489, orr_r(v493, ceq_r(v496, splat((0i64 as i32) as u32)))));
										v501 = bsl_r(v231, v500, splat(if false { u32::MAX } else { 0 }));
										if ((v225 == (0i64 as i32))) {
											v505 = bsl_r(v231, v258, v220);
											v506 = bsl_r(v231, v500, v221);
											v508 = ceq_r(v501, R([vdupq_n_u32(0); 4]));
											v509 = and_r(v231, v508);
											v510 = any(&v509);
											if v510 {
												v513 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v514 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v515 = { let (_a, _b) = (v513, v514); { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
												v517 = bsl_r(v509, v515, v222);
												v518 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v519 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v521 = bsl_r(v509, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v518.0[r]), vreinterpretq_s32_u32(v519.0[r])); r += 1; } R(_o) }), v223);
												(v245, v246, v247, v248, v249) = (v501, v505, v506, v517, v521);
												break 'b42;
											} else {
												(v245, v246, v247, v248, v249) = (v501, v505, v506, v222, v223);
												break 'b42;
											}
										} else {
											(v245, v246, v247, v248, v249) = (v501, v220, v221, v222, v223);
											break 'b42;
										}
									} else {
										(v245, v246, v247, v248, v249) = (splat(if false { u32::MAX } else { 0 }), v220, v221, v222, v223);
										break 'b42;
									}
								} else {
									(v245, v246, v247, v248, v249) = (splat(if false { u32::MAX } else { 0 }), v220, v221, v222, v223);
									break 'b42;
								}
							} else {
								(v245, v246, v247, v248, v249) = (splat(if false { u32::MAX } else { 0 }), v220, v221, v222, v223);
								break 'b42;
							}
						}
						'b55: {
							if ((v73 != 0u32)) {
								'b64: {
									v530 = v245;
									v531 = bits(&v530) as u32;
									v532 = (v531.count_ones() as u32);
									v533 = bits(&v530) as u32;
									v537 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vpopcntq_u32(and_r(splat(v533 as u32), sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))).0[r]); r += 1; } R(_o) };
									if v232 {
										'b73: {
											v540 = and_r(v231, v530);
											v541 = bic_r(v231, v530);
											v542 = any(&v540);
											if v542 {
												v548 = add64(splat64(v169 as u64), cat_w(v228, R([vdupq_n_u32(0); 4])));
												{ let i = words4(v228); stj_u8(v540, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v551 = v224.wrapping_add(0u32);
												v552 = add_r(splat(v551 as u32), v537);
												{ let i = words4(v552); stj_u16(v540, v228, |j| ((0u64.wrapping_add((v29 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v559 = any(&v541);
										if v559 {
											{ let i = words4(v228); stj_u8(v541, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b64;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								}
								v545 = v224.wrapping_add(v532);
								v524 = v545;
								break 'b55;
							} else {
								v524 = v224;
								break 'b55;
							}
						}
						v526 = (v225.wrapping_add((16i64 as i32)) as u16);
						if ((((v526 as i32)) < v195)) {
							(v219, v220, v221, v222, v223, v224) = (v526, v246, v247, v248, v249, v524);
							continue 'l34;
						} else {
							(v234, v235, v236, v237, v238) = (v524, v247, v246, v248, v249);
							break 'b35;
						}
					}
				} else {
					(v234, v235, v236, v237, v238) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v73 == 0u32)) {
				return;
			} else {
				'b48: {
					v569 = v147.wrapping_sub(v234);
					if ((v569 == 0u32)) {
						v575 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v569 > v234)) {
								v577 = v569.wrapping_sub(v234);
								v580 = v577;
								break 'b58;
							} else {
								v580 = 0u32;
								break 'b58;
							}
						}
						v581 = v147.wrapping_add(v580);
						v575 = v581;
						break 'b48;
					}
				}
				'b67: {
					if v132 {
						v587 = 0u32;
						break 'b67;
					} else {
						v585 = (((v115.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v587 = v585;
						break 'b67;
					}
				}
				'b83: {
					v588 = v587.wrapping_add(v147);
					v590 = (v575 > ((v158 as u32)));
					if v590 {
						v598 = v590;
						break 'b83;
					} else {
						v593 = v588.wrapping_add(v575);
						v595 = (((v114.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v596 = (v593 > v595);
						v598 = v596;
						break 'b83;
					}
				}
				v599 = v598;
				if v599 {
					if v180 {
						(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b104: {
						if v180 {
							v611 = v173.wrapping_add(0u64);
							(((v173.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v611 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b119: {
						if ((v569 > 0u32)) {
							'b127: {
								if v196 {
									(v625, v626, v627) = ((0i64 as i16), 0u32, 0u32);
									'l126: loop {
										'b144: {
											v629 = (((v625 as u16)) as i32);
											v634 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v629 as u32), v108), splat(0xffff)).0[r])))); r += 1; } R(_o) }), splat(0xffff));
											v635 = cat_w(v634, R([vdupq_n_u32(0); 4]));
											v637 = add64(splat64(v168 as u64), mul64(v635, splat64(8u64 as u64)));
											v638 = v634;
											v640 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v638.0[r]), vreinterpretq_s32_u32(splat(v195 as u32).0[r])); r += 1; } R(_o) });
											v641 = any(&v640);
											if v641 {
												if ((v629 == (0i64 as i32))) {
													'b163: {
														v668 = bsl_r(v640, v235, splat(if true { u32::MAX } else { 0 }));
														v669 = v668;
														v670 = and_r(v640, v669);
														v671 = bic_r(v640, v669);
														v672 = any(&v670);
														if v672 {
															{ let i = words4(v634); stj_u32(v670, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words4(v634); stj_u32(v670, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b163;
														} else {
															break 'b163;
														}
													}
													v720 = bsl_r(v671, v236, splat((0i64 as i32) as u32));
													v721 = bsl_r(v671, v237, splat(0u32 as u32));
													v722 = bsl_r(v671, v238, splat(if false { u32::MAX } else { 0 }));
													(v652, v653, v654, v655) = (v721, v668, v722, v720);
													break 'b144;
												} else {
													'b164: {
														v675 = add64(splat64(v194 as u64), mul64(v635, splat64(40u64 as u64)));
														v677 = ld_i16((0u64.wrapping_add((v194 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v640, v634), 40);
														v678 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), at(0u64.wrapping_add((v194 as u64)).wrapping_add(8u64), v634, 40), &v640, 12);
														v681 = fla((fp as u64).wrapping_add(33536), 12);
														cpy(at((fp as u64).wrapping_add(33536), iota(0), 12), at(0u64.wrapping_add((v194 as u64)).wrapping_add(20u64), v634, 40), &v640, 12);
														v685 = ceq_r(v677, splat((-1i64 as i32) as u32));
														v686 = v685;
														v687 = bic_r(v640, v686);
														v688 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v689 = ceq_r(v688, splat((0i64 as i32) as u32));
														v690 = v689;
														v691 = bic_r(v687, v690);
														v692 = fla((fp as u64).wrapping_add(33028), 12);
														v693 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v695 = orr_r(v689, ceq_r(v693, splat((0i64 as i32) as u32)));
														v696 = v695;
														v697 = and_r(v687, v696);
														v698 = ld_u32(((fp as u64).wrapping_add(33536)) as *const u8, iota(0), 12);
														v699 = ceq_r(v698, splat((0i64 as i32) as u32));
														v700 = v699;
														v701 = bic_r(v697, v700);
														v702 = fla((fp as u64).wrapping_add(33540), 12);
														v703 = ld_u32(((fp as u64).wrapping_add(33540)) as *const u8, iota(0), 12);
														v708 = bsl_r(v640, orr_r(v685, and_r(v695, orr_r(v699, ceq_r(v703, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v709 = v708;
														v710 = and_r(v640, v709);
														v711 = bic_r(v640, v709);
														v712 = any(&v710);
														if v712 {
															{ let i = words4(v634); stj_u32(v710, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words4(v634); stj_u32(v710, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b164;
														} else {
															break 'b164;
														}
													}
													v729 = any(&v711);
													if v729 {
														v732 = ld_u32((0u64.wrapping_add((v194 as u64)).wrapping_add(32u64)) as *const u8, ix_on(v711, v634), 40);
														v734 = bsl_r(v711, v732, splat((0i64 as i32) as u32));
														v735 = fla((fp as u64).wrapping_add(33032), 12);
														v736 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v737 = fla((fp as u64).wrapping_add(33544), 12);
														v738 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v739 = { let (_a, _b) = (v736, v738); { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
														v741 = bsl_r(v711, v739, splat(0u32 as u32));
														v742 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v743 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v745 = bsl_r(v711, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v742.0[r]), vreinterpretq_s32_u32(v743.0[r])); r += 1; } R(_o) }), splat(if false { u32::MAX } else { 0 }));
														(v652, v653, v654, v655) = (v741, v708, v745, v734);
														break 'b144;
													} else {
														(v652, v653, v654, v655) = (splat(0u32 as u32), v708, splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
														break 'b144;
													}
												}
											} else {
												(v652, v653, v654, v655) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
												break 'b144;
											}
										}
										'b167: {
											v656 = { let mut _a = v652.0[0]; for _r in 1..4 { _a = vaddq_u32(_a, v652.0[_r]); } vaddvq_u32(_a) };
											v658 = ceq_r(v653, R([vdupq_n_u32(0); 4]));
											v659 = bits(&v658) as u32;
											v660 = (v659.count_ones() as u32);
											v661 = bits(&v658) as u32;
											v665 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vpopcntq_u32(and_r(splat(v661 as u32), sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))).0[r]); r += 1; } R(_o) };
											v666 = any(&v658);
											if v666 {
												'b173: {
													v748 = v626.wrapping_add(0u32);
													v749 = add_r(splat(v748 as u32), v665);
													v751 = clt_r(v749, splat(v234 as u32));
													v752 = and_r(v658, v751);
													v753 = bic_r(v658, v751);
													v755 = mul64(cat_w(v749, R([vdupq_n_u32(0); 4])), splat64(2u64 as u64));
													v757 = ld_u16(base_on(&v752, 0u64.wrapping_add((v29 as u64))), ix_on(v752, v749), 2);
													v758 = v757;
													v761 = bsl_r(v753, add_r(splat(v147 as u32), sub_r(v749, splat(v234 as u32))), v758);
													v762 = add64(splat64(v175 as u64), v755);
													v763 = and_r(v761, splat(0xffff));
													{ let i = words4(v749); stj_u16(v658, v763, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words4(v749); stj_u16(v658, v634, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v767 = add_r(splat(1u32 as u32), v749);
													v769 = clt_r(v767, splat(255u32 as u32));
													v770 = and_r(v658, v769);
													v771 = bic_r(v658, v769);
													v772 = any(&v770);
													if v772 {
														v785 = add64(splat64(v169 as u64), cat_w(v761, R([vdupq_n_u32(0); 4])));
														{ let i = words4(v761); stj_u8(v770, and_r(v767, splat(0xff)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words4(v767); stj_u16(v770, v763, |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b173;
													} else {
														break 'b173;
													}
												}
												'b182: {
													v794 = any(&v771);
													if v794 {
														v797 = add64(splat64(v169 as u64), cat_w(v761, R([vdupq_n_u32(0); 4])));
														{ let i = words4(v761); stj_u8(v771, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b182;
													} else {
														break 'b182;
													}
												}
												'b187: {
													v803 = ceq_r(v654, R([vdupq_n_u32(0); 4]));
													v804 = and_r(v658, v803);
													v805 = bic_r(v658, v803);
													v806 = any(&v804);
													if v806 {
														{ let i = words4(v634); stj_u32(v804, v638, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v809 = add64(v637, splat64(4u64 as u64));
														{ let i = words4(v634); stj_u32(v804, v761, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b187;
													} else {
														break 'b187;
													}
												}
												'b190: {
													v814 = any(&v805);
													if v814 {
														{ let i = words4(v634); stj_u32(v805, v761, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words4(v634); stj_u32(v805, v638, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												v822 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v658, v634), 8);
												v825 = add64(splat64(v166 as u64), mul64(sx64(v822), splat64(4u64 as u64)));
												v826 = v655;
												v828 = ceq_r(v826, splat(0u32 as u32));
												v829 = bic_r(v658, v828);
												v830 = ((-1i64 as i32) as u32);
												v831 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vclzq_u32(v826.0[r]); r += 1; } R(_o) };
												v834 = bsl_r(v829, sub_r(splat(31u32 as u32), v831), splat(v830 as u32));
												sta_u32(v825, v658, add_r(v826, (({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v834.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }))));
												v839 = add64(v637, splat64(4u64 as u64));
												v840 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v658, v634), 8);
												v843 = add64(splat64(v166 as u64), mul64(sx64(v840), splat64(4u64 as u64)));
												sta_u32(v843, v658, add_r(v826, (({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v834.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }))));
												v848 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v658, 4);
												v850 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v658, v634), 8);
												{ let i = words4(iota(0)); stj_u16(v658, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v850.0[r])))); r += 1; } R(_o) }), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v853 = fla((fp as u64).wrapping_add(35586), 4);
												v854 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v658, v634), 8);
												{ let i = words4(iota(0)); stj_u16(v658, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v854.0[r])))); r += 1; } R(_o) }), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v858 = add_r(splat(v191 as u32), v634);
												cpy(at(0u64.wrapping_add((v19 as u64)), v858, 4), at((fp as u64).wrapping_add(35584), iota(0), 4), &v658, 4);
												break 'b167;
											} else {
												break 'b167;
											}
										}
										v775 = v627.wrapping_add(v656);
										v776 = v626.wrapping_add(v660);
										v779 = (((v629.wrapping_add((16i64 as i32)) as u16)) as i16);
										if ((((((v779 as u16)) as i32)) < v195)) {
											(v625, v626, v627) = (v779, v776, v775);
											continue 'l126;
										} else {
											(v643, v644) = (v776, v775);
											break 'b127;
										}
									}
								} else {
									(v643, v644) = (0u32, 0u32);
									break 'b127;
								}
							}
							v645 = add_r(splat(v643 as u32), v177);
							(v866, v867) = (v8, v645);
							'l135: loop {
								'b158: {
									v868 = any(&v866);
									if v868 {
										v874 = clt_r(v867, splat(v234 as u32));
										v875 = and_r(v866, v874);
										v876 = any(&v875);
										if v876 {
											v882 = ld_u16((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v875, v867), 2);
											v883 = cat_w(v882, R([vdupq_n_u32(0); 4]));
											{ let i = words4(v882); stj_u8(v875, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words4(v882); stj_u32(v875, splat(0u32 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v876 {
												v891 = add_r(v867, splat(16u32 as u32));
												(v866, v867) = (v875, v891);
												continue 'l135;
											} else {
												break 'b158;
											}
										} else {
											break 'b158;
										}
									} else {
										break 'b158;
									}
								}
								v871 = 255u32.min(v575.checked_div(2u32).unwrap_or(0));
								(v894, v895) = (v8, v645);
								'l170: loop {
									v896 = any(&v894);
									if v896 {
										v899 = clt_r(v895, splat(v871 as u32));
										v900 = and_r(v894, v899);
										v901 = any(&v900);
										if v901 {
											v904 = add_r(v895, splat(1u32 as u32));
											{ let i = words4(v904); stj_u16(v900, splat(0u16 as u32), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v901 {
												v911 = add_r(v895, splat(16u32 as u32));
												(v894, v895) = (v900, v911);
												continue 'l170;
											} else {
												v622 = v644;
												break 'b119;
											}
										} else {
											v622 = v644;
											break 'b119;
										}
									} else {
										v622 = v644;
										break 'b119;
									}
								}
							}
						} else {
							v622 = 0u32;
							break 'b119;
						}
					}
					if v180 {
						'b147: {
							(((v115.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v147);
							(((v115.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v575);
							(((v115.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v622);
							(((v115.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v191);
							v922 = v115.wrapping_add(12u64);
							if v132 {
								v928 = 0u32;
								break 'b147;
							} else {
								v926 = (((v922 as u64)) as *const u32).read_unaligned();
								v928 = v926;
								break 'b147;
							}
						}
						(((v922 as u64)) as *mut u32).write_unaligned(v928.wrapping_add(v147));
						(((v115 as u64)) as *mut u32).write_unaligned(v118.wrapping_add(1u32));
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v569);
						if ((v575 > 0u32)) {
							{ let b = bits(&v179); let xs = words4(splat(1u32 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r | x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words4(splat(v575 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words4(splat(v147 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words4(splat(v569 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

