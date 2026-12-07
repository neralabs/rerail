//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w16::*;
use super::shared::*;

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn ie7d0ac231ce611ec(cx: Cx, k: R<4>, st: *mut u8) -> u32 {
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
	let mut v128: R<4>;
	let mut v129: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v131: bool;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v140: R<4>;
	let mut v143: R<4>;
	let mut v503: R<4>;
	let mut v147: R<4>;
	let mut v150: R<4>;
	let mut v154: R<4>;
	let mut v157: R<4>;
	let mut v161: R<4>;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v171: R<4>;
	let mut v175: R<4>;
	let mut v178: R<4>;
	let mut v182: R<4>;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v192: R<4>;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v222: R<4>;
	let mut v225: R<4>;
	let mut v210: R<4>;
	let mut v214: R<4>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: bool;
	let mut v229: R<4>;
	let mut v232: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: bool;
	let mut v298: R<8>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v305: u32;
	let mut v306: R<4>;
	let mut v236: R<4>;
	let mut v239: R<4>;
	let mut v307: bool;
	let mut v321: bool;
	let mut v309: R<4>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v326: R<4>;
	let mut v329: R<4>;
	let mut v310: R<4>;
	let mut v312: R<4>;
	let mut v313: R<4>;
	let mut v314: f32;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v317: R<4>;
	let mut v318: R<4>;
	let mut v319: bool;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v332: bool;
	let mut v477: R<4>;
	let mut v479: R<4>;
	let mut v480: R<4>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v491: R<4>;
	let mut v492: R<4>;
	let mut v493: R<4>;
	let mut v496: R<4>;
	let mut v497: R<4>;
	let mut v250: R<4>;
	let mut v253: R<4>;
	let mut v336: R<4>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v345: R<4>;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v350: R<4>;
	let mut v354: R<4>;
	let mut v359: R<4>;
	let mut v364: R<4>;
	let mut v369: R<4>;
	let mut v373: R<4>;
	let mut v420: R<4>;
	let mut v375: R<4>;
	let mut v379: R<4>;
	let mut v384: R<4>;
	let mut v389: R<4>;
	let mut v394: R<4>;
	let mut v399: R<4>;
	let mut v404: R<4>;
	let mut v409: R<4>;
	let mut v414: R<4>;
	let mut v418: R<4>;
	let mut v499: R<4>;
	let mut v257: R<4>;
	let mut v260: R<4>;
	let mut v421: R<4>;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v432: R<4>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v436: bool;
	let mut v441: R<8>;
	let mut v443: R<4>;
	let mut v444: R<4>;
	let mut v445: R<4>;
	let mut v446: R<4>;
	let mut v451: R<4>;
	let mut v457: R<4>;
	let mut v460: R<4>;
	let mut v264: R<4>;
	let mut v267: R<4>;
	let mut v463: R<4>;
	let mut v467: R<4>;
	let mut v470: R<4>;
	let mut v472: u32;
	let mut v271: R<4>;
	let mut v274: R<4>;
	let mut v276: R<4>;
	let mut v278: R<4>;
	let mut v280: R<4>;
	let mut v282: R<4>;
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
		v112 = bsl_r(v19, { let w0 = words4(v111); let w1 = words4(splat(v110 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
		v113 = bsl_r(v19, { let w0 = words4(v111); let w1 = words4(splat(v110 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = bsl_r(v19, { let w0 = words4(v115); let w1 = words4(splat(v116 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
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
				if ((0u32 < v69)) {
					v140 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(0u64), v119[0], v119[1], v119[2], v119[3]);
					v143 = v140;
					break 'b15;
				} else {
					v143 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				if ((1u32 < v69)) {
					v147 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(32u64), v119[0], v119[1], v119[2], v119[3]);
					v150 = v147;
					break 'b21;
				} else {
					v150 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v154 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(64u64), v119[0], v119[1], v119[2], v119[3]);
					v157 = v154;
					break 'b24;
				} else {
					v157 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v161 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(96u64), v119[0], v119[1], v119[2], v119[3]);
					v164 = v161;
					break 'b27;
				} else {
					v164 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v168 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(128u64), v119[0], v119[1], v119[2], v119[3]);
					v171 = v168;
					break 'b30;
				} else {
					v171 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v175 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(160u64), v119[0], v119[1], v119[2], v119[3]);
					v178 = v175;
					break 'b33;
				} else {
					v178 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v182 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(192u64), v119[0], v119[1], v119[2], v119[3]);
					v185 = v182;
					break 'b36;
				} else {
					v185 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v189 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(224u64), v119[0], v119[1], v119[2], v119[3]);
					v192 = v189;
					break 'b39;
				} else {
					v192 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v194 = orr_r(v143, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v150.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v196 = orr_r(v157, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v164.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v198 = orr_r(v171, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v200 = orr_r(v185, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				if ((!v131)) {
					'b45: {
						if ((8u32 < v69)) {
							v222 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(256u64), v119[0], v119[1], v119[2], v119[3]);
							v225 = v222;
							break 'b45;
						} else {
							v225 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v229 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(288u64), v119[0], v119[1], v119[2], v119[3]);
							v232 = v229;
							break 'b51;
						} else {
							v232 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v236 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(320u64), v119[0], v119[1], v119[2], v119[3]);
							v239 = v236;
							break 'b57;
						} else {
							v239 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v243 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(352u64), v119[0], v119[1], v119[2], v119[3]);
							v246 = v243;
							break 'b65;
						} else {
							v246 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						if ((12u32 < v69)) {
							v250 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(384u64), v119[0], v119[1], v119[2], v119[3]);
							v253 = v250;
							break 'b74;
						} else {
							v253 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						if ((13u32 < v69)) {
							v257 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(416u64), v119[0], v119[1], v119[2], v119[3]);
							v260 = v257;
							break 'b82;
						} else {
							v260 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v264 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(448u64), v119[0], v119[1], v119[2], v119[3]);
							v267 = v264;
							break 'b88;
						} else {
							v267 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v271 = i2ac269fc46db248c(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(480u64), v119[0], v119[1], v119[2], v119[3]);
							v274 = v271;
							break 'b93;
						} else {
							v274 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v276 = orr_r(v225, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v232.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v278 = orr_r(v239, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v246.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v280 = orr_r(v253, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v260.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v282 = orr_r(v267, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v274.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					(v206, v207, v208, v209) = (v276, v278, v280, v282);
					break 'b44;
				} else {
					(v206, v207, v208, v209) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v210 = add_r(v117, splat(1u32 as u32));
			v214 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v128, v210), 4);
			v218 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v128, v117), 4);
			v219 = add_r(v218, v113);
			(v284, v285, v286, v287, v288) = (v128, v219, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v289 = any(&v284);
				if v289 {
					v292 = clt_r(v285, v214);
					v293 = and_r(v284, v292);
					v294 = any(&v293);
					if v294 {
						v298 = mul64(cat_w(v285, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
						v300 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v293, v285), 4);
						v301 = v300;
						(v304, v305, v306) = (v293, 0u32, v301);
						'l56: loop {
							'b64: {
								v307 = any(&v304);
								if v307 {
									'b66: {
										v321 = (v305 < v71);
										if v321 {
											v326 = bsl_r(v304, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v306.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v321 { u32::MAX } else { 0 }));
											v329 = v326;
											break 'b66;
										} else {
											v329 = splat(if v321 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v330 = v329;
									v331 = and_r(v304, v330);
									v332 = any(&v331);
									if v332 {
										'b81: {
											v336 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v306.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v340 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v331, v336), 4);
											v341 = add_r(v336, splat(1u32 as u32));
											v345 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v331, v341), 4);
											v346 = and_r(v340, splat(65535u32 as u32));
											v347 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v340.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											if v131 {
												v350 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v346.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v354 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v350, splat(0u32 as u32)), splat(1))), v194);
												v359 = orr_r(v354, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v350, splat(1u32 as u32)), splat(1))), v196));
												v364 = orr_r(v359, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v350, splat(2u32 as u32)), splat(1))), v198));
												v369 = orr_r(v364, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v350, splat(3u32 as u32)), splat(1))), v200));
												v373 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v369.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v346, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v420 = v373;
												break 'b81;
											} else {
												v375 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v346.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v379 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(0u32 as u32)), splat(1))), v194);
												v384 = orr_r(v379, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(1u32 as u32)), splat(1))), v196));
												v389 = orr_r(v384, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(2u32 as u32)), splat(1))), v198));
												v394 = orr_r(v389, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(3u32 as u32)), splat(1))), v200));
												v399 = orr_r(v394, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(4u32 as u32)), splat(1))), v206));
												v404 = orr_r(v399, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(5u32 as u32)), splat(1))), v207));
												v409 = orr_r(v404, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(6u32 as u32)), splat(1))), v208));
												v414 = orr_r(v409, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(7u32 as u32)), splat(1))), v209));
												v418 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v414.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v346, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v420 = v418;
												break 'b81;
											}
										}
										'b87: {
											v421 = ceq_r(v347, splat(1u32 as u32));
											v422 = clt_r(v420, v345);
											v423 = and_r(v421, splat(1));
											v425 = and_r(v423, and_r(v422, splat(1)));
											v426 = ceq_r(v347, splat(0u32 as u32));
											v427 = ceq_r(v420, v345);
											v428 = and_r(v426, splat(1));
											v432 = cne_r(orr_r(v425, and_r(v428, and_r(v427, splat(1)))), R([vdupq_n_u32(0); 4]));
											v434 = ceq_r(v347, splat(2u32 as u32));
											v435 = and_r(v331, v434);
											v436 = any(&v435);
											if v436 {
												v441 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v345, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
												v443 = and_r(v420, splat(0xffff));
												v444 = clt_r(v443, splat(512u32 as u32));
												v445 = v444;
												v446 = and_r(v435, v445);
												v451 = lda_u32(add64(v441, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v443.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v446);
												v457 = bsl_r(v435, and_r(v444, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v451.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v443, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v432);
												v460 = v457;
												break 'b87;
											} else {
												v460 = v432;
												break 'b87;
											}
										}
										v463 = add_r(v336, sub_r(splat(3u32 as u32), and_r(v460, splat(1))));
										v467 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v331, v463), 4);
										v470 = bsl_r(v331, v467, v306);
										if v332 {
											v472 = v305.wrapping_add(1u32);
											(v304, v305, v306) = (v331, v472, v470);
											continue 'l56;
										} else {
											v309 = v470;
											break 'b64;
										}
									} else {
										v309 = v306;
										break 'b64;
									}
								} else {
									v309 = v306;
									break 'b64;
								}
							}
							'b73: {
								v310 = v309;
								v312 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v310.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v313 = and_r(v293, v312);
								v314 = f32::from_bits(2143289344u32 as u32);
								v315 = bsl_r(v313, splat(v314.to_bits()), v287);
								v316 = bsl_r(v313, splat(v314.to_bits()), v288);
								v317 = orr_r(v286, v313);
								v318 = bic_r(v293, v317);
								v319 = any(&v318);
								if v319 {
									v477 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v310, splat((1i64 as i32) as u32)));
									v479 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v318, v285), 4);
									v480 = mul_r(splat(2u32 as u32), v477);
									v484 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v318, v480), 4);
									v485 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v479.0[r], v484.0[r], v316.0[r]); r += 1; } R(_o) };
									v486 = bsl_r(v318, v485, v316);
									v487 = add_r(v480, splat(1u32 as u32));
									v491 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v318, v487), 4);
									v492 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v479.0[r], v491.0[r], v315.0[r]); r += 1; } R(_o) };
									v493 = bsl_r(v318, v492, v315);
									(v496, v497) = (v493, v486);
									break 'b73;
								} else {
									(v496, v497) = (v315, v316);
									break 'b73;
								}
							}
							if v319 {
								v499 = add_r(v285, splat(v73 as u32));
								(v284, v285, v286, v287, v288) = (v318, v499, v317, v496, v497);
								continue 'l46;
							} else {
								(v135, v136) = (v497, v496);
								break 'b14;
							}
						}
					} else {
						(v135, v136) = (v288, v287);
						break 'b14;
					}
				} else {
					(v135, v136) = (v288, v287);
					break 'b14;
				}
			}
		} else {
			(v135, v136) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v503 = mul_r(splat((2i64 as i32) as u32), v107);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(v503), splat64(4u64 as u64))), v19, v135);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v503, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v19, v136);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(16) as *mut R<4>).write_unaligned(v19);
	(st.add(80) as *mut u32).write_unaligned(v73);
	(st.add(96) as *mut u32).write_unaligned(v110);
	(st.add(112) as *mut R<4>).write_unaligned(v112);
	(st.add(176) as *mut R<4>).write_unaligned(v113);
	(st.add(240) as *mut R<4>).write_unaligned(v121);
	(st.add(304) as *mut R<4>).write_unaligned(v126);
	(st.add(368) as *mut R<4>).write_unaligned(v128);
	(st.add(432) as *mut bool).write_unaligned(v129);
	(st.add(448) as *mut R<4>).write_unaligned(v135);
	(st.add(512) as *mut R<4>).write_unaligned(v136);
	return 1;
}

