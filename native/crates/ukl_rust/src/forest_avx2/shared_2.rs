//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `updatePartitionNumbersBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27e8c280bd43e28f(cx: Cx, k: R<1>) {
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
	let mut v82: R<1>;
	let mut v72: u32;
	let mut v77: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v91: u32;
	let mut v94: R<1>;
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
	let mut v151: R<1>;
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
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v201: bool;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v208: bool;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: u16;
	let mut v214: i32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v263: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v461: u64;
	let mut v465: R<1>;
	let mut v278: R<2>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v291: R<2>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v310: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v333: R<1>;
	let mut v342: R<1>;
	let mut v346: R<2>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v356: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: u32;
	let mut v380: u32;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: u32;
	let mut v385: u32;
	let mut v386: u32;
	let mut v388: u32;
	let mut v370: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v397: R<1>;
	let mut v398: u32;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v442: u32;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v419: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<1>;
	let mut v431: R<1>;
	let mut v433: R<2>;
	let mut v434: R<1>;
	let mut v438: R<1>;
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
				v151 = { let v = words1(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v82.0[r], vdupq_n_s32(-3))))); let l = words1(splat(0u32 as u32)); let b = bits(&v2); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v152 = v93.checked_div(8u32).unwrap_or(0);
				v154 = v47.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v155 = (words1(v151)[first(&v2) & 7] as u32);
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
												v194 = add64(splat64(v124 as u64), mul64(cat_w(v187, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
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
															v225 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v221.0[r], v190.0[r])));
															v226 = v225;
															v227 = and_r(v226, splat((2147483647i64 as i32) as u32));
															v228 = add_r(v221, splat(1u32 as u32));
															v232 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v228.0[r], v190.0[r])));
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
													v249 = add64(splat64(v144 as u64), mul64(cat_w(v211, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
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
															v278 = add64(splat64(v142 as u64), mul64(cat_w(v259, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
															v280 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v258, v259), 40);
															v281 = and_r(v280, splat(65535u32 as u32));
															v282 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v280.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))));
															v284 = mul64(cat_w(v281, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
															v286 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v281.0[r], v258.0[r])));
															v288 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v15 as u64))) as *const u32, v281.0[r], v258.0[r])));
															v291 = add64(splat64(v14 as u64), mul64(cat_w(v288, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v293 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v16 as u64))) as *const u32, v281.0[r], v258.0[r])));
															v294 = mul_r(v293, v187);
															v295 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v294.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
															v296 = and_r(v294, splat(31u32 as u32));
															v300 = lda_u32(add64(v291, mul64(cat_w(v295, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v258);
															v301 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v300.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v296.0[r], vdupq_n_u32(31)))))));
															v304 = cgt_r(add_r(v296, v293), splat(32u32 as u32));
															v305 = and_r(v258, v304);
															v310 = lda_u32(add64(v291, mul64(cat_w(add_r(v295, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v305);
															v314 = bsl_r(v305, orr_r(v301, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v310.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v296).0[r], vdupq_n_u32(31))))))), v301);
															v317 = and_r(v314, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v293.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)));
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
																		v346 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v342, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v348 = and_r(v317, splat(0xffff));
																		v349 = clt_r(v348, splat(512u32 as u32));
																		v350 = v349;
																		v351 = and_r(v328, v350);
																		v356 = lda_u32(add64(v346, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v348.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v351);
																		v363 = and_r(ceq_r(and_r(v349, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v356.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v348, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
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
														v335 = cne_r(v333, R([vdupq_n_u32(0); 1]));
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
													stj_u16(v273, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v263.0[r])))))), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(((((v186 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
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
															v397 = { let b = bits(&v393); let x = (v388 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v130 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															v398 = (words1(v397)[first(&v393) & 7] as u32);
															v399 = bsl_r(v393, splat(v398 as u32), splat(0u32 as u32));
															v402 = v399;
															break 'b70;
														} else {
															v402 = splat(0u32 as u32);
															break 'b70;
														}
													}
													v403 = { let v = words1(v402); let l = words1(splat(0u32 as u32)); let b = bits(&v2); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v409 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v385 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v94, splat(0xffff)).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
													v410 = any(&v382);
													if v410 {
														v414 = ld_u8((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v382, v263), 1);
														v415 = v414;
														v416 = add_r(v403, v409);
														v419 = add64(splat64(v134 as u64), mul64(cat_w(v416, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
														{ let i = words1(v416); stj_u32(v382, v187, |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														{ let i = words1(v416); stj_u16(v382, v263, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														{ let i = words1(v416); stj_u16(v382, v415, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v425 = add64(v419, splat64(8u64 as u64));
														v426 = add64(v425, splat64(0u64 as u64));
														v427 = mul_r(splat(2u32 as u32), v187);
														v431 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v427.0[r], v382.0[r])));
														{ let i = words1(v416); stj_u32(v382, v431, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v433 = add64(v425, splat64(4u64 as u64));
														v434 = add_r(v427, splat(1u32 as u32));
														v438 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v434.0[r], v382.0[r])));
														{ let i = words1(v416); stj_u32(v382, v438, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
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
									{ let b = bits(&v455); let xs = words1(splat(((!1u32.wrapping_shl(((v158 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v461 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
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

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32a155d5e9988dc2(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<1>;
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
	let mut v42: R<1>;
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
	let mut v105: R<1>;
	let mut v106: u32;
	let mut v107: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: u32;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v502: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v297: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v305: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v306: bool;
	let mut v320: bool;
	let mut v308: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: f32;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v335: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v353: R<1>;
	let mut v358: R<1>;
	let mut v363: R<1>;
	let mut v368: R<1>;
	let mut v372: R<1>;
	let mut v419: R<1>;
	let mut v374: R<1>;
	let mut v378: R<1>;
	let mut v383: R<1>;
	let mut v388: R<1>;
	let mut v393: R<1>;
	let mut v398: R<1>;
	let mut v403: R<1>;
	let mut v408: R<1>;
	let mut v413: R<1>;
	let mut v417: R<1>;
	let mut v498: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v440: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v450: R<1>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v462: R<1>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v471: u32;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	'b5: {
		v19 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v42 = R([vdupq_n_u32(0); 1]);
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
		v112 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v113 = { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = { let w0 = words1(v115); let w1 = words1(splat(v116 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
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
					v139 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(0u64), v119);
					v142 = v139;
					break 'b15;
				} else {
					v142 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				if ((1u32 < v69)) {
					v146 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(32u64), v119);
					v149 = v146;
					break 'b21;
				} else {
					v149 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v153 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(64u64), v119);
					v156 = v153;
					break 'b24;
				} else {
					v156 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v160 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(96u64), v119);
					v163 = v160;
					break 'b27;
				} else {
					v163 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v167 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(128u64), v119);
					v170 = v167;
					break 'b30;
				} else {
					v170 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v174 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(160u64), v119);
					v177 = v174;
					break 'b33;
				} else {
					v177 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v181 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(192u64), v119);
					v184 = v181;
					break 'b36;
				} else {
					v184 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v188 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(224u64), v119);
					v191 = v188;
					break 'b39;
				} else {
					v191 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v193 = orr_r(v142, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v149.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v195 = orr_r(v156, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v163.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v197 = orr_r(v170, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v199 = orr_r(v184, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v191.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				if ((!v130)) {
					'b45: {
						if ((8u32 < v69)) {
							v221 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(256u64), v119);
							v224 = v221;
							break 'b45;
						} else {
							v224 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v228 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(288u64), v119);
							v231 = v228;
							break 'b51;
						} else {
							v231 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v235 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(320u64), v119);
							v238 = v235;
							break 'b57;
						} else {
							v238 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v242 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(352u64), v119);
							v245 = v242;
							break 'b65;
						} else {
							v245 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						if ((12u32 < v69)) {
							v249 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(384u64), v119);
							v252 = v249;
							break 'b74;
						} else {
							v252 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						if ((13u32 < v69)) {
							v256 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(416u64), v119);
							v259 = v256;
							break 'b82;
						} else {
							v259 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v263 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(448u64), v119);
							v266 = v263;
							break 'b88;
						} else {
							v266 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v270 = ia03832f3f6a021f3(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(480u64), v119);
							v273 = v270;
							break 'b93;
						} else {
							v273 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v275 = orr_r(v224, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v231.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v277 = orr_r(v238, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v245.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v279 = orr_r(v252, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v259.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v281 = orr_r(v266, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v273.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(v205, v206, v207, v208) = (v275, v277, v279, v281);
					break 'b44;
				} else {
					(v205, v206, v207, v208) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v209 = add_r(v117, splat(1u32 as u32));
			v213 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v209.0[r], v127.0[r])));
			v217 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v117.0[r], v127.0[r])));
			v218 = add_r(v217, v113);
			(v283, v284, v285, v286, v287) = (v127, v218, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v288 = any(&v283);
				if v288 {
					v291 = clt_r(v284, v213);
					v292 = and_r(v283, v291);
					v293 = any(&v292);
					if v293 {
						v297 = mul64(cat_w(v284, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v299 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v284.0[r], v292.0[r])));
						v300 = v299;
						(v303, v304, v305) = (v292, 0u32, v300);
						'l56: loop {
							'b64: {
								v306 = any(&v303);
								if v306 {
									'b66: {
										v320 = (v304 < v71);
										if v320 {
											v325 = bsl_r(v303, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v305.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v320 { u32::MAX } else { 0 }));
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
											v335 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v305.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32)))));
											v339 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v335.0[r], v330.0[r])));
											v340 = add_r(v335, splat(1u32 as u32));
											v344 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v340.0[r], v330.0[r])));
											v345 = and_r(v339, splat(65535u32 as u32));
											v346 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v339.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v130 {
												v349 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v345.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v353 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v349, splat(0u32 as u32)), splat(1))), v193);
												v358 = orr_r(v353, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v349, splat(1u32 as u32)), splat(1))), v195));
												v363 = orr_r(v358, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v349, splat(2u32 as u32)), splat(1))), v197));
												v368 = orr_r(v363, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v349, splat(3u32 as u32)), splat(1))), v199));
												v372 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v368.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v345, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v419 = v372;
												break 'b81;
											} else {
												v374 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v345.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v378 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(0u32 as u32)), splat(1))), v193);
												v383 = orr_r(v378, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(1u32 as u32)), splat(1))), v195));
												v388 = orr_r(v383, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(2u32 as u32)), splat(1))), v197));
												v393 = orr_r(v388, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(3u32 as u32)), splat(1))), v199));
												v398 = orr_r(v393, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(4u32 as u32)), splat(1))), v205));
												v403 = orr_r(v398, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(5u32 as u32)), splat(1))), v206));
												v408 = orr_r(v403, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(6u32 as u32)), splat(1))), v207));
												v413 = orr_r(v408, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v374, splat(7u32 as u32)), splat(1))), v208));
												v417 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v413.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v345, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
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
											v431 = cne_r(orr_r(v424, and_r(v427, and_r(v426, splat(1)))), R([vdupq_n_u32(0); 1]));
											v433 = ceq_r(v346, splat(2u32 as u32));
											v434 = and_r(v330, v433);
											v435 = any(&v434);
											if v435 {
												v440 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v344, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v442 = and_r(v419, splat(0xffff));
												v443 = clt_r(v442, splat(512u32 as u32));
												v444 = v443;
												v445 = and_r(v434, v444);
												v450 = lda_u32(add64(v440, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v442.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v445);
												v456 = bsl_r(v434, and_r(v443, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v450.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v442, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v431);
												v459 = v456;
												break 'b87;
											} else {
												v459 = v431;
												break 'b87;
											}
										}
										v462 = add_r(v335, sub_r(splat(3u32 as u32), and_r(v459, splat(1))));
										v466 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v462.0[r], v330.0[r])));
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
								v311 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v309.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v312 = and_r(v292, v311);
								v313 = f32::from_bits(2143289344u32 as u32);
								v314 = bsl_r(v312, splat(v313.to_bits()), v286);
								v315 = bsl_r(v312, splat(v313.to_bits()), v287);
								v316 = orr_r(v285, v312);
								v317 = bic_r(v292, v316);
								v318 = any(&v317);
								if v318 {
									v476 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v309, splat((1i64 as i32) as u32)));
									v478 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v284.0[r], v317.0[r])));
									v479 = mul_r(splat(2u32 as u32), v476);
									v483 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v479.0[r], v317.0[r])));
									v484 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v478.0[r], v483.0[r], v315.0[r])));
									v485 = bsl_r(v317, v484, v315);
									v486 = add_r(v479, splat(1u32 as u32));
									v490 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v486.0[r], v317.0[r])));
									v491 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v478.0[r], v490.0[r], v314.0[r])));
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
	(st.add(320) as *mut u32).write_unaligned(v73);
	(st.add(336) as *mut u32).write_unaligned(v110);
	(st.add(352) as *mut R<1>).write_unaligned(v112);
	(st.add(384) as *mut R<1>).write_unaligned(v113);
	(st.add(416) as *mut R<1>).write_unaligned(v121);
	(st.add(448) as *mut R<1>).write_unaligned(v126);
	(st.add(480) as *mut R<1>).write_unaligned(v127);
	(st.add(512) as *mut bool).write_unaligned(v128);
	(st.add(528) as *mut R<1>).write_unaligned(v134);
	(st.add(560) as *mut R<1>).write_unaligned(v135);
	return 1;
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e2b4ef2bee374bb(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v18 = (((v2 as u64)) as *const u32).read_unaligned();
		v20 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v22 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v24 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0)) {
			v29 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v33 = (((v8.wrapping_add((((v9 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v29 >= v33)) {
				return 4294967295;
			} else {
				v38 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v43 = (((v8.wrapping_add((((v9.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v38 >= v43)) {
					return 4294967295;
				} else {
					v47 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v52 = (((v8.wrapping_add((((v9.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 >= v52)) {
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
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v58 = iota(cx.lid0);
	v59 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	if ((v57 >= v18)) {
		return 4294967295;
	} else {
		v67 = v3.wrapping_add((((v57.wrapping_mul(v20.wrapping_add(1u32)) as u64)).wrapping_mul(4u64)));
		v71 = v4.wrapping_add((((v57.wrapping_mul(v22) as u64)).wrapping_mul(4u64)));
		v72 = v57.wrapping_mul(v26);
		v76 = v5.wrapping_add((((v72.wrapping_mul(v24) as u64)).wrapping_mul(12u64)));
		v79 = v6.wrapping_add((((v72 as u64)).wrapping_mul(12u64)));
		v81 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v85 = (((v67.wrapping_add((((v81 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v86 = add_r(splat(v85 as u32), v58);
		(v88, v89, v90, v91, v92) = (v1, v86, splat((0i64 as i32) as u32), splat((0i64 as i32) as u32), splat((0i64 as i32) as u32));
		'l12: loop {
			'b17: {
				v93 = any(&v88);
				if v93 {
					v106 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v108 = clt_r(v89, splat(v106 as u32));
					v109 = and_r(v88, v108);
					v110 = any(&v109);
					if v110 {
						v115 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
						v117 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v109, v89), 12);
						v119 = bsl_r(v109, add_r(v90, v117), v90);
						v121 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v109, v89), 12);
						v123 = bsl_r(v109, add_r(v91, v121), v91);
						v125 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v109, v89), 12);
						v127 = bsl_r(v109, add_r(v92, v125), v92);
						if v110 {
							v130 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v109, v130, v119, v123, v127);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v119, v123, v127);
							break 'b17;
						}
					} else {
						(v95, v96, v97) = (v90, v91, v92);
						break 'b17;
					}
				} else {
					(v95, v96, v97) = (v90, v91, v92);
					break 'b17;
				}
			}
			'b22: {
				v99 = cne_r(v95, splat((0i64 as i32) as u32));
				v100 = any(&v99);
				if v100 {
					{ let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words1(v95); let ys = [0; 8]; let b = bits(&v99); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v138 = cne_r(v96, splat((0i64 as i32) as u32));
				v139 = any(&v138);
				if v139 {
					{ let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words1(v96); let ys = [0; 8]; let b = bits(&v138); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v146 = cne_r(v97, splat((0i64 as i32) as u32));
				v147 = any(&v146);
				if v147 {
					{ let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words1(v97); let ys = [0; 8]; let b = bits(&v146); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(64) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `copyContinuationBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3efda532faed8a9f(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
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
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	'b5: {
		v0 = k;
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
			'b21: {
				v82 = clt_r(v58, splat(v23 as u32));
				v83 = and_r(v0, v82);
				v84 = any(&v83);
				if v84 {
					v87 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
					v89 = mul64(cat_w(v87, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
					v90 = add64(splat64(v6 as u64), v89);
					cpy(at(0u64.wrapping_add((v6 as u64)), v87, 2), at(0u64.wrapping_add((v3 as u64)), v87, 2), &v83, 2);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			v96 = clt_r(v58, splat(v67 as u32));
			v97 = and_r(v0, v96);
			v98 = any(&v97);
			if v98 {
				v101 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 1]));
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
		}
	}
}

/// `predictForestKernel`'s region 1 (Split(635, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45c16becce321cd6(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v13: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v644: R<1>;
	let mut v649: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v658: u32;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v678: R<1>;
	let mut v683: R<1>;
	let mut v663: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v694: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v66 = (st.add(320) as *const u32).read_unaligned();
	v105 = (st.add(336) as *const u32).read_unaligned();
	v107 = (st.add(352) as *const R<1>).read_unaligned();
	v108 = (st.add(384) as *const R<1>).read_unaligned();
	v116 = (st.add(416) as *const R<1>).read_unaligned();
	v117 = (st.add(448) as *const R<1>).read_unaligned();
	v118 = (st.add(480) as *const R<1>).read_unaligned();
	v119 = (st.add(512) as *const bool).read_unaligned();
	v125 = (st.add(528) as *const R<1>).read_unaligned();
	v126 = (st.add(560) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v119 {
			v644 = mul_r(splat(2u32 as u32), v116);
			{ let i = words1(v644); stj_u32(v118, v125, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v649 = add_r(v644, splat(1u32 as u32));
			{ let i = words1(v649); stj_u32(v118, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
							v667 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v663.0[r], v641.0[r])));
							v668 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v659.0[r], v667.0[r])));
							v669 = add_r(v663, splat(1u32 as u32));
							v673 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v669.0[r], v641.0[r])));
							v674 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v660.0[r], v673.0[r])));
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
			{ let i = words1(v678); stj_u32(v641, v676, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v683 = add_r(v678, splat(1u32 as u32));
			{ let i = words1(v683); stj_u32(v641, v677, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `predictValuesForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i471ad3d9c8c98461(cx: Cx, k: R<1>) {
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
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v355: R<1>;
	let mut v359: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v375: bool;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v594: u32;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v384: R<2>;
	let mut v386: R<1>;
	let mut v389: R<1>;
	let mut v390: u32;
	let mut v391: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v392: bool;
	let mut v597: u32;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v407: bool;
	let mut v394: R<1>;
	let mut v601: u16;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: u32;
	let mut v605: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v632: R<1>;
	let mut v637: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: f32;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v624: u32;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v571: R<2>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v420: R<1>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v425: u64;
	let mut v427: R<2>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v438: R<1>;
	let mut v442: R<1>;
	let mut v447: R<1>;
	let mut v452: R<1>;
	let mut v457: R<1>;
	let mut v461: R<1>;
	let mut v508: R<1>;
	let mut v463: R<1>;
	let mut v467: R<1>;
	let mut v472: R<1>;
	let mut v477: R<1>;
	let mut v482: R<1>;
	let mut v487: R<1>;
	let mut v492: R<1>;
	let mut v497: R<1>;
	let mut v502: R<1>;
	let mut v506: R<1>;
	let mut v591: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v529: R<2>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v539: R<1>;
	let mut v545: R<1>;
	let mut v548: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v560: u32;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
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
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	'b5: {
		v20 = k;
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
		v111 = bsl_r(v20, { let w0 = words1(v110); let w1 = words1(splat(v109 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v112 = bsl_r(v20, { let w0 = words1(v110); let w1 = words1(splat(v109 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v114 = add_r(splat(v103.wrapping_mul(v109) as u32), v111);
		v116 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v117 = v64.checked_div(v66).unwrap_or(0);
		v118 = bsl_r(v20, { let w0 = words1(v114); let w1 = words1(splat(v117 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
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
	v131 = and_r(v20, v130);
	v132 = bic_r(v20, v131);
	v133 = any(&v132);
	if v133 {
		'b19: {
			v136 = add_r(mul_r(v120, splat(v66 as u32)), v118);
			v137 = (v68 <= 8u32);
			v140 = and_r(v123, ceq_r(v112, splat(0u32 as u32)));
			v141 = and_r(v132, v140);
			v142 = any(&v141);
			if v142 {
				'b20: {
					if ((0u32 < v68)) {
						v159 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(0u64), v120);
						v162 = v159;
						break 'b20;
					} else {
						v162 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v166 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(32u64), v120);
						v169 = v166;
						break 'b28;
					} else {
						v169 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					if ((2u32 < v68)) {
						v173 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(64u64), v120);
						v176 = v173;
						break 'b35;
					} else {
						v176 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					if ((3u32 < v68)) {
						v180 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(96u64), v120);
						v183 = v180;
						break 'b46;
					} else {
						v183 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					if ((4u32 < v68)) {
						v187 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(128u64), v120);
						v190 = v187;
						break 'b58;
					} else {
						v190 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v194 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(160u64), v120);
						v197 = v194;
						break 'b71;
					} else {
						v197 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v201 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(192u64), v120);
						v204 = v201;
						break 'b83;
					} else {
						v204 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v208 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(224u64), v120);
						v211 = v208;
						break 'b89;
					} else {
						v211 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v214 = bsl_r(v141, orr_r(v162, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v217 = bsl_r(v141, orr_r(v176, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v183.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v220 = bsl_r(v141, orr_r(v190, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v197.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v223 = bsl_r(v141, orr_r(v204, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v211.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v137)) {
					'b97: {
						if ((8u32 < v68)) {
							v230 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(256u64), v120);
							v233 = v230;
							break 'b97;
						} else {
							v233 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						if ((9u32 < v68)) {
							v237 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(288u64), v120);
							v240 = v237;
							break 'b100;
						} else {
							v240 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v244 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(320u64), v120);
							v247 = v244;
							break 'b103;
						} else {
							v247 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v251 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(352u64), v120);
							v254 = v251;
							break 'b106;
						} else {
							v254 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v258 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(384u64), v120);
							v261 = v258;
							break 'b109;
						} else {
							v261 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v265 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(416u64), v120);
							v268 = v265;
							break 'b112;
						} else {
							v268 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v272 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(448u64), v120);
							v275 = v272;
							break 'b115;
						} else {
							v275 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v279 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(480u64), v120);
							v282 = v279;
							break 'b118;
						} else {
							v282 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v285 = bsl_r(v141, orr_r(v233, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v240.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v288 = bsl_r(v141, orr_r(v247, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v254.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v291 = bsl_r(v141, orr_r(v261, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v268.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v294 = bsl_r(v141, orr_r(v275, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v282.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					(v148, v149, v150, v151, v152, v153, v154, v155) = (v214, v217, v220, v223, v285, v288, v291, v294);
					break 'b19;
				} else {
					(v148, v149, v150, v151, v152, v153, v154, v155) = (v214, v217, v220, v223, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b19;
				}
			} else {
				(v148, v149, v150, v151, v152, v153, v154, v155) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b27: {
			if ((v72 > 1u32)) {
				v296 = v148;
				v297 = and_r(v111, splat(0xffff));
				v298 = v296;
				v299 = v297;
				v300 = { let v = words1(v298); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v302 = v300;
				v305 = { let v = words1(v149); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v307 = v305;
				v310 = { let v = words1(v150); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v312 = v310;
				v315 = { let v = words1(v151); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v317 = v315;
				if ((!v137)) {
					v335 = { let v = words1(v152); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v337 = v335;
					v340 = { let v = words1(v153); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v342 = v340;
					v345 = { let v = words1(v154); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v347 = v345;
					v350 = { let v = words1(v155); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v352 = v350;
					(v321, v322, v323, v324, v325, v326, v327, v328) = (v302, v307, v312, v317, v337, v342, v347, v352);
					break 'b27;
				} else {
					(v321, v322, v323, v324, v325, v326, v327, v328) = (v302, v307, v312, v317, v152, v153, v154, v155);
					break 'b27;
				}
			} else {
				(v321, v322, v323, v324, v325, v326, v327, v328) = (v148, v149, v150, v151, v152, v153, v154, v155);
				break 'b27;
			}
		}
		'b34: {
			v329 = v123;
			v330 = and_r(v132, v329);
			v331 = any(&v330);
			if v331 {
				v355 = add_r(v118, splat(1u32 as u32));
				v359 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v355.0[r], v330.0[r])));
				v363 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v118.0[r], v330.0[r])));
				v364 = add_r(v363, v112);
				(v370, v371, v372, v373, v374) = (v330, v364, v41, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l33: loop {
					v375 = any(&v370);
					if v375 {
						v378 = clt_r(v371, v359);
						v379 = and_r(v370, v378);
						v380 = any(&v379);
						if v380 {
							v384 = mul64(cat_w(v371, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v386 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v371.0[r], v379.0[r])));
							(v389, v390, v391) = (v379, 0u32, v386);
							'l47: loop {
								'b61: {
									v392 = any(&v389);
									if v392 {
										'b66: {
											v407 = (v390 < v70);
											if v407 {
												v411 = bsl_r(v389, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v391.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v407 { u32::MAX } else { 0 }));
												v414 = v411;
												break 'b66;
											} else {
												v414 = splat(if v407 { u32::MAX } else { 0 });
												break 'b66;
											}
										}
										v415 = v414;
										v416 = and_r(v389, v415);
										v417 = any(&v416);
										if v417 {
											'b84: {
												v420 = mul_r(v391, splat(2u32 as u32));
												v422 = mul64(cat_w(v420, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
												v424 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v416, v420), 8);
												v425 = v27.wrapping_add(8u64);
												v427 = ld_u64((0u64.wrapping_add((v425 as u64))) as *const u8, ix_on(v416, v420), 8);
												v428 = lo::<1, 2>(v424);
												v430 = lo::<1, 2>(shr64(v424, (32u64 as u32) % 64));
												v431 = lo::<1, 2>(v427);
												v433 = lo::<1, 2>(shr64(v427, (32u64 as u32) % 64));
												v434 = and_r(v428, splat(65535u32 as u32));
												v435 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v428.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v137 {
													v438 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v434.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v442 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v438, splat(0u32 as u32)), splat(1))), v321);
													v447 = orr_r(v442, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v438, splat(1u32 as u32)), splat(1))), v322));
													v452 = orr_r(v447, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v438, splat(2u32 as u32)), splat(1))), v323));
													v457 = orr_r(v452, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v438, splat(3u32 as u32)), splat(1))), v324));
													v461 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v457.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v434, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v508 = v461;
													break 'b84;
												} else {
													v463 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v434.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v467 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(0u32 as u32)), splat(1))), v321);
													v472 = orr_r(v467, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(1u32 as u32)), splat(1))), v322));
													v477 = orr_r(v472, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(2u32 as u32)), splat(1))), v323));
													v482 = orr_r(v477, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(3u32 as u32)), splat(1))), v324));
													v487 = orr_r(v482, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(4u32 as u32)), splat(1))), v325));
													v492 = orr_r(v487, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(5u32 as u32)), splat(1))), v326));
													v497 = orr_r(v492, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(6u32 as u32)), splat(1))), v327));
													v502 = orr_r(v497, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(7u32 as u32)), splat(1))), v328));
													v506 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v502.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v434, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v508 = v506;
													break 'b84;
												}
											}
											'b90: {
												v509 = ceq_r(v435, splat(1u32 as u32));
												v510 = clt_r(v508, v430);
												v511 = and_r(v509, splat(1));
												v513 = and_r(v511, and_r(v510, splat(1)));
												v514 = ceq_r(v435, splat(0u32 as u32));
												v515 = ceq_r(v508, v430);
												v516 = and_r(v514, splat(1));
												v520 = cne_r(orr_r(v513, and_r(v516, and_r(v515, splat(1)))), R([vdupq_n_u32(0); 1]));
												v522 = ceq_r(v435, splat(2u32 as u32));
												v523 = and_r(v416, v522);
												v524 = any(&v523);
												if v524 {
													v529 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v430, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v531 = and_r(v508, splat(0xffff));
													v532 = clt_r(v531, splat(512u32 as u32));
													v533 = v532;
													v534 = and_r(v523, v533);
													v539 = lda_u32(add64(v529, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v531.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v534);
													v545 = bsl_r(v523, and_r(v532, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v539.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v531, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v520);
													v548 = v545;
													break 'b90;
												} else {
													v548 = v520;
													break 'b90;
												}
											}
											v550 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v548, splat(1)));
											v551 = and_r(v550, v431);
											v556 = bsl_r(v416, orr_r(v551, and_r(mvn_r(v550), v433)), v391);
											v557 = bic_r(v416, v131);
											v558 = any(&v557);
											if v558 {
												v560 = v390.wrapping_add(1u32);
												(v389, v390, v391) = (v557, v560, v556);
												continue 'l47;
											} else {
												v394 = v556;
												break 'b61;
											}
										} else {
											v394 = v391;
											break 'b61;
										}
									} else {
										v394 = v391;
										break 'b61;
									}
								}
								'b74: {
									v395 = bic_r(v379, v131);
									v397 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v394.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v398 = and_r(v395, v397);
									v399 = f32::from_bits(2143289344u32 as u32);
									v400 = bsl_r(v398, splat(v399.to_bits()), v373);
									v401 = bsl_r(v398, splat(v399.to_bits()), v374);
									v402 = orr_r(v372, v398);
									v403 = bic_r(v395, v402);
									v404 = bic_r(v403, v131);
									v405 = any(&v404);
									if v405 {
										v565 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v394, splat((1i64 as i32) as u32)));
										v567 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v371.0[r], v404.0[r])));
										v571 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v404, v565), 8);
										v574 = ((lo::<1, 2>(v571)));
										v575 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v567.0[r], v574.0[r], v401.0[r])));
										v576 = bsl_r(v404, v575, v401);
										v580 = ((lo::<1, 2>(shr64(v571, (32u64 as u32) % 64))));
										v581 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v567.0[r], v580.0[r], v400.0[r])));
										v582 = bsl_r(v404, v581, v400);
										(v585, v586) = (v582, v576);
										break 'b74;
									} else {
										(v585, v586) = (v400, v401);
										break 'b74;
									}
								}
								v587 = bic_r(v379, v402);
								v588 = bic_r(v587, v131);
								v589 = any(&v588);
								if v589 {
									v591 = add_r(v371, splat(v72 as u32));
									(v370, v371, v372, v373, v374) = (v588, v591, v402, v585, v586);
									continue 'l33;
								} else {
									(v367, v368) = (v586, v585);
									break 'b34;
								}
							}
						} else {
							(v367, v368) = (v374, v373);
							break 'b34;
						}
					} else {
						(v367, v368) = (v374, v373);
						break 'b34;
					}
				}
			} else {
				(v367, v368) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b34;
			}
		}
		if v133 {
			'b50: {
				v594 = v72.wrapping_shr(1u32 as u32);
				if v133 {
					if ((v594 > 0u32)) {
						(v597, v598, v599) = (v594, v367, v368);
						'l55: loop {
							v601 = (v597.wrapping_mul(v109) as u16);
							v602 = v598;
							v603 = v602;
							v604 = (v601 as u32);
							v605 = { let v = words1(v603); let l = words1(splat(v604 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v607 = v605;
							v608 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v598.0[r], v607.0[r])));
							v609 = v599;
							v611 = { let v = words1(v609); let l = words1(splat(v604 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v613 = v611;
							v614 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v599.0[r], v613.0[r])));
							if v133 {
								v624 = v597.wrapping_shr(1u32 as u32);
								if v133 {
									if ((v624 > 0u32)) {
										(v597, v598, v599) = (v624, v608, v614);
										continue 'l55;
									} else {
										(v616, v617) = (v608, v614);
										break 'b50;
									}
								} else {
									(v616, v617) = (v608, v614);
									break 'b50;
								}
							} else {
								(v616, v617) = (v608, v614);
								break 'b50;
							}
						}
					} else {
						(v616, v617) = (v367, v368);
						break 'b50;
					}
				} else {
					(v616, v617) = (v367, v368);
					break 'b50;
				}
			}
			if v142 {
				v632 = mul_r(splat(2u32 as u32), v136);
				{ let i = words1(v632); stj_u32(v141, v616, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v637 = add_r(v632, splat(1u32 as u32));
				{ let i = words1(v637); stj_u32(v141, v617, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

/// `predictForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c4a31df09c5d2d1(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i08ae06d65324e5c7(cx, k, st),
		1 => i5b4224cc0fc4f426(cx, k, st),
		_ => 4294967295,
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(514, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5069d1c8f2e8db27(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v19: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v523: R<1>;
	let mut v528: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v537: u32;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v557: R<1>;
	let mut v562: R<1>;
	let mut v542: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v573: u32;
	v19 = R([vdupq_n_u32(u32::MAX); 1]);
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v73 = (st.add(320) as *const u32).read_unaligned();
	v110 = (st.add(336) as *const u32).read_unaligned();
	v112 = (st.add(352) as *const R<1>).read_unaligned();
	v113 = (st.add(384) as *const R<1>).read_unaligned();
	v121 = (st.add(416) as *const R<1>).read_unaligned();
	v126 = (st.add(448) as *const R<1>).read_unaligned();
	v127 = (st.add(480) as *const R<1>).read_unaligned();
	v128 = (st.add(512) as *const bool).read_unaligned();
	v134 = (st.add(528) as *const R<1>).read_unaligned();
	v135 = (st.add(560) as *const R<1>).read_unaligned();
	if ((v73 == 1u32)) {
		if v128 {
			v523 = mul_r(splat(2u32 as u32), v121);
			{ let i = words1(v523); stj_u32(v127, v134, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v528 = add_r(v523, splat(1u32 as u32));
			{ let i = words1(v528); stj_u32(v127, v135, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
							v546 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v542.0[r], v520.0[r])));
							v547 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v538.0[r], v546.0[r])));
							v548 = add_r(v542, splat(1u32 as u32));
							v552 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v548.0[r], v520.0[r])));
							v553 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v539.0[r], v552.0[r])));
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
			{ let i = words1(v557); stj_u32(v520, v555, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v562 = add_r(v557, splat(1u32 as u32));
			{ let i = words1(v562); stj_u32(v520, v556, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `categoricalBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i512012e23ec71dda(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v11 = (((v2 as u64)) as *const u32).read_unaligned();
		v13 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v6 != 0)) {
			v16 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v20 = (((v6.wrapping_add((((v7 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v16 >= v20)) {
				return;
			} else {
				v25 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v30 = (((v6.wrapping_add((((v7.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v25 >= v30)) {
					return;
				} else {
					v34 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v39 = (((v6.wrapping_add((((v7.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v34 >= v39)) {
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
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v44, splat(v11 as u32));
	v47 = bic_r(v1, v46);
	v48 = any(&v47);
	if v48 {
		v51 = mul64(cat_w(v44, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v53 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(8 * r), v47.0[r])));
		v54 = add64(splat64(v5 as u64), v51);
		v56 = clt_r(v53, splat(v13 as u32));
		v57 = bic_r(v47, v56);
		v58 = bsl_r(v57, splat(v13 as u32), v53);
		v62 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v58.0[r], v47.0[r])));
		{ let v: R<1> = v62; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v47.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `rootWeightsBatchKernel`'s region 1 (Split(156, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55d6da6d24e78a23(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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
	v79 = (st.add(48) as *const u64).read_unaligned();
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

/// `predictForestKernel`'s region 1 (Split(636, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b4224cc0fc4f426(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v646: R<1>;
	let mut v651: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v660: u32;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v680: R<1>;
	let mut v685: R<1>;
	let mut v665: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v696: u32;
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
			v646 = mul_r(splat(2u32 as u32), v116);
			{ let i = words1(v646); stj_u32(v119, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v651 = add_r(v646, splat(1u32 as u32));
			{ let i = words1(v651); stj_u32(v119, v127, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v642 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v643 = and_r(v13, v642);
		v644 = any(&v643);
		if v644 {
			'b11: {
				if v644 {
					if ((0u32 < v66)) {
						(v660, v661, v662) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v665 = mul_r(splat(2u32 as u32), add_r(splat(v660.wrapping_mul(v105) as u32), v107));
							v669 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v665.0[r], v643.0[r])));
							v670 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v661.0[r], v669.0[r])));
							v671 = add_r(v665, splat(1u32 as u32));
							v675 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v671.0[r], v643.0[r])));
							v676 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v662.0[r], v675.0[r])));
							if v644 {
								v696 = v660.wrapping_add(1u32);
								if v644 {
									if ((v696 < v66)) {
										(v660, v661, v662) = (v696, v670, v676);
										continue 'l12;
									} else {
										(v678, v679) = (v670, v676);
										break 'b11;
									}
								} else {
									(v678, v679) = (v670, v676);
									break 'b11;
								}
							} else {
								(v678, v679) = (v670, v676);
								break 'b11;
							}
						}
					} else {
						(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v680 = mul_r(splat(2u32 as u32), v116);
			{ let i = words1(v680); stj_u32(v643, v678, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v685 = add_r(v680, splat(1u32 as u32));
			{ let i = words1(v685); stj_u32(v643, v679, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

