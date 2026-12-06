//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `updatePartitionNumbersBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn ia90ce6ead3ab6f68(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v38: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v82: R<2>;
	let mut v72: u32;
	let mut v77: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v91: u32;
	let mut v94: R<2>;
	let mut v95: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v115: u16;
	let mut v117: u16;
	let mut v118: u32;
	let mut v120: u32;
	let mut v124: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u64;
	let mut v144: u64;
	let mut v149: u64;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: bool;
	let mut v170: u32;
	let mut v179: bool;
	let mut v164: bool;
	let mut v468: u32;
	let mut v183: u32;
	let mut v184: u32;
	let mut v200: u32;
	let mut v186: u32;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v201: bool;
	let mut v206: R<2>;
	let mut v210: R<2>;
	let mut v208: bool;
	let mut v450: R<2>;
	let mut v453: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: u16;
	let mut v214: i32;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v249: R<4>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v263: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v461: u64;
	let mut v465: R<2>;
	let mut v278: R<4>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<4>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v291: R<4>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v310: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v342: R<2>;
	let mut v346: R<4>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v356: R<2>;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: u32;
	let mut v380: u32;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: u32;
	let mut v385: u32;
	let mut v386: u32;
	let mut v388: u32;
	let mut v370: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v397: R<2>;
	let mut v398: u32;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v442: u32;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v419: R<4>;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v427: R<2>;
	let mut v431: R<2>;
	let mut v433: R<4>;
	let mut v434: R<2>;
	let mut v438: R<2>;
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
		v38 = 0u32;
		v45 = (((v3 as u64)) as *const u32).read_unaligned();
		v47 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v51 = (((v3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v52 = (v19 != 0);
		if v52 {
			v54 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v58 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v54 >= v58)) {
				return;
			} else {
				v63 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v68 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v63 >= v68)) {
					return;
				} else {
					v72 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v77 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v72 >= v77)) {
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
		v82 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v52 {
			v87 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v89 = v87.wrapping_mul(v88);
			v93 = v89;
			break 'b12;
		} else {
			v91 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v93 = v91;
			break 'b12;
		}
	}
	v94 = iota(cx.lid0);
	v95 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	if ((v95 >= v45)) {
		return;
	} else {
		v99 = (v95 as u64);
		v100 = v99.wrapping_mul(28u64);
		v101 = v5.wrapping_add(v100);
		v103 = (((v101.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v103 != 0u32)) {
			return;
		} else {
			v108 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v108 == 0u32)) {
				return;
			} else {
				v112 = v4.wrapping_add(v100);
				v113 = (((v101 as u64)) as *const u32).read_unaligned();
				v115 = (v113.wrapping_sub(1u32) as u16);
				v117 = (((v112.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
				v118 = (v117 as u32);
				v120 = v47.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
				v124 = v6.wrapping_add((((v95.wrapping_mul(v47) as u64)).wrapping_mul(2u64)));
				v128 = v7.wrapping_add((((v95.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
				v130 = v8.wrapping_add(v99.wrapping_mul(4u64));
				v134 = v9.wrapping_add((((v95.wrapping_mul(v120) as u64)).wrapping_mul(16u64)));
				v136 = (v95.wrapping_mul(v49) as u64);
				v137 = v10.wrapping_add(v136);
				v139 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = v11.wrapping_add((((v139 as u64)).wrapping_mul(40u64)));
				v144 = v13.wrapping_add(v136.wrapping_mul(8u64));
				v149 = v18.wrapping_add((((v118.wrapping_mul(v47).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				v151 = { let v = words2(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v82.0[r], vdupq_n_s32(-3))))); let l = words2(splat(0u32 as u32)); let b = bits(&v2); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v152 = v93.checked_div(8u32).unwrap_or(0);
				v154 = v47.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v155 = (words2(v151)[first(&v2) & 7] as u32);
				if ((v155 < v154)) {
					v158 = v155;
					'l21: loop {
						'b27: {
							'b26: {
								v160 = (((v115 as u32)) != 0u32);
								if v160 {
									v170 = (((v128.wrapping_add((((v158.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v170.wrapping_shr(((v158 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										break 'b26;
									}
								} else {
									break 'b26;
								}
							}
							v179 = any(&v2);
							if v179 {
								'b37: {
									if v179 {
										(v183, v184) = (0u32, 0u32);
										'l36: loop {
											'b44: {
												v186 = v158.wrapping_mul(32u32).wrapping_add(v183);
												v187 = add_r(splat(v186 as u32), v94);
												v188 = clt_r(v187, splat(v47 as u32));
												v189 = v188;
												v190 = and_r(v2, v189);
												v191 = bic_r(v2, v189);
												v194 = add64(splat64(v124 as u64), mul64(cat_w(v187, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64)));
												v195 = ld_i16(base_on(&v190, 0u64.wrapping_add((v124 as u64))), ix_on(v190, v187), 2);
												v198 = and_r(bsl_r(v191, splat(0u32 as u32), v195), splat(0xffff));
												if v160 {
													v206 = v198;
													v210 = v206;
													break 'b44;
												} else {
													'b50: {
														v208 = any(&v190);
														if v208 {
															v221 = mul_r(splat(2u32 as u32), v187);
															v225 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v190, v221), 4);
															v226 = v225;
															v227 = and_r(v226, splat((2147483647i64 as i32) as u32));
															v228 = add_r(v221, splat(1u32 as u32));
															v232 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v190, v228), 4);
															v233 = v232;
															v237 = bsl_r(v190, ceq_r(orr_r(v227, and_r(v233, splat((2147483647i64 as i32) as u32))), splat((0i64 as i32) as u32)), v188);
															v240 = v237;
															break 'b50;
														} else {
															v240 = v188;
															break 'b50;
														}
													}
													v241 = v240;
													v242 = bic_r(v2, v241);
													v245 = bsl_r(v242, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
													v210 = v245;
													break 'b44;
												}
											}
											'b55: {
												v211 = and_r(v210, splat(0xffff));
												v212 = v211;
												v213 = ((-1i64 as i32) as u16);
												v214 = (v213 as i32);
												v217 = and_r(v188, cne_r(v212, splat(v214 as u32)));
												v218 = and_r(v2, v217);
												v219 = any(&v218);
												if v219 {
													v249 = add64(splat64(v144 as u64), mul64(cat_w(v211, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
													v250 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v218, v211), 8);
													v252 = ld_u32((0u64.wrapping_add((v144 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v218, v211), 8);
													v253 = ceq_r(v250, splat((-1i64 as i32) as u32));
													v256 = orr_r(v253, ceq_r(v252, splat((-1i64 as i32) as u32)));
													v257 = and_r(v218, v256);
													v258 = bic_r(v218, v256);
													v259 = bsl_r(v257, splat(v213 as u32), v211);
													v260 = any(&v258);
													if v260 {
														'b62: {
															v278 = add64(splat64(v142 as u64), mul64(cat_w(v259, R([vdupq_n_u32(0); 2])), splat64(40u64 as u64)));
															v280 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v258, v259), 40);
															v281 = and_r(v280, splat(65535u32 as u32));
															v282 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v280.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))));
															v284 = mul64(cat_w(v281, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
															v286 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v258, v281), 4);
															v288 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v258, v281), 4);
															v291 = add64(splat64(v14 as u64), mul64(cat_w(v288, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v293 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v258, v281), 4);
															v294 = mul_r(v293, v187);
															v295 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v294.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
															v296 = and_r(v294, splat(31u32 as u32));
															v300 = lda_u32(add64(v291, mul64(cat_w(v295, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v258);
															v301 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v300.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v296.0[r], vdupq_n_u32(31)))))));
															v304 = cgt_r(add_r(v296, v293), splat(32u32 as u32));
															v305 = and_r(v258, v304);
															v310 = lda_u32(add64(v291, mul64(cat_w(add_r(v295, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v305);
															v314 = bsl_r(v305, orr_r(v301, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v310.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v296).0[r], vdupq_n_u32(31))))))), v301);
															v317 = and_r(v314, sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v293.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)));
															v319 = ceq_r(v286, splat(1u32 as u32));
															v320 = bic_r(v258, v319);
															v322 = and_r(cge_r(v317, v282), splat(1));
															v323 = any(&v320);
															if v323 {
																'b64: {
																	v327 = ceq_r(v286, splat(2u32 as u32));
																	v328 = and_r(v320, v327);
																	v329 = bic_r(v320, v327);
																	v330 = any(&v328);
																	if v330 {
																		v342 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v328, v259), 40);
																		v346 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v342, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																		v348 = and_r(v317, splat(0xffff));
																		v349 = clt_r(v348, splat(512u32 as u32));
																		v350 = v349;
																		v351 = and_r(v328, v350);
																		v356 = lda_u32(add64(v346, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v348.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v351);
																		v363 = and_r(ceq_r(and_r(v349, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v356.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v348, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 2])), splat(1));
																		v366 = v363;
																		break 'b64;
																	} else {
																		v366 = splat(v38 as u32);
																		break 'b64;
																	}
																}
																v370 = bsl_r(v320, bsl_r(v329, and_r(cne_r(v317, v282), splat(1)), v366), v322);
																v333 = v370;
																break 'b62;
															} else {
																v333 = v322;
																break 'b62;
															}
														}
														v335 = cne_r(v333, R([vdupq_n_u32(0); 2]));
														v336 = bic_r(v258, v335);
														v339 = bsl_r(v258, and_r(bsl_r(v336, v250, v252), splat(0xffff)), v259);
														v263 = v339;
														break 'b55;
													} else {
														v263 = v259;
														break 'b55;
													}
												} else {
													v263 = v211;
													break 'b55;
												}
											}
											'b63: {
												v264 = v263;
												v266 = and_r(v188, cne_r(v264, v212));
												v267 = cne_r(v264, splat(v214 as u32));
												v268 = and_r(v266, v267);
												v272 = and_r(v188, cne_r(v264, v198));
												v273 = and_r(v2, v272);
												v274 = any(&v273);
												if v274 {
													stj_u16(v273, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v263.0[r])))))), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(((((v186 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											'b69: {
												v377 = and_r(v188, v267);
												v378 = and_r(v2, v377);
												v379 = bits(&v378) as u32;
												v380 = (v184 | v379);
												v381 = v268;
												v382 = and_r(v2, v381);
												v383 = bits(&v382) as u32;
												v385 = (((v383 as i32)) as u32);
												v386 = (v385.count_ones() as u32);
												v388 = (((v386 as u16)) as u32);
												if ((v388 != 0u32)) {
													'b70: {
														v392 = ceq_r(v94, splat(0u32 as u32));
														v393 = and_r(v2, v392);
														v394 = any(&v393);
														if v394 {
															v397 = { let b = bits(&v393); let x = (v388 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v130 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															v398 = (words2(v397)[first(&v393) & 7] as u32);
															v399 = bsl_r(v393, splat(v398 as u32), splat(0u32 as u32));
															v402 = v399;
															break 'b70;
														} else {
															v402 = splat(0u32 as u32);
															break 'b70;
														}
													}
													v403 = { let v = words2(v402); let l = words2(splat(0u32 as u32)); let b = bits(&v2); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
													v409 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v385 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v94, splat(0xffff)).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
													v410 = any(&v382);
													if v410 {
														v414 = ld_u8((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v382, v263), 1);
														v415 = v414;
														v416 = add_r(v403, v409);
														v419 = add64(splat64(v134 as u64), mul64(cat_w(v416, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
														{ let i = words2(v416); stj_u32(v382, v187, |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														{ let i = words2(v416); stj_u16(v382, v263, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														{ let i = words2(v416); stj_u16(v382, v415, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v425 = add64(v419, splat64(8u64 as u64));
														v426 = add64(v425, splat64(0u64 as u64));
														v427 = mul_r(splat(2u32 as u32), v187);
														v431 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v382, v427), 4);
														{ let i = words2(v416); stj_u32(v382, v431, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v433 = add64(v425, splat64(4u64 as u64));
														v434 = add_r(v427, splat(1u32 as u32));
														v438 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v382, v434), 4);
														{ let i = words2(v416); stj_u32(v382, v438, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														break 'b69;
													} else {
														break 'b69;
													}
												} else {
													break 'b69;
												}
											}
											if v179 {
												v442 = v183.wrapping_add(8u32);
												if v179 {
													if ((v442 < 32u32)) {
														(v183, v184) = (v442, v380);
														continue 'l36;
													} else {
														v200 = v380;
														break 'b37;
													}
												} else {
													v200 = v380;
													break 'b37;
												}
											} else {
												v200 = v380;
												break 'b37;
											}
										}
									} else {
										v200 = 0u32;
										break 'b37;
									}
								}
								'b47: {
									v201 = (v200 == 0u32);
									if v201 {
										v450 = ceq_r(v94, splat(0u32 as u32));
										v453 = v450;
										break 'b47;
									} else {
										v453 = splat(if v201 { u32::MAX } else { 0 });
										break 'b47;
									}
								}
								v454 = v453;
								v455 = and_r(v2, v454);
								v456 = any(&v455);
								if v456 {
									v461 = v128.wrapping_add((((v158.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
									{ let b = bits(&v455); let xs = words2(splat(((!1u32.wrapping_shl(((v158 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v461 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
									break 'b27;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v164 = any(&v2);
						if v164 {
							v468 = v158.wrapping_add(v152);
							if v164 {
								if ((v468 < v154)) {
									v158 = v468;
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

/// `fixupBucketsBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn ib93002ec238a2bca(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v12: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v90: u32;
	let mut v96: u32;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: u32;
	let mut v132: u64;
	let mut v134: u16;
	let mut v135: u32;
	let mut v137: u16;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v150: R<4>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: R<2>;
	let mut v160: i32;
	let mut v161: i32;
	let mut v164: u64;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: i32;
	let mut v168: i32;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: i32;
	let mut v175: i32;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v212: u64;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v234: u32;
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
		v12 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v2 as u64)) as *const u32).read_unaligned();
		v28 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v11 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v11.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v11.wrapping_add((((v12.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
		v63 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v70 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v71 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v72 = v70.wrapping_mul(v71);
			v76 = v72;
			break 'b12;
		} else {
			v74 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v76 = v74;
			break 'b12;
		}
	}
	v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v77 >= v26)) {
		return;
	} else {
		v81 = (v77 as u64);
		v82 = v81.wrapping_mul(28u64);
		v83 = v4.wrapping_add(v82);
		v85 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v85 != 0u32)) {
			return;
		} else {
			v90 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v90 == 0u32)) {
				return;
			} else {
				v96 = (((v7.wrapping_add(v81.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					return;
				} else {
					v102 = (((v3.wrapping_add(v82).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v104 = cge_r(v63, splat(v102 as u32));
					v105 = and_r(v1, v104);
					v106 = bic_r(v1, v105);
					v107 = any(&v106);
					if v107 {
						v109 = v77.wrapping_mul(v30);
						v113 = v8.wrapping_add((((v109.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v114 = (v109 as u64);
						v116 = v9.wrapping_add(v114.wrapping_mul(12u64));
						v120 = v10.wrapping_add((((v109.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v121 = v114.wrapping_mul(2u64);
						v122 = v5.wrapping_add(v121);
						v123 = v6.wrapping_add(v121);
						v124 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v125 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v127 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v124, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
						if v107 {
							if ((v64 < v96)) {
								v130 = v64;
								'l27: loop {
									'b30: {
										v132 = ((v130 as u64)).wrapping_mul(2u64);
										v134 = (((v122.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v135 = (v134 as u32);
										v137 = (((v123.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v138 = (v137 as u32);
										v140 = ceq_r(v63, splat(0u32 as u32));
										v141 = and_r(v106, v140);
										v142 = any(&v141);
										if v142 {
											v150 = fla((fp as u64).wrapping_add(14848), 12);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), [(v116.wrapping_add((((v134 as u64)).wrapping_mul(12u64))) as u64); 8], &v141, 12);
											v157 = v116.wrapping_add((((v137 as u64)).wrapping_mul(12u64)));
											v158 = v157.wrapping_add(0u64);
											v159 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v160 = (((fp as u64).wrapping_add(14848).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v161 = (((v158 as u64)) as *const i32).read_unaligned();
											(((v158 as u64)) as *mut i32).write_unaligned(v161.wrapping_sub(v160));
											v164 = v157.wrapping_add(4u64);
											v165 = fla((fp as u64).wrapping_add(14852), 12);
											v166 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v167 = (((fp as u64).wrapping_add(14852).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v168 = (((v164 as u64)) as *const i32).read_unaligned();
											(((v164 as u64)) as *mut i32).write_unaligned(v168.wrapping_sub(v167));
											v171 = v157.wrapping_add(8u64);
											v172 = fla((fp as u64).wrapping_add(14856), 12);
											v173 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v174 = (((fp as u64).wrapping_add(14856).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v175 = (((v171 as u64)) as *const i32).read_unaligned();
											(((v171 as u64)) as *mut i32).write_unaligned(v175.wrapping_sub(v174));
											break 'b30;
										} else {
											break 'b30;
										}
									}
									'b35: {
										v180 = v135.wrapping_mul(v32);
										v181 = add_r(splat(v180 as u32), v125);
										v185 = ld_u32((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v106, v181), 4);
										v188 = ceq_r(and_r(v185, v127), splat(0u32 as u32));
										v189 = and_r(v106, v188);
										v190 = bic_r(v106, v189);
										v191 = bic_r(v190, v105);
										v192 = any(&v191);
										if v192 {
											v194 = fla((fp as u64).wrapping_add(14848), 12);
											v196 = add_r(splat(v135.wrapping_mul(v102) as u32), v63);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v113 as u64)), v196, 12), &v191, 12);
											v201 = fla((fp as u64).wrapping_add(14856), 12);
											v202 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v204 = cne_r(v202, splat((0i64 as i32) as u32));
											v205 = and_r(v191, v204);
											v206 = any(&v205);
											if v206 {
												v212 = v113.wrapping_add((((v138.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v215 = add64(splat64(v212 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
												v216 = add64(v215, splat64(0u64 as u64));
												v217 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v218 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v218, v217), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v221 = add64(v215, splat64(4u64 as u64));
												v222 = fla((fp as u64).wrapping_add(14852), 12);
												v223 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v224 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v224, v223), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v227 = add64(v215, splat64(8u64 as u64));
												v228 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
												v229 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v229, v228), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												break 'b35;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									if v107 {
										v234 = v130.wrapping_add(v76);
										if v107 {
											if ((v234 < v96)) {
												v130 = v234;
												continue 'l27;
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
			}
		}
	}
}

/// `decompressRowsKernel`'s chunk of every lane.
pub(super) unsafe fn iba8c2d43a800bc91(cx: Cx) {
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
	let mut v96: u64;
	let mut v102: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v106: u32;
	let mut v111: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v115: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v122: u64;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: i64;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v172: R<4>;
	let mut v178: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v189: R<4>;
	let mut v187: R<4>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v244: R<2>;
	let mut v250: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v237: R<2>;
	let mut v239: f32;
	let mut v251: R<2>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v261: R<4>;
	let mut v265: R<2>;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 2]);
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
		if ((v93 >= 64u32)) {
			v96 = ((-1i64 as i32) as u64);
			v102 = v96;
			break 'b15;
		} else {
			v100 = 1u64.wrapping_shl(((v93 as u64)) as u32).wrapping_sub(1u64);
			v102 = v100;
			break 'b15;
		}
	}
	'b18: {
		v103 = (v38 as u32);
		if ((v103 >= 32u32)) {
			v106 = ((-1i64 as i32) as u32);
			v111 = v106;
			break 'b18;
		} else {
			v109 = 1u32.wrapping_shl(v103 as u32).wrapping_sub(1u32);
			v111 = v109;
			break 'b18;
		}
	}
	'b21: {
		v112 = (v36 as u32);
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v120 = v115;
			break 'b21;
		} else {
			v118 = 1u32.wrapping_shl(v112 as u32).wrapping_sub(1u32);
			v120 = v118;
			break 'b21;
		}
	}
	v122 = 1u64.wrapping_shl(((v91 as u64)) as u32);
	(v124, v125, v126, v127, v128, v129, v130, v131) = (v7, v77, splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }), splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }));
	'l22: loop {
		v132 = any(&v124);
		if v132 {
			v135 = clt_r(v125, splat(v40 as u32));
			v136 = and_r(v124, v135);
			v137 = any(&v136);
			if v137 {
				'b29: {
					v140 = (v93 as i64);
					v142 = mul64(splat64(v140 as u64), cat_w(v125, R([vdupq_n_u32(0); 2])));
					v144 = lo::<2, 4>(sar64(v142, ((6i64 as i64) as u32) % 64));
					v148 = lo::<2, 4>(sub64(v142, cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v144.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2]))));
					v150 = cge_r(v144, splat(v34 as u32));
					v151 = and_r(v136, v150);
					v152 = bic_r(v136, v151);
					v153 = any(&v152);
					if v153 {
						v157 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v148));
						v158 = sub_r(splat(v93 as u32), v157);
						v162 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v152, v144), 8);
						v164 = shrv64(v162, and_r(lo::<2, 4>(cat_w(v148, R([vdupq_n_u32(0); 2]))), splat(63)));
						v166 = cgt_r(v158, splat(0u32 as u32));
						v167 = and_r(v152, v166);
						v168 = add_r(v144, splat(1u32 as u32));
						v172 = ld_u64(base_on(&v167, 0u64.wrapping_add((v9 as u64))), ix_on(v167, v168), 8);
						v178 = bsl_w(v152, and_r(bsl_w(v167, orr_r(v164, shlv64(v172, and_r(lo::<2, 4>(cat_w(v157, R([vdupq_n_u32(0); 2]))), splat(63)))), v164), splat64(v102 as u64)), splat64(0u64 as u64));
						v181 = v178;
						break 'b29;
					} else {
						v181 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v103 == 0u32)) {
						v184 = cat_w(v125, R([vdupq_n_u32(0); 2]));
						v189 = v184;
						break 'b32;
					} else {
						v187 = and_r(v181, splat64(((v111 as u64)) as u64));
						v189 = v187;
						break 'b32;
					}
				}
				'b35: {
					v191 = bsl_r(v136, (lo::<2, 4>(v189)), v126);
					v192 = (v38 as u64);
					v193 = shr64(v181, (v192 as u32) % 64);
					v196 = lo::<2, 4>(and_r(v193, splat64(((v120 as u64)) as u64)));
					if ((v42 == (0i64 as i32))) {
						v200 = R(core::array::from_fn::<_, 2, _>(|r| vfmulq_f32_bits(({ let w0 = words2(v196); regs2(core::array::from_fn(|j| (((w0[j] as u32)) as f32).to_bits())) }).0[r], splat(v44.to_bits()).0[r])));
						v204 = v200;
						break 'b35;
					} else {
						if ((v42 == (2i64 as i32))) {
							v230 = v196;
							v204 = v230;
							break 'b35;
						} else {
							if ((v42 == (1i64 as i32))) {
								v237 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v136, v196), 4);
								v204 = v237;
								break 'b35;
							} else {
								v239 = f32::from_bits(2139095040u32 as u32);
								v204 = splat(v239.to_bits());
								break 'b35;
							}
						}
					}
				}
				'b42: {
					v205 = bsl_r(v136, v204, v127);
					v208 = bsl_r(v136, ne64(and_r(v181, splat64(v122 as u64)), splat64(0u64 as u64)), v128);
					v209 = fla((fp as u64).wrapping_add(16896), 4);
					{ let v = v191; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v136, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = v205; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v136, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = and_r(v208, splat(1)); stj_u8(v136, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v216 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v136, 12);
					v219 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v221 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v223 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
					v224 = bsl_r(v136, v219, v129);
					v225 = bsl_r(v136, v221, v130);
					v226 = bsl_r(v136, v223, v131);
					if ((v46 != 0u32)) {
						v244 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v136, v224), 4);
						v250 = v244;
						break 'b42;
					} else {
						v246 = v226;
						v247 = bic_r(v136, v246);
						v248 = bsl_r(v247, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(1065353216u32).to_bits()));
						v250 = v248;
						break 'b42;
					}
				}
				v251 = mul_r(splat(2u32 as u32), v125);
				v254 = add64(splat64(v12 as u64), mul64(cat_w(v251, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v256 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(({ let w0 = words2(v225); regs2(core::array::from_fn(|j| (-(f32::from_bits(w0[j] as u32))).to_bits())) }).0[r], v250.0[r], v225.0[r])));
				{ let i = words2(v251); stj_u32(v136, v256, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v258 = add_r(v251, splat(1u32 as u32));
				v261 = add64(splat64(v12 as u64), mul64(cat_w(v258, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let i = words2(v258); stj_u32(v136, R(core::array::from_fn::<_, 2, _>(|r| vfmulq_f32_bits(v225.0[r], v250.0[r]))), |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if v137 {
					v265 = add_r(v125, splat(v88 as u32));
					(v124, v125, v126, v127, v128, v129, v130, v131) = (v136, v265, v191, v205, v208, v224, v225, v226);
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

/// `bestSplitAndAssignBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn ibd696a5f680ee09c(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v10: R<2>;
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
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v79: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v93: u32;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v97: u32;
	let mut v102: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u32;
	let mut v123: u32;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: bool;
	let mut v147: u32;
	let mut v143: u32;
	let mut v145: u32;
	let mut v148: u16;
	let mut v149: u32;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: u16;
	let mut v161: u16;
	let mut v162: u32;
	let mut v166: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v172: u64;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v195: u32;
	let mut v198: u64;
	let mut v199: i32;
	let mut v200: bool;
	let mut v207: R<2>;
	let mut v210: R<4>;
	let mut v213: R<4>;
	let mut v220: u64;
	let mut v223: u16;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v239: u32;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v229: i32;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v582: u32;
	let mut v263: R<2>;
	let mut v261: R<2>;
	let mut v255: bool;
	let mut v588: u32;
	let mut v264: f32;
	let mut v265: i16;
	let mut v266: R<4>;
	let mut v270: R<4>;
	let mut v272: R<4>;
	let mut v274: R<4>;
	let mut v278: R<4>;
	let mut v280: R<4>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v532: u32;
	let mut v590: u32;
	let mut v593: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: u32;
	let mut v537: u32;
	let mut v538: u32;
	let mut v542: R<2>;
	let mut v600: u32;
	let mut v598: u32;
	let mut v594: u32;
	let mut v323: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: bool;
	let mut v572: u16;
	let mut v601: u32;
	let mut v603: bool;
	let mut v294: u32;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v364: bool;
	let mut v553: R<4>;
	let mut v556: u32;
	let mut v557: R<2>;
	let mut v550: u32;
	let mut v611: bool;
	let mut v606: u32;
	let mut v608: u32;
	let mut v609: bool;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v564: bool;
	let mut v612: bool;
	let mut v329: u32;
	let mut v347: R<4>;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v386: R<2>;
	let mut v624: u64;
	let mut v407: R<2>;
	let mut v388: R<2>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v459: R<4>;
	let mut v473: R<4>;
	let mut v476: R<4>;
	let mut v479: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v635: u32;
	let mut v397: u32;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v429: R<2>;
	let mut v432: R<4>;
	let mut v433: R<2>;
	let mut v436: R<4>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v638: i16;
	let mut v639: u32;
	let mut v640: u32;
	let mut v657: u32;
	let mut v658: u32;
	let mut v414: u32;
	let mut v439: u32;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v642: i32;
	let mut v647: R<2>;
	let mut v648: R<4>;
	let mut v650: R<4>;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: bool;
	let mut v659: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v942: u64;
	let mut v441: u64;
	let mut v442: R<4>;
	let mut v444: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v888: bool;
	let mut v948: u32;
	let mut v946: u32;
	let mut v449: u32;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v690: R<4>;
	let mut v692: R<2>;
	let mut v693: R<4>;
	let mut v696: R<4>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<4>;
	let mut v708: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<4>;
	let mut v718: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: bool;
	let mut v670: u32;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: u32;
	let mut v675: u32;
	let mut v676: u32;
	let mut v680: R<2>;
	let mut v681: bool;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v763: u32;
	let mut v764: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v770: R<4>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v776: R<2>;
	let mut v777: R<4>;
	let mut v778: R<2>;
	let mut v782: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v902: R<2>;
	let mut v903: R<4>;
	let mut v891: u32;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v959: R<2>;
	let mut v961: R<2>;
	let mut v963: R<2>;
	let mut v965: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v744: bool;
	let mut v795: R<4>;
	let mut v790: u32;
	let mut v791: u32;
	let mut v792: bool;
	let mut v911: R<2>;
	let mut v916: bool;
	let mut v747: R<2>;
	let mut v749: R<2>;
	let mut v750: R<4>;
	let mut v751: R<2>;
	let mut v752: R<4>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v760: R<2>;
	let mut v804: bool;
	let mut v876: i16;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: bool;
	let mut v807: R<4>;
	let mut v924: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: bool;
	let mut v931: R<2>;
	let mut v819: R<4>;
	let mut v824: bool;
	let mut v832: R<2>;
	let mut v835: R<4>;
	let mut v836: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: u32;
	let mut v841: R<2>;
	let mut v844: R<2>;
	let mut v849: R<4>;
	let mut v850: R<2>;
	let mut v853: R<4>;
	let mut v858: R<4>;
	let mut v860: R<2>;
	let mut v863: R<4>;
	let mut v864: R<2>;
	let mut v868: R<2>;
	'b5: {
		v10 = k;
		v11 = (*cx.argv.add(0) as u64);
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u32).read_unaligned();
		v40 = R([vdupq_n_u32(0); 2]);
		v41 = (cx.tg as u64).wrapping_add(32);
		v62 = (((v11 as u64)) as *const u32).read_unaligned();
		v64 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v11.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v11.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v74 = (((v11.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v76 = (((v11.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0)) {
			v79 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v83 = (((v32.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v79 >= v83)) {
				return;
			} else {
				v88 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v93 = (((v32.wrapping_add((((v33.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v88 >= v93)) {
					return;
				} else {
					v97 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v102 = (((v32.wrapping_add((((v33.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v97 >= v102)) {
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
	v107 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v108 = iota(cx.lid0);
	v109 = and_r(v108, splat(0xffff));
	if ((v107 >= v62)) {
		return;
	} else {
		'b16: {
			v113 = (v107 as u64);
			v114 = v113.wrapping_mul(28u64);
			v115 = v12.wrapping_add(v114);
			v116 = v15.wrapping_add(v114);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v119 = (((v117 as u16)) as u32);
			if ((v119 != 0u32)) {
				v123 = (((v116.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v123 != 0u32)) {
					v129 = ceq_r(v109, splat(0u32 as u32));
					v130 = and_r(v10, v129);
					v131 = any(&v130);
					if v131 {
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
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
			v134 = (v119 == 0u32);
			if v134 {
				v147 = 1u32;
				break 'b21;
			} else {
				v143 = (((v116.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v143 as u16)) as u32);
				v147 = v145;
				break 'b21;
			}
		}
		v148 = (v147 as u16);
		v149 = (v148 as u32);
		if ((v149 == 0u32)) {
			v154 = ceq_r(v109, splat(0u32 as u32));
			v155 = and_r(v10, v154);
			v156 = any(&v155);
			if v156 {
				(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v159 = (((v115.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v161 = (((v115.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v162 = v107.wrapping_mul(v72);
				v166 = v16.wrapping_add((((v162.wrapping_mul(v68) as u64)).wrapping_mul(32u64)));
				v167 = (v162 as u64);
				v169 = v18.wrapping_add(v167.wrapping_mul(4u64));
				v171 = v23.wrapping_add(v167.wrapping_mul(8u64));
				v172 = v24.wrapping_add(v167);
				v176 = v25.wrapping_add((((v107.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v177 = v167.wrapping_mul(2u64);
				v178 = v26.wrapping_add(v177);
				v179 = v27.wrapping_add(v177);
				v180 = v109;
				v182 = ceq_r(v180, splat(0u32 as u32));
				v183 = and_r(v10, v182);
				v184 = any(&v183);
				if v184 {
					'b31: {
						if v134 {
							(((v116.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v207 = { let b = bits(&v183); let x = (v149 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					(((v41.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words2(v207)[last(&v183)] as u32));
					v210 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v183, 8);
					{ let i = words2(iota(0)); stj_u32(v183, v207, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v213 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words2(iota(0)); stj_u32(v183, splat(v149 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v220 = v22.wrapping_add((((v64.wrapping_add(v107).wrapping_mul(v66).wrapping_add(v119) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v183) & 7] as *const u8, (v220 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v195 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v198 = v19.wrapping_add((((v195 as u64)).wrapping_mul(40u64)));
				v199 = (v148 as i32);
				v200 = ((0i64 as i32) < v199);
				if v200 {
					(v223, v224, v225, v226, v227, v228) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v229 = (v223 as i32);
							v232 = and_r(add_r(splat(v229 as u32), v109), splat(0xffff));
							v233 = v232;
							v235 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v233.0[r]), vreinterpretq_s32_u32(splat(v199 as u32).0[r]))));
							v236 = and_r(v10, v235);
							v237 = any(&v236);
							if v237 {
								'b45: {
									if v134 {
										v263 = splat(1u32 as u32);
										break 'b45;
									} else {
										v261 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v236, v232), 4);
										v263 = v261;
										break 'b45;
									}
								}
								'b61: {
									v264 = f32::from_bits(2139095040u32 as u32);
									v265 = ((-1i64 as i32) as i16);
									v266 = fla((fp as u64).wrapping_add(31232), 12);
									zrob((fp as u64).wrapping_add(31232), &v236, 12);
									zro(at((fp as u64).wrapping_add(31232), iota(0), 12), &v236, 8);
									{ let i = words2(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v270 = fla((fp as u64).wrapping_add(31236), 12);
									{ let i = words2(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31236)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v272 = fla((fp as u64).wrapping_add(31240), 12);
									{ let i = words2(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31240)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v274 = fla((fp as u64).wrapping_add(31744), 12);
									zrob((fp as u64).wrapping_add(31744), &v236, 12);
									zro(at((fp as u64).wrapping_add(31744), iota(0), 12), &v236, 8);
									{ let i = words2(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31744)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v278 = fla((fp as u64).wrapping_add(31748), 12);
									{ let i = words2(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31748)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v280 = fla((fp as u64).wrapping_add(31752), 12);
									{ let i = words2(iota(0)); stj_u32(v236, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31752)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v283 = cne_r(v263, splat(0u32 as u32));
									v284 = and_r(v236, v283);
									v285 = any(&v284);
									if v285 {
										'b69: {
											if v285 {
												v323 = (v159 as u32);
												if ((0u32 < v323)) {
													(v294, v295, v296) = (0u32, splat(v264.to_bits()), splat((-1i64 as i32) as u32));
													'l79: loop {
														v301 = add64(splat64(v166 as u64), mul64(sx64(mul_r(v233, splat(((v159 as i32)) as u32))), splat64(32u64 as u64)));
														v304 = add64(v301, splat64((((v294 as u64)).wrapping_mul(32u64)) as u64));
														v306 = lda_i16(add64(v304, splat64(6u64 as u64)), v284);
														v309 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v306.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v310 = and_r(v284, v309);
														v311 = bic_r(v284, v310);
														v312 = lda_u32(v304, v311);
														v314 = ({ let w0 = words2(v312); let w1 = words2(v295); regs2(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v315 = and_r(v311, v314);
														v316 = bsl_r(v315, v312, v295);
														v318 = bsl_r(v315, splat(((v294 as i32)) as u32), v296);
														if v285 {
															v329 = v294.wrapping_add(1u32);
															if v285 {
																if ((v329 < v323)) {
																	(v294, v295, v296) = (v329, v316, v318);
																	continue 'l79;
																} else {
																	(v320, v321) = (v318, v316);
																	break 'b69;
																}
															} else {
																(v320, v321) = (v318, v316);
																break 'b69;
															}
														} else {
															(v320, v321) = (v318, v316);
															break 'b69;
														}
													}
												} else {
													(v320, v321) = (splat((-1i64 as i32) as u32), splat(v264.to_bits()));
													break 'b69;
												}
											} else {
												(v320, v321) = (splat((-1i64 as i32) as u32), splat(v264.to_bits()));
												break 'b69;
											}
										}
										if v285 {
											v338 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v320.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v339 = and_r(v284, v338);
											v340 = any(&v339);
											if v340 {
												v347 = add64(splat64(v166 as u64), mul64(sx64(mul_r(v233, splat(((v159 as i32)) as u32))), splat64(32u64 as u64)));
												v351 = add64(v347, mul64(cat_w(v320, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
												v353 = lda_i16(add64(v351, splat64(4u64 as u64)), v339);
												v354 = bsl_r(v339, v353, splat(v265 as i32 as u32));
												v356 = lda_i16(add64(v351, splat64(6u64 as u64)), v339);
												v357 = bsl_r(v339, v356, splat(v265 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(31232), iota(0), 12), l64(add64(v351, splat64(8u64 as u64))), &v339, 12);
												cpy(at((fp as u64).wrapping_add(31744), iota(0), 12), l64(add64(v351, splat64(20u64 as u64))), &v339, 12);
												(v289, v290, v291, v292) = (v320, v354, v321, v357);
												break 'b61;
											} else {
												(v289, v290, v291, v292) = (v320, splat(v265 as i32 as u32), v321, splat(v265 as i32 as u32));
												break 'b61;
											}
										} else {
											(v289, v290, v291, v292) = (v320, splat(v265 as i32 as u32), v321, splat(v265 as i32 as u32));
											break 'b61;
										}
									} else {
										(v289, v290, v291, v292) = (splat((-1i64 as i32) as u32), splat(v265 as i32 as u32), splat(v264.to_bits()), splat(v265 as i32 as u32));
										break 'b61;
									}
								}
								if v237 {
									'b92: {
										v364 = (v76 != 0u32);
										if v364 {
											v368 = bsl_r(v236, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v289.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v364 { u32::MAX } else { 0 }));
											v371 = v368;
											break 'b92;
										} else {
											v371 = splat(if v364 { u32::MAX } else { 0 });
											break 'b92;
										}
									}
									'b109: {
										v372 = v371;
										v373 = and_r(v236, v372);
										v377 = lda_u32(add64(splat64(v14 as u64), mul64(sx64(v290), splat64(4u64 as u64))), v373);
										v380 = and_r(v371, ceq_r(v377, splat(2u32 as u32)));
										v381 = and_r(v236, v380);
										v382 = any(&v381);
										if v382 {
											'b113: {
												if v382 {
													if ((0u32 < v70)) {
														(v388, v389, v390, v391) = (v381, 0u32, splat(0u32 as u32), v40);
														'l118: loop {
															v397 = (((base_on(&v388, (v13.wrapping_add((((v107.wrapping_mul(v70).wrapping_add(v389) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v400 = ceq_r(splat(v397 as u32), v289);
															v401 = and_r(v388, v400);
															v402 = bsl_r(v401, splat(v389 as u32), v390);
															v403 = orr_r(v391, v401);
															v404 = bic_r(v388, v403);
															v405 = any(&v404);
															if v405 {
																v414 = v389.wrapping_add(1u32);
																if v405 {
																	if ((v414 < v70)) {
																		(v388, v389, v390, v391) = (v404, v414, v402, v403);
																		continue 'l118;
																	} else {
																		v407 = v402;
																		break 'b113;
																	}
																} else {
																	v407 = v402;
																	break 'b113;
																}
															} else {
																v407 = v402;
																break 'b113;
															}
														}
													} else {
														v407 = splat(0u32 as u32);
														break 'b113;
													}
												} else {
													v407 = splat(0u32 as u32);
													break 'b113;
												}
											}
											if v382 {
												v423 = { let b = bits(&v381); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v30.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v424 = bsl_r(v381, v423, splat(4294967295u32 as u32));
												v429 = mul_r(add_r(mul_r(add_r(splat(v162 as u32), v232), splat(v70 as u32)), v407), splat(16u32 as u32));
												v432 = add64(splat64(v17 as u64), mul64(cat_w(v429, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v433 = mul_r(v424, splat(16u32 as u32));
												v436 = add64(splat64(v20 as u64), mul64(cat_w(v433, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												if v382 {
													v439 = 0u32;
													'l138: loop {
														v441 = ((v439 as u64)).wrapping_mul(4u64);
														v442 = add64(v436, splat64(v441 as u64));
														v444 = ld_u32((0u64.wrapping_add((v17 as u64)).wrapping_add((v441 as u64))) as *const u8, ix_on(v381, v429), 4);
														{ let i = words2(v433); stj_u32(v381, v444, |j| ((0u64.wrapping_add((v20 as u64)).wrapping_add((v441 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v382 {
															v449 = v439.wrapping_add(1u32);
															if v382 {
																if ((v449 < 16u32)) {
																	v439 = v449;
																	continue 'l138;
																} else {
																	v386 = v424;
																	break 'b109;
																}
															} else {
																v386 = v424;
																break 'b109;
															}
														} else {
															v386 = v424;
															break 'b109;
														}
													}
												} else {
													v386 = v424;
													break 'b109;
												}
											} else {
												v386 = splat(4294967295u32 as u32);
												break 'b109;
											}
										} else {
											v386 = splat(4294967295u32 as u32);
											break 'b109;
										}
									}
									if v237 {
										v459 = add64(splat64(v198 as u64), mul64(cat_w(v232, R([vdupq_n_u32(0); 2])), splat64(40u64 as u64)));
										{ let i = words2(v232); stj_u32(v236, v291, |j| ((0u64.wrapping_add((v198 as u64))).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words2(v232); stj_u16(v236, v290, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words2(v232); stj_u16(v236, v292, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										cpy(at(0u64.wrapping_add((v198 as u64)).wrapping_add(8u64), v232, 40), at((fp as u64).wrapping_add(31232), iota(0), 12), &v236, 12);
										cpy(at(0u64.wrapping_add((v198 as u64)).wrapping_add(20u64), v232, 40), at((fp as u64).wrapping_add(31744), iota(0), 12), &v236, 12);
										{ let i = words2(v232); stj_u32(v236, v263, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words2(v232); stj_u32(v236, v386, |j| ((0u64.wrapping_add((v198 as u64)).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										v473 = fla((fp as u64).wrapping_add(34048), 4);
										zrob((fp as u64).wrapping_add(34048), &v236, 4);
										{ let i = words2(iota(0)); stj_u16(v236, splat(v265 as i32 as u32), |j| (((fp as u64).wrapping_add(34048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v476 = fla((fp as u64).wrapping_add(34050), 4);
										{ let i = words2(iota(0)); stj_u16(v236, splat(v265 as i32 as u32), |j| (((fp as u64).wrapping_add(34050)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v479 = add_r(splat(v195 as u32), v232);
										cpy(at(0u64.wrapping_add((v21 as u64)), v479, 4), at((fp as u64).wrapping_add(34048), iota(0), 4), &v236, 4);
										v485 = ceq_r(v290, splat((-1i64 as i32) as u32));
										v486 = v485;
										v487 = bic_r(v236, v486);
										v488 = ld_u32(((fp as u64).wrapping_add(31232)) as *const u8, iota(0), 12);
										v489 = ceq_r(v488, splat((0i64 as i32) as u32));
										v490 = v489;
										v491 = bic_r(v487, v490);
										v492 = ld_u32(((fp as u64).wrapping_add(31236)) as *const u8, iota(0), 12);
										v494 = orr_r(v489, ceq_r(v492, splat((0i64 as i32) as u32)));
										v495 = v494;
										v496 = and_r(v487, v495);
										v497 = ld_u32(((fp as u64).wrapping_add(31744)) as *const u8, iota(0), 12);
										v498 = ceq_r(v497, splat((0i64 as i32) as u32));
										v499 = v498;
										v500 = bic_r(v496, v499);
										v501 = ld_u32(((fp as u64).wrapping_add(31748)) as *const u8, iota(0), 12);
										v505 = orr_r(v485, and_r(v494, orr_r(v498, ceq_r(v501, splat((0i64 as i32) as u32)))));
										v506 = bsl_r(v236, v505, splat(if false { u32::MAX } else { 0 }));
										if ((v229 == (0i64 as i32))) {
											v510 = bsl_r(v236, v263, v224);
											v511 = bsl_r(v236, v505, v225);
											v513 = ceq_r(v506, R([vdupq_n_u32(0); 2]));
											v514 = and_r(v236, v513);
											v515 = any(&v514);
											if v515 {
												v518 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v519 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v520 = { let w0 = words2(v518); let w1 = words2(v519); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v522 = bsl_r(v514, v520, v226);
												v523 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v524 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v526 = bsl_r(v514, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v523.0[r]), vreinterpretq_s32_u32(v524.0[r])))), v227);
												(v250, v251, v252, v253, v254) = (v506, v510, v511, v522, v526);
												break 'b42;
											} else {
												(v250, v251, v252, v253, v254) = (v506, v510, v511, v226, v227);
												break 'b42;
											}
										} else {
											(v250, v251, v252, v253, v254) = (v506, v224, v225, v226, v227);
											break 'b42;
										}
									} else {
										(v250, v251, v252, v253, v254) = (splat(if false { u32::MAX } else { 0 }), v224, v225, v226, v227);
										break 'b42;
									}
								} else {
									(v250, v251, v252, v253, v254) = (splat(if false { u32::MAX } else { 0 }), v224, v225, v226, v227);
									break 'b42;
								}
							} else {
								(v250, v251, v252, v253, v254) = (splat(if false { u32::MAX } else { 0 }), v224, v225, v226, v227);
								break 'b42;
							}
						}
						'b55: {
							v255 = any(&v10);
							if v255 {
								if ((v74 != 0u32)) {
									'b74: {
										v534 = v250;
										v535 = and_r(v10, v534);
										v536 = bits(&v535) as u32;
										v537 = (v536.count_ones() as u32);
										v538 = bits(&v535) as u32;
										v542 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v538 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v180.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										if v237 {
											'b84: {
												v545 = and_r(v236, v534);
												v546 = bic_r(v236, v534);
												v547 = any(&v545);
												if v547 {
													v553 = add64(splat64(v172 as u64), cat_w(v232, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v232); stj_u8(v545, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v556 = v228.wrapping_add(0u32);
													v557 = add_r(splat(v556 as u32), v542);
													{ let i = words2(v557); stj_u16(v545, v232, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													break 'b84;
												} else {
													break 'b84;
												}
											}
											v564 = any(&v546);
											if v564 {
												{ let i = words2(v232); stj_u8(v546, splat(0u8 as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b74;
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									}
									v550 = v228.wrapping_add(v537);
									v532 = v550;
									break 'b55;
								} else {
									v532 = v228;
									break 'b55;
								}
							} else {
								v532 = v228;
								break 'b55;
							}
						}
						if v255 {
							v572 = (v229.wrapping_add((8i64 as i32)) as u16);
							if v255 {
								if ((((v572 as i32)) < v199)) {
									(v223, v224, v225, v226, v227, v228) = (v572, v251, v252, v253, v254, v532);
									continue 'l34;
								} else {
									(v239, v240, v241, v242, v243) = (v532, v252, v251, v253, v254);
									break 'b35;
								}
							} else {
								(v239, v240, v241, v242, v243) = (v532, v252, v251, v253, v254);
								break 'b35;
							}
						} else {
							(v239, v240, v241, v242, v243) = (v532, v252, v251, v253, v254);
							break 'b35;
						}
					}
				} else {
					(v239, v240, v241, v242, v243) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v74 == 0u32)) {
				return;
			} else {
				'b48: {
					v582 = v149.wrapping_sub(v239);
					if ((v582 == 0u32)) {
						v588 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v582 > v239)) {
								v590 = v582.wrapping_sub(v239);
								v593 = v590;
								break 'b58;
							} else {
								v593 = 0u32;
								break 'b58;
							}
						}
						v594 = v149.wrapping_add(v593);
						v588 = v594;
						break 'b48;
					}
				}
				'b66: {
					if v134 {
						v600 = 0u32;
						break 'b66;
					} else {
						v598 = (((v116.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v600 = v598;
						break 'b66;
					}
				}
				'b87: {
					v601 = v600.wrapping_add(v149);
					v603 = (v588 > ((v161 as u32)));
					if v603 {
						v611 = v603;
						break 'b87;
					} else {
						v606 = v601.wrapping_add(v588);
						v608 = (((v115.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v609 = (v606 > v608);
						v611 = v609;
						break 'b87;
					}
				}
				v612 = v611;
				if v612 {
					if v184 {
						(((v116.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b110: {
						if v184 {
							v624 = v176.wrapping_add(0u64);
							(((v176.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v624 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b110;
						} else {
							break 'b110;
						}
					}
					'b125: {
						if ((v582 > 0u32)) {
							'b133: {
								if v200 {
									(v638, v639, v640) = ((0i64 as i16), 0u32, 0u32);
									'l132: loop {
										'b150: {
											v642 = (((v638 as u16)) as i32);
											v647 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v642 as u32), v109), splat(0xffff)).0[r])))))), splat(0xffff));
											v648 = cat_w(v647, R([vdupq_n_u32(0); 2]));
											v650 = add64(splat64(v171 as u64), mul64(v648, splat64(8u64 as u64)));
											v651 = v647;
											v653 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v651.0[r]), vreinterpretq_s32_u32(splat(v199 as u32).0[r]))));
											v654 = and_r(v10, v653);
											v655 = any(&v654);
											if v655 {
												if ((v642 == (0i64 as i32))) {
													'b169: {
														v683 = bsl_r(v654, v240, splat(if true { u32::MAX } else { 0 }));
														v684 = v683;
														v685 = and_r(v654, v684);
														v686 = bic_r(v654, v684);
														v687 = any(&v685);
														if v687 {
															{ let i = words2(v647); stj_u32(v685, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words2(v647); stj_u32(v685, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b169;
														} else {
															break 'b169;
														}
													}
													v735 = bsl_r(v686, v241, splat((0i64 as i32) as u32));
													v736 = bsl_r(v686, v242, splat(0u32 as u32));
													v737 = bsl_r(v686, v243, splat(if false { u32::MAX } else { 0 }));
													(v666, v667, v668, v669) = (v736, v683, v737, v735);
													break 'b150;
												} else {
													'b170: {
														v690 = add64(splat64(v198 as u64), mul64(v648, splat64(40u64 as u64)));
														v692 = ld_i16((0u64.wrapping_add((v198 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v654, v647), 40);
														v693 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), at(0u64.wrapping_add((v198 as u64)).wrapping_add(8u64), v647, 40), &v654, 12);
														v696 = fla((fp as u64).wrapping_add(33536), 12);
														cpy(at((fp as u64).wrapping_add(33536), iota(0), 12), at(0u64.wrapping_add((v198 as u64)).wrapping_add(20u64), v647, 40), &v654, 12);
														v700 = ceq_r(v692, splat((-1i64 as i32) as u32));
														v701 = v700;
														v702 = bic_r(v654, v701);
														v703 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v704 = ceq_r(v703, splat((0i64 as i32) as u32));
														v705 = v704;
														v706 = bic_r(v702, v705);
														v707 = fla((fp as u64).wrapping_add(33028), 12);
														v708 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v710 = orr_r(v704, ceq_r(v708, splat((0i64 as i32) as u32)));
														v711 = v710;
														v712 = and_r(v702, v711);
														v713 = ld_u32(((fp as u64).wrapping_add(33536)) as *const u8, iota(0), 12);
														v714 = ceq_r(v713, splat((0i64 as i32) as u32));
														v715 = v714;
														v716 = bic_r(v712, v715);
														v717 = fla((fp as u64).wrapping_add(33540), 12);
														v718 = ld_u32(((fp as u64).wrapping_add(33540)) as *const u8, iota(0), 12);
														v723 = bsl_r(v654, orr_r(v700, and_r(v710, orr_r(v714, ceq_r(v718, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v724 = v723;
														v725 = and_r(v654, v724);
														v726 = bic_r(v654, v724);
														v727 = any(&v725);
														if v727 {
															{ let i = words2(v647); stj_u32(v725, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words2(v647); stj_u32(v725, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b170;
														} else {
															break 'b170;
														}
													}
													v744 = any(&v726);
													if v744 {
														v747 = ld_u32((0u64.wrapping_add((v198 as u64)).wrapping_add(32u64)) as *const u8, ix_on(v726, v647), 40);
														v749 = bsl_r(v726, v747, splat((0i64 as i32) as u32));
														v750 = fla((fp as u64).wrapping_add(33032), 12);
														v751 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v752 = fla((fp as u64).wrapping_add(33544), 12);
														v753 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v754 = { let w0 = words2(v751); let w1 = words2(v753); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v756 = bsl_r(v726, v754, splat(0u32 as u32));
														v757 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v758 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v760 = bsl_r(v726, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v757.0[r]), vreinterpretq_s32_u32(v758.0[r])))), splat(if false { u32::MAX } else { 0 }));
														(v666, v667, v668, v669) = (v756, v723, v760, v749);
														break 'b150;
													} else {
														(v666, v667, v668, v669) = (splat(0u32 as u32), v723, splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
														break 'b150;
													}
												}
											} else {
												(v666, v667, v668, v669) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
												break 'b150;
											}
										}
										'b173: {
											v670 = { let v = words2(v666); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
											v672 = ceq_r(v667, R([vdupq_n_u32(0); 2]));
											v673 = and_r(v10, v672);
											v674 = bits(&v673) as u32;
											v675 = (v674.count_ones() as u32);
											v676 = bits(&v673) as u32;
											v680 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v676 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v180.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v681 = any(&v673);
											if v681 {
												'b179: {
													v763 = v639.wrapping_add(0u32);
													v764 = add_r(splat(v763 as u32), v680);
													v766 = clt_r(v764, splat(v239 as u32));
													v767 = and_r(v673, v766);
													v768 = bic_r(v673, v766);
													v770 = mul64(cat_w(v764, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64));
													v772 = ld_u16(base_on(&v767, 0u64.wrapping_add((v31 as u64))), ix_on(v767, v764), 2);
													v773 = v772;
													v776 = bsl_r(v768, add_r(splat(v149 as u32), sub_r(v764, splat(v239 as u32))), v773);
													v777 = add64(splat64(v178 as u64), v770);
													v778 = and_r(v776, splat(0xffff));
													{ let i = words2(v764); stj_u16(v673, v778, |j| ((0u64.wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words2(v764); stj_u16(v673, v647, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v782 = add_r(splat(1u32 as u32), v764);
													v784 = clt_r(v782, splat(255u32 as u32));
													v785 = and_r(v673, v784);
													v786 = bic_r(v673, v784);
													v787 = any(&v785);
													if v787 {
														v795 = add64(splat64(v172 as u64), cat_w(v776, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v776); stj_u8(v785, and_r(v782, splat(0xff)), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words2(v782); stj_u16(v785, v778, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b179;
													} else {
														break 'b179;
													}
												}
												'b190: {
													v804 = any(&v786);
													if v804 {
														v807 = add64(splat64(v172 as u64), cat_w(v776, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v776); stj_u8(v786, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												'b197: {
													v813 = ceq_r(v668, R([vdupq_n_u32(0); 2]));
													v814 = and_r(v673, v813);
													v815 = bic_r(v673, v813);
													v816 = any(&v814);
													if v816 {
														{ let i = words2(v647); stj_u32(v814, v651, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v819 = add64(v650, splat64(4u64 as u64));
														{ let i = words2(v647); stj_u32(v814, v776, |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b197;
													} else {
														break 'b197;
													}
												}
												'b200: {
													v824 = any(&v815);
													if v824 {
														{ let i = words2(v647); stj_u32(v815, v776, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words2(v647); stj_u32(v815, v651, |j| ((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b200;
													} else {
														break 'b200;
													}
												}
												v832 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v673, v647), 8);
												v835 = add64(splat64(v169 as u64), mul64(sx64(v832), splat64(4u64 as u64)));
												v836 = v669;
												v838 = ceq_r(v836, splat(0u32 as u32));
												v839 = bic_r(v673, v838);
												v840 = ((-1i64 as i32) as u32);
												v841 = R(core::array::from_fn::<_, 2, _>(|r| vclzq_u32(v836.0[r])));
												v844 = bsl_r(v839, sub_r(splat(31u32 as u32), v841), splat(v840 as u32));
												sta_u32(v835, v673, add_r(v836, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v844.0[r], vdupq_n_u32(31))))))));
												v849 = add64(v650, splat64(4u64 as u64));
												v850 = ld_u32((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v673, v647), 8);
												v853 = add64(splat64(v169 as u64), mul64(sx64(v850), splat64(4u64 as u64)));
												sta_u32(v853, v673, add_r(v836, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v844.0[r], vdupq_n_u32(31))))))));
												v858 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v673, 4);
												v860 = ld_u32((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v673, v647), 8);
												{ let i = words2(iota(0)); stj_u16(v673, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v860.0[r])))))), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v863 = fla((fp as u64).wrapping_add(35586), 4);
												v864 = ld_u32((0u64.wrapping_add((v171 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v673, v647), 8);
												{ let i = words2(iota(0)); stj_u16(v673, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v864.0[r])))))), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v868 = add_r(splat(v195 as u32), v647);
												cpy(at(0u64.wrapping_add((v21 as u64)), v868, 4), at((fp as u64).wrapping_add(35584), iota(0), 4), &v673, 4);
												break 'b173;
											} else {
												break 'b173;
											}
										}
										v790 = v640.wrapping_add(v670);
										v791 = v639.wrapping_add(v675);
										v792 = any(&v10);
										if v792 {
											v876 = (((v642.wrapping_add((8i64 as i32)) as u16)) as i16);
											if v792 {
												if ((((((v876 as u16)) as i32)) < v199)) {
													(v638, v639, v640) = (v876, v791, v790);
													continue 'l132;
												} else {
													(v657, v658) = (v791, v790);
													break 'b133;
												}
											} else {
												(v657, v658) = (v791, v790);
												break 'b133;
											}
										} else {
											(v657, v658) = (v791, v790);
											break 'b133;
										}
									}
								} else {
									(v657, v658) = (0u32, 0u32);
									break 'b133;
								}
							}
							v659 = add_r(splat(v657 as u32), v180);
							(v886, v887) = (v10, v659);
							'l141: loop {
								'b164: {
									v888 = any(&v886);
									if v888 {
										v894 = clt_r(v887, splat(v239 as u32));
										v895 = and_r(v886, v894);
										v896 = any(&v895);
										if v896 {
											v902 = ld_u16((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v895, v887), 2);
											v903 = cat_w(v902, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v902); stj_u8(v895, splat(0u8 as u32), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words2(v902); stj_u32(v895, splat(0u32 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v896 {
												v911 = add_r(v887, splat(8u32 as u32));
												(v886, v887) = (v895, v911);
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
								v891 = 255u32.min(v588.checked_div(2u32).unwrap_or(0));
								(v914, v915) = (v10, v659);
								'l176: loop {
									v916 = any(&v914);
									if v916 {
										v919 = clt_r(v915, splat(v891 as u32));
										v920 = and_r(v914, v919);
										v921 = any(&v920);
										if v921 {
											v924 = add_r(v915, splat(1u32 as u32));
											{ let i = words2(v924); stj_u16(v920, splat(0u16 as u32), |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v921 {
												v931 = add_r(v915, splat(8u32 as u32));
												(v914, v915) = (v920, v931);
												continue 'l176;
											} else {
												v635 = v658;
												break 'b125;
											}
										} else {
											v635 = v658;
											break 'b125;
										}
									} else {
										v635 = v658;
										break 'b125;
									}
								}
							}
						} else {
							v635 = 0u32;
							break 'b125;
						}
					}
					if v184 {
						'b153: {
							(((v116.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v149);
							(((v116.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v588);
							(((v116.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v635);
							(((v116.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v195);
							v942 = v116.wrapping_add(12u64);
							if v134 {
								v948 = 0u32;
								break 'b153;
							} else {
								v946 = (((v942 as u64)) as *const u32).read_unaligned();
								v948 = v946;
								break 'b153;
							}
						}
						(((v942 as u64)) as *mut u32).write_unaligned(v948.wrapping_add(v149));
						(((v116 as u64)) as *mut u32).write_unaligned(v119.wrapping_add(1u32));
						(((v28.wrapping_add(v113.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v582);
						if ((v588 > 0u32)) {
							{ let b = bits(&v183); let xs = words2(splat(1u32 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r | x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v183); let xs = words2(splat(v588 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v183); let xs = words2(splat(v149 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v183); let xs = words2(splat(v582 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `rootWeightsBatchKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn ic009872dbeab6ea3(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i711ca49062fd7b77(cx, st),
		1 => i15e8c3ad46d97d54(cx, st),
		_ => 4294967295,
	}
}

/// `rowBucketsKernel`'s chunk of some lanes.
pub(super) unsafe fn ic4c5bbb112c4c289(cx: Cx, k: R<2>) {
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
								v108 = ie5ffa54ceb0d5d1d(cx, fp.wrapping_add(11264), v100[0], v100[1], v69[0], v69[1], v69[2], v69[3], v90[0], v90[1]);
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