/// `predictForest1LaneKernel`'s chunk of every lane.
pub(super) unsafe fn iec9cad4a1493a86a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v17: R<4>;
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
	let mut v29: u32;
	let mut v35: R<4>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v100: u32;
	let mut v101: R<4>;
	let mut v102: u32;
	let mut v103: R<4>;
	let mut v106: u32;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: bool;
	let mut v90: u32;
	let mut v95: u32;
	let mut v114: u32;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v120: bool;
	let mut v121: bool;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v163: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: bool;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v444: R<4>;
	let mut v445: R<4>;
	let mut v446: R<4>;
	let mut v447: R<4>;
	let mut v448: R<4>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v451: R<4>;
	let mut v452: R<4>;
	let mut v453: R<4>;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v438: R<4>;
	let mut v439: R<4>;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v177: R<4>;
	let mut v456: bool;
	let mut v440: bool;
	let mut v464: R<4>;
	let mut v466: R<4>;
	let mut v467: R<4>;
	let mut v468: bool;
	let mut v458: R<4>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v1471: R<4>;
	let mut v1472: R<4>;
	let mut v1473: R<4>;
	let mut v1474: R<4>;
	let mut v1475: R<4>;
	let mut v1476: R<4>;
	let mut v1468: R<4>;
	let mut v1469: R<4>;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v191: R<4>;
	let mut v472: R<8>;
	let mut v474: R<4>;
	let mut v475: R<4>;
	let mut v477: R<8>;
	let mut v479: R<4>;
	let mut v480: R<4>;
	let mut v482: R<8>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v487: R<8>;
	let mut v489: R<4>;
	let mut v492: R<4>;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v497: R<4>;
	let mut v498: R<4>;
	let mut v499: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v461: R<4>;
	let mut v462: bool;
	let mut v1477: bool;
	let mut v502: bool;
	let mut v1295: R<4>;
	let mut v1296: R<4>;
	let mut v1297: bool;
	let mut v1480: R<4>;
	let mut v1481: R<4>;
	let mut v1482: bool;
	let mut v1723: R<4>;
	let mut v1728: R<4>;
	let mut v197: u64;
	let mut v199: u32;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v205: R<4>;
	let mut v515: bool;
	let mut v504: R<4>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v507: R<4>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: R<4>;
	let mut v511: R<4>;
	let mut v1302: R<4>;
	let mut v1303: R<4>;
	let mut v1304: R<4>;
	let mut v1305: R<4>;
	let mut v1306: R<4>;
	let mut v1307: R<4>;
	let mut v1486: R<8>;
	let mut v1488: R<4>;
	let mut v519: R<4>;
	let mut v522: R<4>;
	let mut v512: R<4>;
	let mut v814: R<4>;
	let mut v815: R<4>;
	let mut v816: R<4>;
	let mut v817: R<4>;
	let mut v1308: bool;
	let mut v1504: R<4>;
	let mut v1505: R<4>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v219: R<4>;
	let mut v524: R<4>;
	let mut v526: R<4>;
	let mut v529: R<4>;
	let mut v530: R<4>;
	let mut v531: bool;
	let mut v818: bool;
	let mut v1311: R<4>;
	let mut v1312: R<4>;
	let mut v1313: bool;
	let mut v1491: R<4>;
	let mut v1492: R<4>;
	let mut v1493: R<4>;
	let mut v1494: R<4>;
	let mut v1495: i32;
	let mut v1506: R<4>;
	let mut v1507: bool;
	let mut v534: R<4>;
	let mut v536: R<8>;
	let mut v538: R<8>;
	let mut v539: u64;
	let mut v541: R<8>;
	let mut v542: R<4>;
	let mut v544: R<4>;
	let mut v545: R<4>;
	let mut v546: R<4>;
	let mut v548: R<4>;
	let mut v549: R<4>;
	let mut v550: R<4>;
	let mut v554: R<4>;
	let mut v556: R<4>;
	let mut v557: R<4>;
	let mut v558: R<4>;
	let mut v560: R<4>;
	let mut v561: R<4>;
	let mut v563: R<4>;
	let mut v568: R<4>;
	let mut v569: bool;
	let mut v823: R<4>;
	let mut v826: R<4>;
	let mut v827: R<4>;
	let mut v828: bool;
	let mut v820: R<4>;
	let mut v821: R<4>;
	let mut v1317: R<8>;
	let mut v1319: R<4>;
	let mut v1322: R<4>;
	let mut v1323: i32;
	let mut v1324: R<4>;
	let mut v1325: R<4>;
	let mut v1497: R<4>;
	let mut v1498: R<4>;
	let mut v1499: R<4>;
	let mut v1500: R<4>;
	let mut v1501: R<4>;
	let mut v1502: bool;
	let mut v1678: R<4>;
	let mut v1679: R<4>;
	let mut v1680: f32;
	let mut v1681: R<4>;
	let mut v1682: R<4>;
	let mut v1683: R<4>;
	let mut v1684: R<4>;
	let mut v1685: R<4>;
	let mut v1686: bool;
	let mut v1689: R<4>;
	let mut v1690: R<4>;
	let mut v1691: R<4>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v575: R<8>;
	let mut v577: R<4>;
	let mut v578: R<4>;
	let mut v579: R<4>;
	let mut v580: R<4>;
	let mut v585: R<4>;
	let mut v591: R<4>;
	let mut v594: R<4>;
	let mut v832: R<4>;
	let mut v834: R<8>;
	let mut v836: R<8>;
	let mut v837: u64;
	let mut v839: R<8>;
	let mut v840: R<4>;
	let mut v842: R<4>;
	let mut v843: R<4>;
	let mut v844: R<4>;
	let mut v846: R<4>;
	let mut v847: R<4>;
	let mut v848: R<4>;
	let mut v852: R<4>;
	let mut v854: R<4>;
	let mut v855: R<4>;
	let mut v856: R<4>;
	let mut v858: R<4>;
	let mut v859: R<4>;
	let mut v861: R<4>;
	let mut v866: R<4>;
	let mut v867: bool;
	let mut v907: R<4>;
	let mut v908: R<4>;
	let mut v909: R<4>;
	let mut v910: R<4>;
	let mut v1326: bool;
	let mut v1517: R<4>;
	let mut v1519: R<8>;
	let mut v1521: R<8>;
	let mut v1522: u64;
	let mut v1524: R<8>;
	let mut v1525: R<4>;
	let mut v1527: R<4>;
	let mut v1528: R<4>;
	let mut v1529: R<4>;
	let mut v1532: R<4>;
	let mut v1533: R<4>;
	let mut v1699: R<4>;
	let mut v1701: R<4>;
	let mut v1702: R<4>;
	let mut v1706: R<8>;
	let mut v1709: R<4>;
	let mut v1710: R<4>;
	let mut v1711: R<4>;
	let mut v1715: R<4>;
	let mut v1716: R<4>;
	let mut v1717: R<4>;
	let mut v1692: R<4>;
	let mut v1693: R<4>;
	let mut v1694: bool;
	let mut v595: R<4>;
	let mut v596: R<4>;
	let mut v597: R<4>;
	let mut v602: R<4>;
	let mut v604: R<4>;
	let mut v606: R<8>;
	let mut v608: R<8>;
	let mut v610: R<8>;
	let mut v611: R<4>;
	let mut v613: R<4>;
	let mut v614: R<4>;
	let mut v615: R<4>;
	let mut v617: R<4>;
	let mut v618: R<4>;
	let mut v619: R<4>;
	let mut v623: R<4>;
	let mut v625: R<4>;
	let mut v626: R<4>;
	let mut v627: R<4>;
	let mut v629: R<4>;
	let mut v630: R<4>;
	let mut v632: R<4>;
	let mut v637: R<4>;
	let mut v638: bool;
	let mut v873: R<8>;
	let mut v875: R<4>;
	let mut v876: R<4>;
	let mut v877: R<4>;
	let mut v878: R<4>;
	let mut v883: R<4>;
	let mut v889: R<4>;
	let mut v892: R<4>;
	let mut v911: bool;
	let mut v1342: u32;
	let mut v1343: bool;
	let mut v1328: R<4>;
	let mut v1329: R<4>;
	let mut v1535: R<4>;
	let mut v1539: R<4>;
	let mut v1544: R<4>;
	let mut v1549: R<4>;
	let mut v1554: R<4>;
	let mut v1558: R<4>;
	let mut v1561: R<4>;
	let mut v1720: R<4>;
	let mut v239: u64;
	let mut v241: u32;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v247: R<4>;
	let mut v643: R<8>;
	let mut v645: R<4>;
	let mut v646: R<4>;
	let mut v647: R<4>;
	let mut v648: R<4>;
	let mut v653: R<4>;
	let mut v659: R<4>;
	let mut v662: R<4>;
	let mut v893: R<4>;
	let mut v894: R<4>;
	let mut v895: R<4>;
	let mut v900: R<4>;
	let mut v901: R<4>;
	let mut v902: bool;
	let mut v916: R<4>;
	let mut v919: R<4>;
	let mut v920: R<4>;
	let mut v921: bool;
	let mut v913: R<4>;
	let mut v914: R<4>;
	let mut v1347: R<4>;
	let mut v1350: R<4>;
	let mut v1330: R<4>;
	let mut v1332: R<4>;
	let mut v1333: R<4>;
	let mut v1334: f32;
	let mut v1335: R<4>;
	let mut v1336: R<4>;
	let mut v1337: R<4>;
	let mut v1338: R<4>;
	let mut v1339: R<4>;
	let mut v1340: bool;
	let mut v1563: R<4>;
	let mut v1564: R<4>;
	let mut v1565: R<4>;
	let mut v1567: R<4>;
	let mut v1568: bool;
	let mut v1570: R<4>;
	let mut v1574: R<4>;
	let mut v1579: R<4>;
	let mut v1584: R<4>;
	let mut v1589: R<4>;
	let mut v1594: R<4>;
	let mut v1599: R<4>;
	let mut v1604: R<4>;
	let mut v1609: R<4>;
	let mut v1613: R<4>;
	let mut v1618: R<8>;
	let mut v1622: R<4>;
	let mut v1623: R<4>;
	let mut v1668: i32;
	let mut v663: R<4>;
	let mut v664: R<4>;
	let mut v665: R<4>;
	let mut v670: R<4>;
	let mut v672: R<4>;
	let mut v674: R<8>;
	let mut v676: R<8>;
	let mut v678: R<8>;
	let mut v679: R<4>;
	let mut v681: R<4>;
	let mut v682: R<4>;
	let mut v683: R<4>;
	let mut v685: R<4>;
	let mut v686: R<4>;
	let mut v687: R<4>;
	let mut v691: R<4>;
	let mut v693: R<4>;
	let mut v694: R<4>;
	let mut v695: R<4>;
	let mut v697: R<4>;
	let mut v698: R<4>;
	let mut v700: R<4>;
	let mut v705: R<4>;
	let mut v706: bool;
	let mut v904: R<4>;
	let mut v925: R<4>;
	let mut v927: R<8>;
	let mut v929: R<8>;
	let mut v930: u64;
	let mut v932: R<8>;
	let mut v933: R<4>;
	let mut v935: R<4>;
	let mut v936: R<4>;
	let mut v937: R<4>;
	let mut v939: R<4>;
	let mut v940: R<4>;
	let mut v941: R<4>;
	let mut v945: R<4>;
	let mut v947: R<4>;
	let mut v948: R<4>;
	let mut v949: R<4>;
	let mut v951: R<4>;
	let mut v952: R<4>;
	let mut v954: R<4>;
	let mut v959: R<4>;
	let mut v960: bool;
	let mut v1000: R<4>;
	let mut v1001: R<4>;
	let mut v1002: R<4>;
	let mut v1003: R<4>;
	let mut v1351: R<4>;
	let mut v1352: R<4>;
	let mut v1353: bool;
	let mut v1435: R<4>;
	let mut v1437: R<4>;
	let mut v1438: R<4>;
	let mut v1442: R<8>;
	let mut v1445: R<4>;
	let mut v1446: R<4>;
	let mut v1447: R<4>;
	let mut v1451: R<4>;
	let mut v1452: R<4>;
	let mut v1453: R<4>;
	let mut v1456: R<4>;
	let mut v1457: R<4>;
	let mut v1626: R<4>;
	let mut v1627: R<4>;
	let mut v1628: R<4>;
	let mut v1630: R<4>;
	let mut v1631: bool;
	let mut v1634: R<4>;
	let mut v253: u64;
	let mut v255: u32;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v261: R<4>;
	let mut v711: R<8>;
	let mut v713: R<4>;
	let mut v714: R<4>;
	let mut v715: R<4>;
	let mut v716: R<4>;
	let mut v721: R<4>;
	let mut v727: R<4>;
	let mut v730: R<4>;
	let mut v966: R<8>;
	let mut v968: R<4>;
	let mut v969: R<4>;
	let mut v970: R<4>;
	let mut v971: R<4>;
	let mut v976: R<4>;
	let mut v982: R<4>;
	let mut v985: R<4>;
	let mut v1004: bool;
	let mut v1356: R<4>;
	let mut v1358: R<8>;
	let mut v1360: R<8>;
	let mut v1361: u64;
	let mut v1363: R<8>;
	let mut v1364: R<4>;
	let mut v1366: R<4>;
	let mut v1367: R<4>;
	let mut v1368: R<4>;
	let mut v1370: R<4>;
	let mut v1371: R<4>;
	let mut v1372: R<4>;
	let mut v1376: R<4>;
	let mut v1378: R<4>;
	let mut v1379: R<4>;
	let mut v1380: R<4>;
	let mut v1382: R<4>;
	let mut v1383: R<4>;
	let mut v1385: R<4>;
	let mut v1390: R<4>;
	let mut v1391: bool;
	let mut v1458: R<4>;
	let mut v1459: R<4>;
	let mut v1460: bool;
	let mut v1647: R<8>;
	let mut v1649: R<4>;
	let mut v1650: R<4>;
	let mut v1651: R<4>;
	let mut v1652: R<4>;
	let mut v1657: R<4>;
	let mut v1663: R<4>;
	let mut v1635: R<4>;
	let mut v1636: R<4>;
	let mut v1637: R<4>;
	let mut v1642: R<4>;
	let mut v731: R<4>;
	let mut v732: R<4>;
	let mut v733: R<4>;
	let mut v738: R<4>;
	let mut v740: R<4>;
	let mut v742: R<8>;
	let mut v744: R<8>;
	let mut v746: R<8>;
	let mut v747: R<4>;
	let mut v749: R<4>;
	let mut v750: R<4>;
	let mut v751: R<4>;
	let mut v753: R<4>;
	let mut v754: R<4>;
	let mut v755: R<4>;
	let mut v759: R<4>;
	let mut v761: R<4>;
	let mut v762: R<4>;
	let mut v763: R<4>;
	let mut v765: R<4>;
	let mut v766: R<4>;
	let mut v768: R<4>;
	let mut v773: R<4>;
	let mut v774: bool;
	let mut v986: R<4>;
	let mut v987: R<4>;
	let mut v988: R<4>;
	let mut v993: R<4>;
	let mut v994: R<4>;
	let mut v995: bool;
	let mut v1009: R<4>;
	let mut v1012: R<4>;
	let mut v1013: R<4>;
	let mut v1014: bool;
	let mut v1006: R<4>;
	let mut v1007: R<4>;
	let mut v1397: R<8>;
	let mut v1399: R<4>;
	let mut v1400: R<4>;
	let mut v1401: R<4>;
	let mut v1402: R<4>;
	let mut v1407: R<4>;
	let mut v1413: R<4>;
	let mut v1416: R<4>;
	let mut v1463: R<4>;
	let mut v271: R<4>;
	let mut v274: R<4>;
	let mut v779: R<8>;
	let mut v781: R<4>;
	let mut v782: R<4>;
	let mut v783: R<4>;
	let mut v784: R<4>;
	let mut v789: R<4>;
	let mut v795: R<4>;
	let mut v798: R<4>;
	let mut v997: R<4>;
	let mut v1018: R<4>;
	let mut v1020: R<8>;
	let mut v1022: R<8>;
	let mut v1023: u64;
	let mut v1025: R<8>;
	let mut v1026: R<4>;
	let mut v1028: R<4>;
	let mut v1029: R<4>;
	let mut v1030: R<4>;
	let mut v1032: R<4>;
	let mut v1033: R<4>;
	let mut v1034: R<4>;
	let mut v1038: R<4>;
	let mut v1040: R<4>;
	let mut v1041: R<4>;
	let mut v1042: R<4>;
	let mut v1044: R<4>;
	let mut v1045: R<4>;
	let mut v1047: R<4>;
	let mut v1052: R<4>;
	let mut v1053: bool;
	let mut v1093: R<4>;
	let mut v1094: R<4>;
	let mut v1095: R<4>;
	let mut v1096: R<4>;
	let mut v1417: R<4>;
	let mut v1418: R<4>;
	let mut v1419: R<4>;
	let mut v1424: R<4>;
	let mut v1425: R<4>;
	let mut v1426: bool;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v280: R<4>;
	let mut v282: R<4>;
	let mut v285: R<4>;
	let mut v287: R<4>;
	let mut v289: R<4>;
	let mut v292: R<4>;
	let mut v293: bool;
	let mut v799: R<4>;
	let mut v800: R<4>;
	let mut v801: R<4>;
	let mut v806: R<4>;
	let mut v807: R<4>;
	let mut v808: bool;
	let mut v1059: R<8>;
	let mut v1061: R<4>;
	let mut v1062: R<4>;
	let mut v1063: R<4>;
	let mut v1064: R<4>;
	let mut v1069: R<4>;
	let mut v1075: R<4>;
	let mut v1078: R<4>;
	let mut v1097: bool;
	let mut v1429: i32;
	let mut v297: R<4>;
	let mut v300: R<4>;
	let mut v303: R<4>;
	let mut v306: R<4>;
	let mut v811: R<4>;
	let mut v1079: R<4>;
	let mut v1080: R<4>;
	let mut v1081: R<4>;
	let mut v1086: R<4>;
	let mut v1087: R<4>;
	let mut v1088: bool;
	let mut v1119: R<4>;
	let mut v1122: R<4>;
	let mut v1123: R<4>;
	let mut v1124: bool;
	let mut v1099: R<4>;
	let mut v1100: R<4>;
	let mut v1090: R<4>;
	let mut v1128: R<4>;
	let mut v1130: R<8>;
	let mut v1132: R<8>;
	let mut v1133: u64;
	let mut v1135: R<8>;
	let mut v1136: R<4>;
	let mut v1138: R<4>;
	let mut v1139: R<4>;
	let mut v1140: R<4>;
	let mut v1142: R<4>;
	let mut v1143: R<4>;
	let mut v1144: R<4>;
	let mut v1148: R<4>;
	let mut v1150: R<4>;
	let mut v1151: R<4>;
	let mut v1152: R<4>;
	let mut v1154: R<4>;
	let mut v1155: R<4>;
	let mut v1157: R<4>;
	let mut v1162: R<4>;
	let mut v1163: bool;
	let mut v1101: R<4>;
	let mut v1103: R<4>;
	let mut v1105: R<4>;
	let mut v1108: R<4>;
	let mut v1109: R<4>;
	let mut v1110: f32;
	let mut v1111: R<4>;
	let mut v1112: R<4>;
	let mut v1113: R<4>;
	let mut v1114: R<4>;
	let mut v1115: R<4>;
	let mut v1116: R<4>;
	let mut v1117: bool;
	let mut v316: u64;
	let mut v318: u32;
	let mut v320: R<4>;
	let mut v321: R<4>;
	let mut v324: R<4>;
	let mut v1169: R<8>;
	let mut v1171: R<4>;
	let mut v1172: R<4>;
	let mut v1173: R<4>;
	let mut v1174: R<4>;
	let mut v1179: R<4>;
	let mut v1185: R<4>;
	let mut v1188: R<4>;
	let mut v1204: R<4>;
	let mut v1206: R<4>;
	let mut v1208: R<4>;
	let mut v1210: R<4>;
	let mut v1213: R<4>;
	let mut v1217: R<8>;
	let mut v1220: R<4>;
	let mut v1224: R<8>;
	let mut v1227: R<4>;
	let mut v1231: R<8>;
	let mut v1234: R<4>;
	let mut v1238: R<8>;
	let mut v1241: R<4>;
	let mut v1242: R<4>;
	let mut v1243: R<4>;
	let mut v1247: R<4>;
	let mut v1248: R<4>;
	let mut v1249: R<4>;
	let mut v1252: R<4>;
	let mut v1253: R<4>;
	let mut v1254: R<4>;
	let mut v1258: R<4>;
	let mut v1259: R<4>;
	let mut v1260: R<4>;
	let mut v1263: R<4>;
	let mut v1264: R<4>;
	let mut v1265: R<4>;
	let mut v1269: R<4>;
	let mut v1270: R<4>;
	let mut v1271: R<4>;
	let mut v1274: R<4>;
	let mut v1275: R<4>;
	let mut v1276: R<4>;
	let mut v1280: R<4>;
	let mut v1281: R<4>;
	let mut v1282: R<4>;
	let mut v1285: R<4>;
	let mut v1286: R<4>;
	let mut v1189: R<4>;
	let mut v1190: R<4>;
	let mut v1191: R<4>;
	let mut v1196: R<4>;
	let mut v1197: R<4>;
	let mut v1198: bool;
	let mut v1287: R<4>;
	let mut v1288: R<4>;
	let mut v1289: bool;
	let mut v330: u64;
	let mut v332: u32;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v338: R<4>;
	let mut v1200: R<4>;
	let mut v1291: R<4>;
	let mut v344: u64;
	let mut v346: u32;
	let mut v348: R<4>;
	let mut v349: R<4>;
	let mut v352: R<4>;
	let mut v358: u64;
	let mut v360: u32;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v366: R<4>;
	let mut v372: u64;
	let mut v374: u32;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v380: R<4>;
	let mut v386: u64;
	let mut v388: u32;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v394: R<4>;
	let mut v400: u64;
	let mut v402: u32;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v408: R<4>;
	let mut v414: u64;
	let mut v416: u32;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v422: R<4>;
	let mut v425: R<4>;
	let mut v428: R<4>;
	let mut v431: R<4>;
	let mut v434: R<4>;
	'b5: {
		v17 = R([vdupq_n_u32(u32::MAX); 4]);
		v18 = (*cx.argv.add(0) as u64);
		v19 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(11) as *const u32).read_unaligned();
		v35 = R([vdupq_n_u32(0); 4]);
		v59 = false;
		v61 = (((v18 as u64)) as *const u32).read_unaligned();
		v63 = (((v18.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v18.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v18.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v28 != 0)) {
			v72 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v76 = (((v28.wrapping_add((((v29 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v72 >= v76)) {
				return;
			} else {
				v81 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v86 = (((v28.wrapping_add((((v29.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v81 >= v86)) {
					return;
				} else {
					v90 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v95 = (((v28.wrapping_add((((v29.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v90 >= v95)) {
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
	v100 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v101 = iota(cx.lid0);
	v102 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v103 = and_r(v101, splat(0xffff));
	v106 = v100.wrapping_mul(((((v102 as u16)) as u32)));
	v108 = add_r(splat(v106 as u32), v103);
	v110 = cge_r(v108, splat(v61 as u32));
	v111 = bic_r(v17, v110);
	v112 = any(&v111);
	if v112 {
		'b16: {
			v114 = v61.checked_div(v63).unwrap_or(0);
			v115 = bsl_r(v111, { let w0 = words4(v108); let w1 = words4(splat(v114 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
			v117 = sub_r(v108, mul_r(v115, splat(v114 as u32)));
			v119 = add_r(mul_r(v117, splat(v63 as u32)), v115);
			v120 = (v65 <= 8u32);
			v121 = (v65 <= 16u32);
			if v121 {
				'b17: {
					if ((0u32 < v65)) {
						v155 = v19.wrapping_add((((0u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v157 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v159 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v155, ((v157 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v160 = v159;
						v163 = v160;
						break 'b17;
					} else {
						v163 = splat(0u32 as u32);
						break 'b17;
					}
				}
				'b24: {
					if ((1u32 < v65)) {
						v169 = v19.wrapping_add((((1u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v171 = (((v20.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v173 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v169, ((v171 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v174 = v173;
						v177 = v174;
						break 'b24;
					} else {
						v177 = splat(0u32 as u32);
						break 'b24;
					}
				}
				'b36: {
					if ((2u32 < v65)) {
						v183 = v19.wrapping_add((((2u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v185 = (((v20.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v187 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v183, ((v185 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v188 = v187;
						v191 = v188;
						break 'b36;
					} else {
						v191 = splat(0u32 as u32);
						break 'b36;
					}
				}
				'b52: {
					if ((3u32 < v65)) {
						v197 = v19.wrapping_add((((3u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v199 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v201 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v197, ((v199 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v202 = v201;
						v205 = v202;
						break 'b52;
					} else {
						v205 = splat(0u32 as u32);
						break 'b52;
					}
				}
				'b68: {
					if ((4u32 < v65)) {
						v211 = v19.wrapping_add((((4u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v213 = (((v20.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v215 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v211, ((v213 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v216 = v215;
						v219 = v216;
						break 'b68;
					} else {
						v219 = splat(0u32 as u32);
						break 'b68;
					}
				}
				'b91: {
					if ((5u32 < v65)) {
						v225 = v19.wrapping_add((((5u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v227 = (((v20.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v229 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v225, ((v227 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v230 = v229;
						v233 = v230;
						break 'b91;
					} else {
						v233 = splat(0u32 as u32);
						break 'b91;
					}
				}
				'b118: {
					if ((6u32 < v65)) {
						v239 = v19.wrapping_add((((6u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v241 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v243 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v239, ((v241 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v244 = v243;
						v247 = v244;
						break 'b118;
					} else {
						v247 = splat(0u32 as u32);
						break 'b118;
					}
				}
				'b147: {
					if ((7u32 < v65)) {
						v253 = v19.wrapping_add((((7u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v255 = (((v20.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v257 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v111[0], v111[1], v111[2], v111[3], v253, ((v255 as u16)), v117[0], v117[1], v117[2], v117[3]);
						v258 = v257;
						v261 = v258;
						break 'b147;
					} else {
						v261 = splat(0u32 as u32);
						break 'b147;
					}
				}
				'b166: {
					if v120 {
						v271 = bsl_r(v111, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v163, v177), v191), v205), v219), v233), v247), v261), splat(256u32 as u32)), splat(if v120 { u32::MAX } else { 0 }));
						v274 = v271;
						break 'b166;
					} else {
						v274 = splat(if v120 { u32::MAX } else { 0 });
						break 'b166;
					}
				}
				v275 = v274;
				v276 = and_r(v111, v275);
				v277 = bic_r(v111, v275);
				v278 = bsl_r(v276, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v280 = orr_r(v163, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v282 = orr_r(v280, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v191.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v285 = bsl_r(v276, orr_r(v282, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v205.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v287 = orr_r(v219, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v233.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v289 = orr_r(v287, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v247.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v292 = bsl_r(v276, orr_r(v289, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v261.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v293 = any(&v277);
				if v293 {
					v297 = bsl_r(v277, orr_r(v163, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v300 = bsl_r(v277, orr_r(v191, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v205.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v303 = bsl_r(v277, orr_r(v219, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v233.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v306 = bsl_r(v277, orr_r(v247, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					if ((!v120)) {
						'b193: {
							if ((8u32 < v65)) {
								v316 = v19.wrapping_add((((8u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v318 = (((v20.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v320 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v316, ((v318 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v321 = v320;
								v324 = v321;
								break 'b193;
							} else {
								v324 = splat(0u32 as u32);
								break 'b193;
							}
						}
						'b202: {
							if ((9u32 < v65)) {
								v330 = v19.wrapping_add((((9u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v332 = (((v20.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v334 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v330, ((v332 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v335 = v334;
								v338 = v335;
								break 'b202;
							} else {
								v338 = splat(0u32 as u32);
								break 'b202;
							}
						}
						'b205: {
							if ((10u32 < v65)) {
								v344 = v19.wrapping_add((((10u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v346 = (((v20.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v348 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v344, ((v346 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v349 = v348;
								v352 = v349;
								break 'b205;
							} else {
								v352 = splat(0u32 as u32);
								break 'b205;
							}
						}
						'b208: {
							if ((11u32 < v65)) {
								v358 = v19.wrapping_add((((11u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v360 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v362 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v358, ((v360 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v363 = v362;
								v366 = v363;
								break 'b208;
							} else {
								v366 = splat(0u32 as u32);
								break 'b208;
							}
						}
						'b211: {
							if ((12u32 < v65)) {
								v372 = v19.wrapping_add((((12u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v374 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v376 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v372, ((v374 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v377 = v376;
								v380 = v377;
								break 'b211;
							} else {
								v380 = splat(0u32 as u32);
								break 'b211;
							}
						}
						'b214: {
							if ((13u32 < v65)) {
								v386 = v19.wrapping_add((((13u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v388 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v390 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v386, ((v388 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v391 = v390;
								v394 = v391;
								break 'b214;
							} else {
								v394 = splat(0u32 as u32);
								break 'b214;
							}
						}
						'b217: {
							if ((14u32 < v65)) {
								v400 = v19.wrapping_add((((14u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v402 = (((v20.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v404 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v400, ((v402 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v405 = v404;
								v408 = v405;
								break 'b217;
							} else {
								v408 = splat(0u32 as u32);
								break 'b217;
							}
						}
						'b220: {
							if ((15u32 < v65)) {
								v414 = v19.wrapping_add((((15u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v416 = (((v20.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v418 = i9dba7304ac74db9f(cx, fp.wrapping_add(27136), v277[0], v277[1], v277[2], v277[3], v414, ((v416 as u16)), v117[0], v117[1], v117[2], v117[3]);
								v419 = v418;
								v422 = v419;
								break 'b220;
							} else {
								v422 = splat(0u32 as u32);
								break 'b220;
							}
						}
						v425 = bsl_r(v277, orr_r(v324, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v338.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v428 = bsl_r(v277, orr_r(v352, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v366.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v431 = bsl_r(v277, orr_r(v380, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v394.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v434 = bsl_r(v277, orr_r(v408, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v422.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v278, v285, v292, v297, v300, v303, v306, v425, v428, v431, v434);
						break 'b16;
					} else {
						(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v278, v285, v292, v297, v300, v303, v306, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b16;
					}
				} else {
					(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (v278, v285, v292, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b16;
				}
			} else {
				(v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b16;
			}
		}
		'b23: {
			v141 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v111, v115), 4);
			v142 = add_r(v115, splat(1u32 as u32));
			v146 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v111, v142), 4);
			v147 = v127;
			v148 = and_r(v111, v147);
			v149 = bic_r(v111, v147);
			v150 = any(&v148);
			if v150 {
				(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455) = (v148, v141, v35, splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()), splat(if false { u32::MAX } else { 0 }));
				'l22: loop {
					'b33: {
						v456 = any(&v442);
						if v456 {
							v464 = add_r(v443, splat(4u32 as u32));
							v466 = cle_r(v464, v146);
							v467 = and_r(v442, v466);
							v468 = any(&v467);
							if v468 {
								v472 = mul64(cat_w(v443, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v474 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v467, v443), 4);
								v475 = add_r(v443, splat(1u32 as u32));
								v477 = mul64(cat_w(v475, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v479 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v467, v475), 4);
								v480 = add_r(v443, splat(2u32 as u32));
								v482 = mul64(cat_w(v480, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v484 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v467, v480), 4);
								v485 = add_r(v443, splat(3u32 as u32));
								v487 = mul64(cat_w(v485, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v489 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v467, v485), 4);
								(v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v467, splat(0u32 as u32), v474, v479, v484, v489, v445, v446, v447, v448);
								'l37: loop {
									'b55: {
										v502 = any(&v492);
										if v502 {
											'b61: {
												v515 = (words4(clt_r(v493, splat(v67 as u32)))[first(&v492) & 15] != 0);
												if v515 {
													v519 = bsl_r(v492, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v494.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v515 { u32::MAX } else { 0 }));
													v522 = v519;
													break 'b61;
												} else {
													v522 = splat(if v515 { u32::MAX } else { 0 });
													break 'b61;
												}
											}
											v524 = and_r(v522, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v495.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v526 = and_r(v524, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v496.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v529 = and_r(v526, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v497.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v530 = and_r(v492, v529);
											v531 = any(&v530);
											if v531 {
												'b92: {
													v534 = mul_r(v494, splat(2u32 as u32));
													v536 = mul64(cat_w(v534, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v538 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v530, v534), 8);
													v539 = v21.wrapping_add(8u64);
													v541 = ld_u64((0u64.wrapping_add((v539 as u64))) as *const u8, ix_on(v530, v534), 8);
													v542 = lo::<4, 8>(v538);
													v544 = lo::<4, 8>(shr64(v538, (32u64 as u32) % 64));
													v545 = and_r(v542, splat(65535u32 as u32));
													v546 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v542.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v548 = clt_r(v545, splat(4u32 as u32));
													v549 = bic_r(v530, v548);
													v550 = bsl_r(v549, v129, v128);
													v554 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v550.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v545, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v556 = clt_r(v546, splat(2u32 as u32));
													v557 = and_r(v530, v556);
													v558 = bic_r(v530, v556);
													v560 = ceq_r(v546, splat(1u32 as u32));
													v561 = bic_r(v557, v560);
													v563 = and_r(clt_r(v554, v544), splat(1));
													v568 = bsl_r(v557, cne_r(bsl_r(v561, and_r(ceq_r(v554, v544), splat(1)), v563), R([vdupq_n_u32(0); 4])), v498);
													v569 = any(&v558);
													if v569 {
														v575 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v544, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v577 = and_r(v554, splat(0xffff));
														v578 = clt_r(v577, splat(512u32 as u32));
														v579 = v578;
														v580 = and_r(v558, v579);
														v585 = lda_u32(add64(v575, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v577.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v580);
														v591 = bsl_r(v558, and_r(v578, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v585.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v577, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v568);
														v594 = v591;
														break 'b92;
													} else {
														v594 = v568;
														break 'b92;
													}
												}
												'b119: {
													v595 = v594;
													v596 = bic_r(v530, v595);
													v597 = lo::<4, 8>(v541);
													v602 = bsl_r(v530, bsl_r(v596, (lo::<4, 8>(shr64(v541, (32u64 as u32) % 64))), v597), v494);
													v604 = mul_r(v495, splat(2u32 as u32));
													v606 = mul64(cat_w(v604, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v608 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v530, v604), 8);
													v610 = ld_u64((0u64.wrapping_add((v539 as u64))) as *const u8, ix_on(v530, v604), 8);
													v611 = lo::<4, 8>(v608);
													v613 = lo::<4, 8>(shr64(v608, (32u64 as u32) % 64));
													v614 = and_r(v611, splat(65535u32 as u32));
													v615 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v611.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v617 = clt_r(v614, splat(4u32 as u32));
													v618 = bic_r(v530, v617);
													v619 = bsl_r(v618, v129, v128);
													v623 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v619.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v614, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v625 = clt_r(v615, splat(2u32 as u32));
													v626 = and_r(v530, v625);
													v627 = bic_r(v530, v625);
													v629 = ceq_r(v615, splat(1u32 as u32));
													v630 = bic_r(v626, v629);
													v632 = and_r(clt_r(v623, v613), splat(1));
													v637 = bsl_r(v626, cne_r(bsl_r(v630, and_r(ceq_r(v623, v613), splat(1)), v632), R([vdupq_n_u32(0); 4])), v499);
													v638 = any(&v627);
													if v638 {
														v643 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v613, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v645 = and_r(v623, splat(0xffff));
														v646 = clt_r(v645, splat(512u32 as u32));
														v647 = v646;
														v648 = and_r(v627, v647);
														v653 = lda_u32(add64(v643, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v645.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v648);
														v659 = bsl_r(v627, and_r(v646, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v653.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v645, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v637);
														v662 = v659;
														break 'b119;
													} else {
														v662 = v637;
														break 'b119;
													}
												}
												'b148: {
													v663 = v662;
													v664 = bic_r(v530, v663);
													v665 = lo::<4, 8>(v610);
													v670 = bsl_r(v530, bsl_r(v664, (lo::<4, 8>(shr64(v610, (32u64 as u32) % 64))), v665), v495);
													v672 = mul_r(v496, splat(2u32 as u32));
													v674 = mul64(cat_w(v672, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v676 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v530, v672), 8);
													v678 = ld_u64((0u64.wrapping_add((v539 as u64))) as *const u8, ix_on(v530, v672), 8);
													v679 = lo::<4, 8>(v676);
													v681 = lo::<4, 8>(shr64(v676, (32u64 as u32) % 64));
													v682 = and_r(v679, splat(65535u32 as u32));
													v683 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v679.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v685 = clt_r(v682, splat(4u32 as u32));
													v686 = bic_r(v530, v685);
													v687 = bsl_r(v686, v129, v128);
													v691 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v687.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v682, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v693 = clt_r(v683, splat(2u32 as u32));
													v694 = and_r(v530, v693);
													v695 = bic_r(v530, v693);
													v697 = ceq_r(v683, splat(1u32 as u32));
													v698 = bic_r(v694, v697);
													v700 = and_r(clt_r(v691, v681), splat(1));
													v705 = bsl_r(v694, cne_r(bsl_r(v698, and_r(ceq_r(v691, v681), splat(1)), v700), R([vdupq_n_u32(0); 4])), v500);
													v706 = any(&v695);
													if v706 {
														v711 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v681, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v713 = and_r(v691, splat(0xffff));
														v714 = clt_r(v713, splat(512u32 as u32));
														v715 = v714;
														v716 = and_r(v695, v715);
														v721 = lda_u32(add64(v711, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v713.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v716);
														v727 = bsl_r(v695, and_r(v714, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v721.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v713, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v705);
														v730 = v727;
														break 'b148;
													} else {
														v730 = v705;
														break 'b148;
													}
												}
												'b167: {
													v731 = v730;
													v732 = bic_r(v530, v731);
													v733 = lo::<4, 8>(v678);
													v738 = bsl_r(v530, bsl_r(v732, (lo::<4, 8>(shr64(v678, (32u64 as u32) % 64))), v733), v496);
													v740 = mul_r(v497, splat(2u32 as u32));
													v742 = mul64(cat_w(v740, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v744 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v530, v740), 8);
													v746 = ld_u64((0u64.wrapping_add((v539 as u64))) as *const u8, ix_on(v530, v740), 8);
													v747 = lo::<4, 8>(v744);
													v749 = lo::<4, 8>(shr64(v744, (32u64 as u32) % 64));
													v750 = and_r(v747, splat(65535u32 as u32));
													v751 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v747.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v753 = clt_r(v750, splat(4u32 as u32));
													v754 = bic_r(v530, v753);
													v755 = bsl_r(v754, v129, v128);
													v759 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v755.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v750, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v761 = clt_r(v751, splat(2u32 as u32));
													v762 = and_r(v530, v761);
													v763 = bic_r(v530, v761);
													v765 = ceq_r(v751, splat(1u32 as u32));
													v766 = bic_r(v762, v765);
													v768 = and_r(clt_r(v759, v749), splat(1));
													v773 = bsl_r(v762, cne_r(bsl_r(v766, and_r(ceq_r(v759, v749), splat(1)), v768), R([vdupq_n_u32(0); 4])), v501);
													v774 = any(&v763);
													if v774 {
														v779 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v749, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v781 = and_r(v759, splat(0xffff));
														v782 = clt_r(v781, splat(512u32 as u32));
														v783 = v782;
														v784 = and_r(v763, v783);
														v789 = lda_u32(add64(v779, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v781.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v784);
														v795 = bsl_r(v763, and_r(v782, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v789.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v781, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v773);
														v798 = v795;
														break 'b167;
													} else {
														v798 = v773;
														break 'b167;
													}
												}
												v799 = v798;
												v800 = bic_r(v530, v799);
												v801 = lo::<4, 8>(v746);
												v806 = bsl_r(v530, bsl_r(v800, (lo::<4, 8>(shr64(v746, (32u64 as u32) % 64))), v801), v497);
												v807 = bic_r(v530, v110);
												v808 = any(&v807);
												if v808 {
													v811 = bsl_r(v807, add_r(v493, splat(1u32 as u32)), v493);
													(v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v807, v811, v602, v670, v738, v806, v594, v662, v730, v798);
													continue 'l37;
												} else {
													(v504, v505, v506, v507, v508, v509, v510, v511) = (v602, v670, v738, v806, v594, v662, v730, v798);
													break 'b55;
												}
											} else {
												(v504, v505, v506, v507, v508, v509, v510, v511) = (v494, v495, v496, v497, v498, v499, v500, v501);
												break 'b55;
											}
										} else {
											(v504, v505, v506, v507, v508, v509, v510, v511) = (v494, v495, v496, v497, v498, v499, v500, v501);
											break 'b55;
										}
									}
									v512 = bic_r(v467, v110);
									(v814, v815, v816, v817) = (v512, v493, v504, v449);
									'l62: loop {
										'b84: {
											v818 = any(&v814);
											if v818 {
												v823 = clt_r(v815, splat(v67 as u32));
												v826 = and_r(v823, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v816.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
												v827 = and_r(v814, v826);
												v828 = any(&v827);
												if v828 {
													'b107: {
														v832 = mul_r(v816, splat(2u32 as u32));
														v834 = mul64(cat_w(v832, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
														v836 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v827, v832), 8);
														v837 = v21.wrapping_add(8u64);
														v839 = ld_u64((0u64.wrapping_add((v837 as u64))) as *const u8, ix_on(v827, v832), 8);
														v840 = lo::<4, 8>(v836);
														v842 = lo::<4, 8>(shr64(v836, (32u64 as u32) % 64));
														v843 = and_r(v840, splat(65535u32 as u32));
														v844 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v840.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v846 = clt_r(v843, splat(4u32 as u32));
														v847 = bic_r(v827, v846);
														v848 = bsl_r(v847, v129, v128);
														v852 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v848.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v843, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v854 = clt_r(v844, splat(2u32 as u32));
														v855 = and_r(v827, v854);
														v856 = bic_r(v827, v854);
														v858 = ceq_r(v844, splat(1u32 as u32));
														v859 = bic_r(v855, v858);
														v861 = and_r(clt_r(v852, v842), splat(1));
														v866 = bsl_r(v855, cne_r(bsl_r(v859, and_r(ceq_r(v852, v842), splat(1)), v861), R([vdupq_n_u32(0); 4])), v817);
														v867 = any(&v856);
														if v867 {
															v873 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v842, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
															v875 = and_r(v852, splat(0xffff));
															v876 = clt_r(v875, splat(512u32 as u32));
															v877 = v876;
															v878 = and_r(v856, v877);
															v883 = lda_u32(add64(v873, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v875.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v878);
															v889 = bsl_r(v856, and_r(v876, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v883.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v875, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v866);
															v892 = v889;
															break 'b107;
														} else {
															v892 = v866;
															break 'b107;
														}
													}
													v893 = v892;
													v894 = bic_r(v827, v893);
													v895 = lo::<4, 8>(v839);
													v900 = bsl_r(v827, bsl_r(v894, (lo::<4, 8>(shr64(v839, (32u64 as u32) % 64))), v895), v816);
													v901 = bic_r(v827, v110);
													v902 = any(&v901);
													if v902 {
														v904 = add_r(v815, splat(1u32 as u32));
														(v814, v815, v816, v817) = (v901, v904, v900, v892);
														continue 'l62;
													} else {
														(v820, v821) = (v900, v892);
														break 'b84;
													}
												} else {
													(v820, v821) = (v816, v817);
													break 'b84;
												}
											} else {
												(v820, v821) = (v816, v817);
												break 'b84;
											}
										}
										(v907, v908, v909, v910) = (v512, v493, v505, v450);
										'l95: loop {
											'b124: {
												v911 = any(&v907);
												if v911 {
													v916 = clt_r(v908, splat(v67 as u32));
													v919 = and_r(v916, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v909.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
													v920 = and_r(v907, v919);
													v921 = any(&v920);
													if v921 {
														'b149: {
															v925 = mul_r(v909, splat(2u32 as u32));
															v927 = mul64(cat_w(v925, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
															v929 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v920, v925), 8);
															v930 = v21.wrapping_add(8u64);
															v932 = ld_u64((0u64.wrapping_add((v930 as u64))) as *const u8, ix_on(v920, v925), 8);
															v933 = lo::<4, 8>(v929);
															v935 = lo::<4, 8>(shr64(v929, (32u64 as u32) % 64));
															v936 = and_r(v933, splat(65535u32 as u32));
															v937 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v933.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v939 = clt_r(v936, splat(4u32 as u32));
															v940 = bic_r(v920, v939);
															v941 = bsl_r(v940, v129, v128);
															v945 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v941.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v936, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v947 = clt_r(v937, splat(2u32 as u32));
															v948 = and_r(v920, v947);
															v949 = bic_r(v920, v947);
															v951 = ceq_r(v937, splat(1u32 as u32));
															v952 = bic_r(v948, v951);
															v954 = and_r(clt_r(v945, v935), splat(1));
															v959 = bsl_r(v948, cne_r(bsl_r(v952, and_r(ceq_r(v945, v935), splat(1)), v954), R([vdupq_n_u32(0); 4])), v910);
															v960 = any(&v949);
															if v960 {
																v966 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v935, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v968 = and_r(v945, splat(0xffff));
																v969 = clt_r(v968, splat(512u32 as u32));
																v970 = v969;
																v971 = and_r(v949, v970);
																v976 = lda_u32(add64(v966, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v968.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v971);
																v982 = bsl_r(v949, and_r(v969, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v976.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v968, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v959);
																v985 = v982;
																break 'b149;
															} else {
																v985 = v959;
																break 'b149;
															}
														}
														v986 = v985;
														v987 = bic_r(v920, v986);
														v988 = lo::<4, 8>(v932);
														v993 = bsl_r(v920, bsl_r(v987, (lo::<4, 8>(shr64(v932, (32u64 as u32) % 64))), v988), v909);
														v994 = bic_r(v920, v110);
														v995 = any(&v994);
														if v995 {
															v997 = add_r(v908, splat(1u32 as u32));
															(v907, v908, v909, v910) = (v994, v997, v993, v985);
															continue 'l95;
														} else {
															(v913, v914) = (v993, v985);
															break 'b124;
														}
													} else {
														(v913, v914) = (v909, v910);
														break 'b124;
													}
												} else {
													(v913, v914) = (v909, v910);
													break 'b124;
												}
											}
											(v1000, v1001, v1002, v1003) = (v512, v493, v506, v451);
											'l138: loop {
												'b164: {
													v1004 = any(&v1000);
													if v1004 {
														v1009 = clt_r(v1001, splat(v67 as u32));
														v1012 = and_r(v1009, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1002.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1013 = and_r(v1000, v1012);
														v1014 = any(&v1013);
														if v1014 {
															'b177: {
																v1018 = mul_r(v1002, splat(2u32 as u32));
																v1020 = mul64(cat_w(v1018, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
																v1022 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1013, v1018), 8);
																v1023 = v21.wrapping_add(8u64);
																v1025 = ld_u64((0u64.wrapping_add((v1023 as u64))) as *const u8, ix_on(v1013, v1018), 8);
																v1026 = lo::<4, 8>(v1022);
																v1028 = lo::<4, 8>(shr64(v1022, (32u64 as u32) % 64));
																v1029 = and_r(v1026, splat(65535u32 as u32));
																v1030 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1026.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v1032 = clt_r(v1029, splat(4u32 as u32));
																v1033 = bic_r(v1013, v1032);
																v1034 = bsl_r(v1033, v129, v128);
																v1038 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1034.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1029, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																v1040 = clt_r(v1030, splat(2u32 as u32));
																v1041 = and_r(v1013, v1040);
																v1042 = bic_r(v1013, v1040);
																v1044 = ceq_r(v1030, splat(1u32 as u32));
																v1045 = bic_r(v1041, v1044);
																v1047 = and_r(clt_r(v1038, v1028), splat(1));
																v1052 = bsl_r(v1041, cne_r(bsl_r(v1045, and_r(ceq_r(v1038, v1028), splat(1)), v1047), R([vdupq_n_u32(0); 4])), v1003);
																v1053 = any(&v1042);
																if v1053 {
																	v1059 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1028, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																	v1061 = and_r(v1038, splat(0xffff));
																	v1062 = clt_r(v1061, splat(512u32 as u32));
																	v1063 = v1062;
																	v1064 = and_r(v1042, v1063);
																	v1069 = lda_u32(add64(v1059, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1061.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1064);
																	v1075 = bsl_r(v1042, and_r(v1062, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1069.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1061, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1052);
																	v1078 = v1075;
																	break 'b177;
																} else {
																	v1078 = v1052;
																	break 'b177;
																}
															}
															v1079 = v1078;
															v1080 = bic_r(v1013, v1079);
															v1081 = lo::<4, 8>(v1025);
															v1086 = bsl_r(v1013, bsl_r(v1080, (lo::<4, 8>(shr64(v1025, (32u64 as u32) % 64))), v1081), v1002);
															v1087 = bic_r(v1013, v110);
															v1088 = any(&v1087);
															if v1088 {
																v1090 = add_r(v1001, splat(1u32 as u32));
																(v1000, v1001, v1002, v1003) = (v1087, v1090, v1086, v1078);
																continue 'l138;
															} else {
																(v1006, v1007) = (v1086, v1078);
																break 'b164;
															}
														} else {
															(v1006, v1007) = (v1002, v1003);
															break 'b164;
														}
													} else {
														(v1006, v1007) = (v1002, v1003);
														break 'b164;
													}
												}
												(v1093, v1094, v1095, v1096) = (v512, v493, v507, v452);
												'l170: loop {
													'b186: {
														v1097 = any(&v1093);
														if v1097 {
															v1119 = clt_r(v1094, splat(v67 as u32));
															v1122 = and_r(v1119, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1095.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
															v1123 = and_r(v1093, v1122);
															v1124 = any(&v1123);
															if v1124 {
																'b194: {
																	v1128 = mul_r(v1095, splat(2u32 as u32));
																	v1130 = mul64(cat_w(v1128, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
																	v1132 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1123, v1128), 8);
																	v1133 = v21.wrapping_add(8u64);
																	v1135 = ld_u64((0u64.wrapping_add((v1133 as u64))) as *const u8, ix_on(v1123, v1128), 8);
																	v1136 = lo::<4, 8>(v1132);
																	v1138 = lo::<4, 8>(shr64(v1132, (32u64 as u32) % 64));
																	v1139 = and_r(v1136, splat(65535u32 as u32));
																	v1140 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1136.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																	v1142 = clt_r(v1139, splat(4u32 as u32));
																	v1143 = bic_r(v1123, v1142);
																	v1144 = bsl_r(v1143, v129, v128);
																	v1148 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1144.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1139, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																	v1150 = clt_r(v1140, splat(2u32 as u32));
																	v1151 = and_r(v1123, v1150);
																	v1152 = bic_r(v1123, v1150);
																	v1154 = ceq_r(v1140, splat(1u32 as u32));
																	v1155 = bic_r(v1151, v1154);
																	v1157 = and_r(clt_r(v1148, v1138), splat(1));
																	v1162 = bsl_r(v1151, cne_r(bsl_r(v1155, and_r(ceq_r(v1148, v1138), splat(1)), v1157), R([vdupq_n_u32(0); 4])), v1096);
																	v1163 = any(&v1152);
																	if v1163 {
																		v1169 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1138, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																		v1171 = and_r(v1148, splat(0xffff));
																		v1172 = clt_r(v1171, splat(512u32 as u32));
																		v1173 = v1172;
																		v1174 = and_r(v1152, v1173);
																		v1179 = lda_u32(add64(v1169, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1171.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1174);
																		v1185 = bsl_r(v1152, and_r(v1172, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1179.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1171, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1162);
																		v1188 = v1185;
																		break 'b194;
																	} else {
																		v1188 = v1162;
																		break 'b194;
																	}
																}
																v1189 = v1188;
																v1190 = bic_r(v1123, v1189);
																v1191 = lo::<4, 8>(v1135);
																v1196 = bsl_r(v1123, bsl_r(v1190, (lo::<4, 8>(shr64(v1135, (32u64 as u32) % 64))), v1191), v1095);
																v1197 = bic_r(v1123, v110);
																v1198 = any(&v1197);
																if v1198 {
																	v1200 = add_r(v1094, splat(1u32 as u32));
																	(v1093, v1094, v1095, v1096) = (v1197, v1200, v1196, v1188);
																	continue 'l170;
																} else {
																	(v1099, v1100) = (v1196, v1188);
																	break 'b186;
																}
															} else {
																(v1099, v1100) = (v1095, v1096);
																break 'b186;
															}
														} else {
															(v1099, v1100) = (v1095, v1096);
															break 'b186;
														}
													}
													'b195: {
														v1101 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v820.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
														v1103 = orr_r(v1101, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v913.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1105 = orr_r(v1103, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1006.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1108 = orr_r(v1105, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1099.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v1109 = and_r(v512, v1108);
														v1110 = f32::from_bits(2143289344u32 as u32);
														v1111 = bsl_r(v1109, splat(v1110.to_bits()), v453);
														v1112 = bsl_r(v1109, splat(v1110.to_bits()), v454);
														v1113 = bsl_r(v1109, splat(if true { u32::MAX } else { 0 }), v455);
														v1114 = orr_r(v444, v1109);
														v1115 = bic_r(v512, v1114);
														v1116 = bic_r(v1115, v110);
														v1117 = any(&v1116);
														if v1117 {
															v1204 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1116, v443), 4);
															v1206 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1116, v475), 4);
															v1208 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1116, v480), 4);
															v1210 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1116, v485), 4);
															v1213 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v820, splat((1i64 as i32) as u32)));
															v1217 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1116, v1213), 8);
															v1220 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v913, splat((1i64 as i32) as u32)));
															v1224 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1116, v1220), 8);
															v1227 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1006, splat((1i64 as i32) as u32)));
															v1231 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1116, v1227), 8);
															v1234 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1099, splat((1i64 as i32) as u32)));
															v1238 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1116, v1234), 8);
															v1241 = ((lo::<4, 8>(v1217)));
															v1242 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1204.0[r], v1241.0[r], v1112.0[r]); r += 1; } R(_o) };
															v1243 = bsl_r(v1116, v1242, v1112);
															v1247 = ((lo::<4, 8>(shr64(v1217, (32u64 as u32) % 64))));
															v1248 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1204.0[r], v1247.0[r], v1111.0[r]); r += 1; } R(_o) };
															v1249 = bsl_r(v1116, v1248, v1111);
															v1252 = ((lo::<4, 8>(v1224)));
															v1253 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1206.0[r], v1252.0[r], v1243.0[r]); r += 1; } R(_o) };
															v1254 = bsl_r(v1116, v1253, v1112);
															v1258 = ((lo::<4, 8>(shr64(v1224, (32u64 as u32) % 64))));
															v1259 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1206.0[r], v1258.0[r], v1249.0[r]); r += 1; } R(_o) };
															v1260 = bsl_r(v1116, v1259, v1111);
															v1263 = ((lo::<4, 8>(v1231)));
															v1264 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1208.0[r], v1263.0[r], v1254.0[r]); r += 1; } R(_o) };
															v1265 = bsl_r(v1116, v1264, v1112);
															v1269 = ((lo::<4, 8>(shr64(v1231, (32u64 as u32) % 64))));
															v1270 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1208.0[r], v1269.0[r], v1260.0[r]); r += 1; } R(_o) };
															v1271 = bsl_r(v1116, v1270, v1111);
															v1274 = ((lo::<4, 8>(v1238)));
															v1275 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1210.0[r], v1274.0[r], v1265.0[r]); r += 1; } R(_o) };
															v1276 = bsl_r(v1116, v1275, v1112);
															v1280 = ((lo::<4, 8>(shr64(v1238, (32u64 as u32) % 64))));
															v1281 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1210.0[r], v1280.0[r], v1271.0[r]); r += 1; } R(_o) };
															v1282 = bsl_r(v1116, v1281, v1111);
															(v1285, v1286) = (v1282, v1276);
															break 'b195;
														} else {
															(v1285, v1286) = (v1111, v1112);
															break 'b195;
														}
													}
													v1287 = bic_r(v467, v1114);
													v1288 = bic_r(v1287, v110);
													v1289 = any(&v1288);
													if v1289 {
														v1291 = bsl_r(v1288, v464, v443);
														(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455) = (v1288, v1291, v1114, v508, v509, v510, v511, v821, v914, v1007, v1100, v1285, v1286, v1113);
														continue 'l22;
													} else {
														(v458, v459, v460) = (v1113, v1285, v1286);
														break 'b33;
													}
												}
											}
										}
									}
								}
							} else {
								(v458, v459, v460) = (v455, v453, v454);
								break 'b33;
							}
						} else {
							(v458, v459, v460) = (v455, v453, v454);
							break 'b33;
						}
					}
					v461 = bic_r(v148, v110);
					v462 = any(&v461);
					if v462 {
						v1295 = ceq_r(v458, R([vdupq_n_u32(0); 4]));
						v1296 = and_r(v461, v1295);
						v1297 = any(&v1296);
						if v1297 {
							(v1302, v1303, v1304, v1305, v1306, v1307) = (v1296, v443, v35, splat(if v59 { u32::MAX } else { 0 }), v459, v460);
							'l56: loop {
								v1308 = any(&v1302);
								if v1308 {
									v1311 = clt_r(v1303, v146);
									v1312 = and_r(v1302, v1311);
									v1313 = any(&v1312);
									if v1313 {
										v1317 = mul64(cat_w(v1303, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
										v1319 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v1312, v1303), 4);
										(v1322, v1323, v1324, v1325) = (v1312, (0i64 as i32), v1319, v1305);
										'l85: loop {
											'b112: {
												v1326 = any(&v1322);
												if v1326 {
													'b125: {
														v1342 = (v1323 as u32);
														v1343 = (v1342 < v67);
														if v1343 {
															v1347 = bsl_r(v1322, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1324.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v1343 { u32::MAX } else { 0 }));
															v1350 = v1347;
															break 'b125;
														} else {
															v1350 = splat(if v1343 { u32::MAX } else { 0 });
															break 'b125;
														}
													}
													v1351 = v1350;
													v1352 = and_r(v1322, v1351);
													v1353 = any(&v1352);
													if v1353 {
														'b165: {
															v1356 = mul_r(v1324, splat(2u32 as u32));
															v1358 = mul64(cat_w(v1356, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
															v1360 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1352, v1356), 8);
															v1361 = v21.wrapping_add(8u64);
															v1363 = ld_u64((0u64.wrapping_add((v1361 as u64))) as *const u8, ix_on(v1352, v1356), 8);
															v1364 = lo::<4, 8>(v1360);
															v1366 = lo::<4, 8>(shr64(v1360, (32u64 as u32) % 64));
															v1367 = and_r(v1364, splat(65535u32 as u32));
															v1368 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1364.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1370 = clt_r(v1367, splat(4u32 as u32));
															v1371 = bic_r(v1352, v1370);
															v1372 = bsl_r(v1371, v129, v128);
															v1376 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1372.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1367, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v1378 = clt_r(v1368, splat(2u32 as u32));
															v1379 = and_r(v1352, v1378);
															v1380 = bic_r(v1352, v1378);
															v1382 = ceq_r(v1368, splat(1u32 as u32));
															v1383 = bic_r(v1379, v1382);
															v1385 = and_r(clt_r(v1376, v1366), splat(1));
															v1390 = bsl_r(v1379, cne_r(bsl_r(v1383, and_r(ceq_r(v1376, v1366), splat(1)), v1385), R([vdupq_n_u32(0); 4])), v1325);
															v1391 = any(&v1380);
															if v1391 {
																v1397 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1366, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1399 = and_r(v1376, splat(0xffff));
																v1400 = clt_r(v1399, splat(512u32 as u32));
																v1401 = v1400;
																v1402 = and_r(v1380, v1401);
																v1407 = lda_u32(add64(v1397, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1399.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1402);
																v1413 = bsl_r(v1380, and_r(v1400, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1407.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1399, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1390);
																v1416 = v1413;
																break 'b165;
															} else {
																v1416 = v1390;
																break 'b165;
															}
														}
														v1417 = v1416;
														v1418 = bic_r(v1352, v1417);
														v1419 = lo::<4, 8>(v1363);
														v1424 = bsl_r(v1352, bsl_r(v1418, (lo::<4, 8>(shr64(v1363, (32u64 as u32) % 64))), v1419), v1324);
														v1425 = bic_r(v1352, v110);
														v1426 = any(&v1425);
														if v1426 {
															v1429 = (v1342.wrapping_add(1u32) as i32);
															(v1322, v1323, v1324, v1325) = (v1425, v1429, v1424, v1416);
															continue 'l85;
														} else {
															(v1328, v1329) = (v1424, v1416);
															break 'b112;
														}
													} else {
														(v1328, v1329) = (v1324, v1325);
														break 'b112;
													}
												} else {
													(v1328, v1329) = (v1324, v1325);
													break 'b112;
												}
											}
											'b141: {
												v1330 = bic_r(v1312, v110);
												v1332 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1328.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1333 = and_r(v1330, v1332);
												v1334 = f32::from_bits(2143289344u32 as u32);
												v1335 = bsl_r(v1333, splat(v1334.to_bits()), v1306);
												v1336 = bsl_r(v1333, splat(v1334.to_bits()), v1307);
												v1337 = orr_r(v1304, v1333);
												v1338 = bic_r(v1330, v1337);
												v1339 = bic_r(v1338, v110);
												v1340 = any(&v1339);
												if v1340 {
													v1435 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1328, splat((1i64 as i32) as u32)));
													v1437 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1339, v1303), 4);
													v1438 = v1435;
													v1442 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1339, v1438), 8);
													v1445 = ((lo::<4, 8>(v1442)));
													v1446 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1437.0[r], v1445.0[r], v1336.0[r]); r += 1; } R(_o) };
													v1447 = bsl_r(v1339, v1446, v1336);
													v1451 = ((lo::<4, 8>(shr64(v1442, (32u64 as u32) % 64))));
													v1452 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1437.0[r], v1451.0[r], v1335.0[r]); r += 1; } R(_o) };
													v1453 = bsl_r(v1339, v1452, v1335);
													(v1456, v1457) = (v1453, v1447);
													break 'b141;
												} else {
													(v1456, v1457) = (v1335, v1336);
													break 'b141;
												}
											}
											v1458 = bic_r(v1312, v1337);
											v1459 = bic_r(v1458, v110);
											v1460 = any(&v1459);
											if v1460 {
												v1463 = bsl_r(v1459, add_r(v1303, splat(1u32 as u32)), v1303);
												(v1302, v1303, v1304, v1305, v1306, v1307) = (v1459, v1463, v1337, v1329, v1456, v1457);
												continue 'l56;
											} else {
												(v438, v439) = (v1456, v1457);
												break 'b23;
											}
										}
									} else {
										(v438, v439) = (v1306, v1307);
										break 'b23;
									}
								} else {
									(v438, v439) = (v1306, v1307);
									break 'b23;
								}
							}
						} else {
							(v438, v439) = (v459, v460);
							break 'b23;
						}
					} else {
						(v438, v439) = (v459, v460);
						break 'b23;
					}
				}
			} else {
				(v438, v439) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b23;
			}
		}
		'b35: {
			v440 = any(&v149);
			if v440 {
				(v1471, v1472, v1473, v1474, v1475, v1476) = (v149, v141, v35, splat(if v59 { u32::MAX } else { 0 }), v438, v439);
				'l34: loop {
					v1477 = any(&v1471);
					if v1477 {
						v1480 = clt_r(v1472, v146);
						v1481 = and_r(v1471, v1480);
						v1482 = any(&v1481);
						if v1482 {
							'b67: {
								v1486 = mul64(cat_w(v1472, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v1488 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v1481, v1472), 4);
								if v1482 {
									if ((0u32 < v67)) {
										(v1491, v1492, v1493, v1494, v1495) = (v1481, v1488, v35, v1474, (0i64 as i32));
										'l75: loop {
											'b100: {
												v1497 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v1492.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1498 = and_r(v1491, v1497);
												v1499 = orr_r(v1493, v1498);
												v1500 = bic_r(v1491, v1499);
												v1501 = bic_r(v1500, v110);
												v1502 = any(&v1501);
												if v1502 {
													'b113: {
														v1517 = mul_r(v1492, splat(2u32 as u32));
														v1519 = mul64(cat_w(v1517, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
														v1521 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1501, v1517), 8);
														v1522 = v21.wrapping_add(8u64);
														v1524 = ld_u64((0u64.wrapping_add((v1522 as u64))) as *const u8, ix_on(v1501, v1517), 8);
														v1525 = lo::<4, 8>(v1521);
														v1527 = lo::<4, 8>(shr64(v1521, (32u64 as u32) % 64));
														v1528 = and_r(v1525, splat(65535u32 as u32));
														v1529 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1525.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v120 {
															v1535 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1528.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1539 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1535, splat(0u32 as u32)), splat(1))), v130);
															v1544 = orr_r(v1539, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1535, splat(1u32 as u32)), splat(1))), v131));
															v1549 = orr_r(v1544, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1535, splat(2u32 as u32)), splat(1))), v132));
															v1554 = orr_r(v1549, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1535, splat(3u32 as u32)), splat(1))), v133));
															v1558 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1554.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1528, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v1561 = v1558;
															break 'b113;
														} else {
															if v121 {
																v1570 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1528.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v1574 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1570, splat(0u32 as u32)), splat(1))), v130);
																v1579 = orr_r(v1574, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1570, splat(1u32 as u32)), splat(1))), v131));
																v1584 = orr_r(v1579, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1570, splat(2u32 as u32)), splat(1))), v132));
																v1589 = orr_r(v1584, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1570, splat(3u32 as u32)), splat(1))), v133));
																v1594 = orr_r(v1589, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1570, splat(4u32 as u32)), splat(1))), v134));
																v1599 = orr_r(v1594, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1570, splat(5u32 as u32)), splat(1))), v135));
																v1604 = orr_r(v1599, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1570, splat(6u32 as u32)), splat(1))), v136));
																v1609 = orr_r(v1604, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1570, splat(7u32 as u32)), splat(1))), v137));
																v1613 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1609.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1528, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
																v1561 = v1613;
																break 'b113;
															} else {
																v1618 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v1528, splat(v69 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1622 = { let c0: R<4> = and_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1525.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)); i9a8a323ceb6ce8f7(cx, fp.wrapping_add(27136), v1501[0], v1501[1], v1501[2], v1501[3], v1618[0], v1618[1], v1618[2], v1618[3], v1618[4], v1618[5], v1618[6], v1618[7], c0[0], c0[1], c0[2], c0[3], v117[0], v117[1], v117[2], v117[3]) };
																v1623 = v1622;
																v1561 = v1623;
																break 'b113;
															}
														}
													}
													'b144: {
														v1563 = ceq_r(v1529, splat(1u32 as u32));
														v1564 = and_r(v1501, v1563);
														v1565 = bic_r(v1501, v1563);
														v1567 = bsl_r(v1564, clt_r(v1561, v1527), v1494);
														v1568 = any(&v1565);
														if v1568 {
															v1626 = ceq_r(v1529, splat(0u32 as u32));
															v1627 = and_r(v1565, v1626);
															v1628 = bic_r(v1565, v1626);
															v1630 = bsl_r(v1627, ceq_r(v1561, v1527), v1567);
															v1631 = any(&v1628);
															if v1631 {
																v1647 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v1527, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1649 = and_r(v1561, splat(0xffff));
																v1650 = clt_r(v1649, splat(512u32 as u32));
																v1651 = v1650;
																v1652 = and_r(v1628, v1651);
																v1657 = lda_u32(add64(v1647, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1649.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1652);
																v1663 = bsl_r(v1628, and_r(v1650, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1657.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1649, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1630);
																v1634 = v1663;
																break 'b144;
															} else {
																v1634 = v1630;
																break 'b144;
															}
														} else {
															v1634 = v1567;
															break 'b144;
														}
													}
													v1635 = v1634;
													v1636 = bic_r(v1501, v1635);
													v1637 = lo::<4, 8>(v1524);
													v1642 = bsl_r(v1501, bsl_r(v1636, (lo::<4, 8>(shr64(v1524, (32u64 as u32) % 64))), v1637), v1492);
													(v1532, v1533) = (v1642, v1634);
													break 'b100;
												} else {
													(v1532, v1533) = (v1492, v1494);
													break 'b100;
												}
											}
											if v1502 {
												v1668 = ((((v1495 as u32)).wrapping_add(1u32)) as i32);
												if v1502 {
													if ((((v1668 as u32)) < v67)) {
														(v1491, v1492, v1493, v1494, v1495) = (v1501, v1532, v1499, v1533, v1668);
														continue 'l75;
													} else {
														(v1504, v1505) = (v1532, v1533);
														break 'b67;
													}
												} else {
													(v1504, v1505) = (v1532, v1533);
													break 'b67;
												}
											} else {
												(v1504, v1505) = (v1532, v1533);
												break 'b67;
											}
										}
									} else {
										(v1504, v1505) = (v1488, v1474);
										break 'b67;
									}
								} else {
									(v1504, v1505) = (v1488, v1474);
									break 'b67;
								}
							}
							'b90: {
								v1506 = bic_r(v1481, v110);
								v1507 = any(&v1506);
								if v1507 {
									v1678 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1504.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v1679 = and_r(v1506, v1678);
									v1680 = f32::from_bits(2143289344u32 as u32);
									v1681 = bsl_r(v1679, splat(v1680.to_bits()), v1475);
									v1682 = bsl_r(v1679, splat(v1680.to_bits()), v1476);
									v1683 = orr_r(v1473, v1679);
									v1684 = bic_r(v1506, v1683);
									v1685 = bic_r(v1684, v110);
									v1686 = any(&v1685);
									if v1686 {
										v1699 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1504, splat((1i64 as i32) as u32)));
										v1701 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1685, v1472), 4);
										v1702 = v1699;
										v1706 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v1685, v1702), 8);
										v1709 = ((lo::<4, 8>(v1706)));
										v1710 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1701.0[r], v1709.0[r], v1682.0[r]); r += 1; } R(_o) };
										v1711 = bsl_r(v1685, v1710, v1682);
										v1715 = ((lo::<4, 8>(shr64(v1706, (32u64 as u32) % 64))));
										v1716 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1701.0[r], v1715.0[r], v1681.0[r]); r += 1; } R(_o) };
										v1717 = bsl_r(v1685, v1716, v1681);
										(v1689, v1690, v1691) = (v1683, v1717, v1711);
										break 'b90;
									} else {
										(v1689, v1690, v1691) = (v1683, v1681, v1682);
										break 'b90;
									}
								} else {
									(v1689, v1690, v1691) = (v1473, v1475, v1476);
									break 'b90;
								}
							}
							v1692 = bic_r(v1481, v1689);
							v1693 = bic_r(v1692, v110);
							v1694 = any(&v1693);
							if v1694 {
								v1720 = add_r(v1472, splat(1u32 as u32));
								(v1471, v1472, v1473, v1474, v1475, v1476) = (v1693, v1720, v1689, v1505, v1690, v1691);
								continue 'l34;
							} else {
								(v1468, v1469) = (v1691, v1690);
								break 'b35;
							}
						} else {
							(v1468, v1469) = (v1476, v1475);
							break 'b35;
						}
					} else {
						(v1468, v1469) = (v1476, v1475);
						break 'b35;
					}
				}
			} else {
				(v1468, v1469) = (v439, v438);
				break 'b35;
			}
		}
		if v112 {
			v1723 = mul_r(splat(2u32 as u32), v119);
			{ let i = words4(v1723); stj_u32(v111, v1468, |j| ((0u64.wrapping_add((v27 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v1728 = add_r(v1723, splat(1u32 as u32));
			{ let i = words4(v1728); stj_u32(v111, v1469, |j| ((0u64.wrapping_add((v27 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `markCodesKernel`'s chunk of every lane.
pub(super) unsafe fn ifc7a131c8dd7beec(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<4>;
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
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v33: u32;
	let mut v38: u32;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 4]);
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
		v52 = ld_u32((0u64.wrapping_add((v3 as u64))) as *const u8, ix_on(v46, v43), 4);
		v54 = clt_r(v52, splat(v12 as u32));
		v55 = bic_r(v46, v54);
		v56 = bsl_r(v55, splat(v12 as u32), v52);
		{ let i = words4(v56); stj_u32(v46, splat(1u32 as u32), |j| ((0u64.wrapping_add((v4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

