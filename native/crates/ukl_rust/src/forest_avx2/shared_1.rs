//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `updatePartitionNumbersBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i037a98ed93f4d1c0(cx: Cx, k: R<1>) {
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
															v291 = i7c7c91fcf00140ea(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v253, v287, and_r(v289, splat(0xffff)), v186);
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
														v391 = fla((cx.fp as u64).wrapping_add(26368), 16);
														zrob((cx.fp as u64).wrapping_add(26368), &v361, 16);
														{ let i = words1(iota(0)); stj_u32(v361, v186, |j| (((cx.fp as u64).wrapping_add(26368)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v394 = fla((cx.fp as u64).wrapping_add(26372), 16);
														{ let i = words1(iota(0)); stj_u16(v361, v258, |j| (((cx.fp as u64).wrapping_add(26372)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v396 = fla((cx.fp as u64).wrapping_add(26374), 16);
														{ let i = words1(iota(0)); stj_u16(v361, v390, |j| (((cx.fp as u64).wrapping_add(26374)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v398 = fla((cx.fp as u64).wrapping_add(26376), 16);
														zro(at((cx.fp as u64).wrapping_add(26376), iota(0), 16), &v361, 8);
														v400 = mul_r(splat(2u32 as u32), v186);
														v404 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v400.0[r], v361.0[r])));
														{ let i = words1(iota(0)); stj_u32(v361, v404, |j| (((cx.fp as u64).wrapping_add(26376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v406 = fla((cx.fp as u64).wrapping_add(26380), 16);
														v407 = add_r(v400, splat(1u32 as u32));
														v411 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v407.0[r], v361.0[r])));
														{ let i = words1(iota(0)); stj_u32(v361, v411, |j| (((cx.fp as u64).wrapping_add(26380)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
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

/// `predictValuesForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b58fb898c925f6a(cx: Cx, k: R<1>) {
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
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v382: R<1>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v170: R<2>;
	let mut v385: R<1>;
	let mut v389: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v401: bool;
	let mut v179: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v655: u32;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v410: R<2>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v658: u32;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v435: bool;
	let mut v421: R<1>;
	let mut v660: u16;
	let mut v661: R<1>;
	let mut v662: R<2>;
	let mut v664: R<1>;
	let mut v665: R<2>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: u32;
	let mut v671: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v679: R<1>;
	let mut v681: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v686: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v709: R<1>;
	let mut v712: R<2>;
	let mut v713: R<1>;
	let mut v715: R<1>;
	let mut v718: R<2>;
	let mut v719: R<1>;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: f32;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v701: u32;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v617: R<1>;
	let mut v618: R<2>;
	let mut v620: R<1>;
	let mut v625: R<2>;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v629: R<2>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v636: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v448: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v457: R<2>;
	let mut v458: u64;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v484: R<1>;
	let mut v489: R<1>;
	let mut v494: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v505: R<1>;
	let mut v559: R<1>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v516: R<1>;
	let mut v521: R<1>;
	let mut v526: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v537: R<1>;
	let mut v542: R<1>;
	let mut v547: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v557: R<1>;
	let mut v652: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v580: R<2>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v590: R<1>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v232: R<2>;
	let mut v612: u32;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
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
						v159 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(0u64), v23, v24, v25, v26, v120);
						v162 = v159;
						break 'b20;
					} else {
						v162 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v166 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(32u64), v23, v24, v25, v26, v120);
						v169 = v166;
						break 'b28;
					} else {
						v169 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					v170 = fla((cx.fp as u64).wrapping_add(20224), 4);
					if ((2u32 < v68)) {
						v174 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(64u64), v23, v24, v25, v26, v120);
						v177 = v174;
						break 'b35;
					} else {
						v177 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<1> = v177; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v141.0[r], v.0[r], o)); } }
					v179 = fla((cx.fp as u64).wrapping_add(20480), 4);
					if ((3u32 < v68)) {
						v183 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(96u64), v23, v24, v25, v26, v120);
						v186 = v183;
						break 'b46;
					} else {
						v186 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<1> = v186; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v141.0[r], v.0[r], o)); } }
					if ((4u32 < v68)) {
						v191 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(128u64), v23, v24, v25, v26, v120);
						v194 = v191;
						break 'b58;
					} else {
						v194 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v198 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(160u64), v23, v24, v25, v26, v120);
						v201 = v198;
						break 'b71;
					} else {
						v201 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v205 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(192u64), v23, v24, v25, v26, v120);
						v208 = v205;
						break 'b83;
					} else {
						v208 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v212 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(224u64), v23, v24, v25, v26, v120);
						v215 = v212;
						break 'b89;
					} else {
						v215 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v218 = bsl_r(v141, orr_r(v162, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v219 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(8 * r))));
				v220 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(8 * r))));
				v223 = bsl_r(v141, orr_r(v219, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v220.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v226 = bsl_r(v141, orr_r(v194, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v201.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v229 = bsl_r(v141, orr_r(v208, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v215.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v137)) {
					'b97: {
						v232 = fla((cx.fp as u64).wrapping_add(21760), 4);
						if ((8u32 < v68)) {
							v237 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(256u64), v23, v24, v25, v26, v120);
							v240 = v237;
							break 'b97;
						} else {
							v240 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						{ let p = ((cx.fp as u64).wrapping_add(21760)) as *mut u32; let v: R<1> = v240; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v141.0[r], v.0[r], o)); } }
						if ((9u32 < v68)) {
							v245 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(288u64), v23, v24, v25, v26, v120);
							v248 = v245;
							break 'b100;
						} else {
							v248 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v252 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(320u64), v23, v24, v25, v26, v120);
							v255 = v252;
							break 'b103;
						} else {
							v255 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v259 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(352u64), v23, v24, v25, v26, v120);
							v262 = v259;
							break 'b106;
						} else {
							v262 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v266 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(384u64), v23, v24, v25, v26, v120);
							v269 = v266;
							break 'b109;
						} else {
							v269 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v273 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(416u64), v23, v24, v25, v26, v120);
							v276 = v273;
							break 'b112;
						} else {
							v276 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v280 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(448u64), v23, v24, v25, v26, v120);
							v283 = v280;
							break 'b115;
						} else {
							v283 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v287 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v141, v22.wrapping_add(480u64), v23, v24, v25, v26, v120);
							v290 = v287;
							break 'b118;
						} else {
							v290 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v291 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(8 * r))));
					v294 = bsl_r(v141, orr_r(v291, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v248.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v297 = bsl_r(v141, orr_r(v255, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v300 = bsl_r(v141, orr_r(v269, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v276.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v303 = bsl_r(v141, orr_r(v283, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v290.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					(v148, v149, v150, v151, v152, v153, v154, v155) = (v218, v223, v226, v229, v294, v297, v300, v303);
					break 'b19;
				} else {
					(v148, v149, v150, v151, v152, v153, v154, v155) = (v218, v223, v226, v229, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b19;
				}
			} else {
				(v148, v149, v150, v151, v152, v153, v154, v155) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b27: {
			if ((v72 > 1u32)) {
				v305 = v148;
				v306 = and_r(v111, splat(0xffff));
				v307 = fla((cx.fp as u64).wrapping_add(25600), 4);
				{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v305; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
				v309 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
				v310 = v309;
				v311 = v306;
				v312 = { let v = words1(v310); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v314 = v312;
				{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v149; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
				v317 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
				v319 = { let v = words1(v317); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v321 = v319;
				{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v150; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
				v324 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
				v326 = { let v = words1(v324); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v328 = v326;
				{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v151; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
				v331 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
				v333 = { let v = words1(v331); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v335 = v333;
				if ((!v137)) {
					{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v152; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
					v357 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
					v359 = { let v = words1(v357); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v361 = v359;
					{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v153; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
					v364 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
					v366 = { let v = words1(v364); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v368 = v366;
					{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v154; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
					v371 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
					v373 = { let v = words1(v371); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v375 = v373;
					{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v155; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
					v378 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
					v380 = { let v = words1(v378); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v382 = v380;
					(v339, v340, v341, v342, v343, v344, v345, v346) = (v314, v321, v328, v335, v361, v368, v375, v382);
					break 'b27;
				} else {
					(v339, v340, v341, v342, v343, v344, v345, v346) = (v314, v321, v328, v335, v152, v153, v154, v155);
					break 'b27;
				}
			} else {
				(v339, v340, v341, v342, v343, v344, v345, v346) = (v148, v149, v150, v151, v152, v153, v154, v155);
				break 'b27;
			}
		}
		'b34: {
			v347 = fla((cx.fp as u64).wrapping_add(20224), 4);
			{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
			v349 = fla((cx.fp as u64).wrapping_add(20480), 4);
			{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
			v351 = v123;
			v352 = and_r(v132, v351);
			v353 = any(&v352);
			if v353 {
				v385 = add_r(v118, splat(1u32 as u32));
				v389 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v385.0[r], v352.0[r])));
				v393 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v118.0[r], v352.0[r])));
				v394 = add_r(v393, v112);
				(v398, v399, v400) = (v352, v394, v41);
				'l33: loop {
					v401 = any(&v398);
					if v401 {
						v404 = clt_r(v399, v389);
						v405 = and_r(v398, v404);
						v406 = any(&v405);
						if v406 {
							v410 = mul64(cat_w(v399, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v412 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v399.0[r], v405.0[r])));
							v413 = v412;
							(v416, v417, v418) = (v405, 0u32, v413);
							'l47: loop {
								'b61: {
									v419 = any(&v416);
									if v419 {
										'b66: {
											v435 = (v417 < v70);
											if v435 {
												v440 = bsl_r(v416, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v418.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v435 { u32::MAX } else { 0 }));
												v443 = v440;
												break 'b66;
											} else {
												v443 = splat(if v435 { u32::MAX } else { 0 });
												break 'b66;
											}
										}
										v444 = v443;
										v445 = and_r(v416, v444);
										v446 = any(&v445);
										if v446 {
											'b84: {
												v448 = fla((cx.fp as u64).wrapping_add(21760), 4);
												{ let p = ((cx.fp as u64).wrapping_add(21760)) as *mut u32; let v: R<1> = v418; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v445.0[r], v.0[r], o)); } }
												v452 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(8 * r))));
												v453 = mul_r(v452, splat(2u32 as u32));
												v457 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v445, v453), 8);
												v458 = v27.wrapping_add(8u64);
												v459 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(8 * r))));
												v460 = mul_r(v459, splat(2u32 as u32));
												v464 = ld_u64((0u64.wrapping_add((v458 as u64))) as *const u8, ix_on(v445, v460), 8);
												v465 = lo::<1, 2>(v457);
												v467 = lo::<1, 2>(shr64(v457, (32u64 as u32) % 64));
												v468 = lo::<1, 2>(v464);
												v470 = lo::<1, 2>(shr64(v464, (32u64 as u32) % 64));
												v471 = and_r(v465, splat(65535u32 as u32));
												v472 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v465.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v137 {
													v475 = fla((cx.fp as u64).wrapping_add(25600), 4);
													{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v471; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v445.0[r], v.0[r], o)); } }
													v477 = fla((cx.fp as u64).wrapping_add(26624), 4);
													{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<1> = v342; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v445.0[r], v.0[r], o)); } }
													v479 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
													v480 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v479.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v484 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v480, splat(0u32 as u32)), splat(1))), v339);
													v489 = orr_r(v484, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v480, splat(1u32 as u32)), splat(1))), v340));
													v494 = orr_r(v489, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v480, splat(2u32 as u32)), splat(1))), v341));
													v497 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v480, splat(3u32 as u32)), splat(1)));
													v498 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(8 * r))));
													v500 = orr_r(v494, and_r(v497, v498));
													v501 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
													v505 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v500.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v501, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v559 = v505;
													break 'b84;
												} else {
													v507 = fla((cx.fp as u64).wrapping_add(25600), 4);
													{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v471; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v445.0[r], v.0[r], o)); } }
													v509 = fla((cx.fp as u64).wrapping_add(26624), 4);
													{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<1> = v342; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v445.0[r], v.0[r], o)); } }
													v511 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
													v512 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v511.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v516 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(0u32 as u32)), splat(1))), v339);
													v521 = orr_r(v516, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(1u32 as u32)), splat(1))), v340));
													v526 = orr_r(v521, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(2u32 as u32)), splat(1))), v341));
													v529 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(3u32 as u32)), splat(1)));
													v530 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(8 * r))));
													v532 = orr_r(v526, and_r(v529, v530));
													v537 = orr_r(v532, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(4u32 as u32)), splat(1))), v343));
													v542 = orr_r(v537, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(5u32 as u32)), splat(1))), v344));
													v547 = orr_r(v542, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(6u32 as u32)), splat(1))), v345));
													v552 = orr_r(v547, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(7u32 as u32)), splat(1))), v346));
													v553 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
													v557 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v552.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v553, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v559 = v557;
													break 'b84;
												}
											}
											'b90: {
												v560 = ceq_r(v472, splat(1u32 as u32));
												v561 = clt_r(v559, v467);
												v562 = and_r(v560, splat(1));
												v564 = and_r(v562, and_r(v561, splat(1)));
												v565 = ceq_r(v472, splat(0u32 as u32));
												v566 = ceq_r(v559, v467);
												v567 = and_r(v565, splat(1));
												v571 = cne_r(orr_r(v564, and_r(v567, and_r(v566, splat(1)))), R([vdupq_n_u32(0); 1]));
												v573 = ceq_r(v472, splat(2u32 as u32));
												v574 = and_r(v445, v573);
												v575 = any(&v574);
												if v575 {
													v580 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v467, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v582 = and_r(v559, splat(0xffff));
													v583 = clt_r(v582, splat(512u32 as u32));
													v584 = v583;
													v585 = and_r(v574, v584);
													v590 = lda_u32(add64(v580, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v582.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v585);
													v596 = bsl_r(v574, and_r(v583, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v590.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v582, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v571);
													v599 = v596;
													break 'b90;
												} else {
													v599 = v571;
													break 'b90;
												}
											}
											v601 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v599, splat(1)));
											v602 = and_r(v601, v468);
											v608 = bsl_r(v445, orr_r(v602, and_r(mvn_r(v601), v470)), v418);
											v609 = bic_r(v445, v131);
											v610 = any(&v609);
											if v610 {
												v612 = v417.wrapping_add(1u32);
												(v416, v417, v418) = (v609, v612, v608);
												continue 'l47;
											} else {
												v421 = v608;
												break 'b61;
											}
										} else {
											v421 = v418;
											break 'b61;
										}
									} else {
										v421 = v418;
										break 'b61;
									}
								}
								'b74: {
									v422 = bic_r(v405, v131);
									v423 = v421;
									v425 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v423.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v426 = and_r(v422, v425);
									v427 = f32::from_bits(2143289344u32 as u32);
									{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<1> = splat(v427.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v426.0[r], v.0[r], o)); } }
									{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<1> = splat(v427.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v426.0[r], v.0[r], o)); } }
									v430 = orr_r(v400, v426);
									v431 = bic_r(v422, v430);
									v432 = bic_r(v431, v131);
									v433 = any(&v432);
									if v433 {
										v617 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v423, splat((1i64 as i32) as u32)));
										v618 = fla((cx.fp as u64).wrapping_add(21760), 4);
										v620 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v399.0[r], v432.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(21760)) as *mut u32; let v: R<1> = v620; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v432.0[r], v.0[r], o)); } }
										v625 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v432, v617), 8);
										v626 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(8 * r))));
										v628 = (lo::<1, 2>(v625));
										v629 = fla((cx.fp as u64).wrapping_add(25600), 4);
										{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v628; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v432.0[r], v.0[r], o)); } }
										v631 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
										v632 = v631;
										v633 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(8 * r))));
										v634 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v626.0[r], v632.0[r], v633.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<1> = v634; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v432.0[r], v.0[r], o)); } }
										v636 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(8 * r))));
										{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = ((lo::<1, 2>(shr64(v625, (32u64 as u32) % 64)))); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v432.0[r], v.0[r], o)); } }
										v641 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
										v642 = v641;
										v643 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(8 * r))));
										v644 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v636.0[r], v642.0[r], v643.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<1> = v644; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v432.0[r], v.0[r], o)); } }
										break 'b74;
									} else {
										break 'b74;
									}
								}
								v648 = bic_r(v405, v430);
								v649 = bic_r(v648, v131);
								v650 = any(&v649);
								if v650 {
									v652 = add_r(v399, splat(v72 as u32));
									(v398, v399, v400) = (v649, v652, v430);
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
		if v133 {
			'b50: {
				v655 = v72.wrapping_shr(1u32 as u32);
				if v133 {
					if ((v655 > 0u32)) {
						v658 = v655;
						'l55: loop {
							v660 = (v658.wrapping_mul(v109) as u16);
							v661 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(8 * r))));
							v662 = fla((cx.fp as u64).wrapping_add(25600), 4);
							{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v661; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v664 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
							v665 = fla((cx.fp as u64).wrapping_add(26624), 4);
							{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<1> = v664; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v667 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(8 * r))));
							v668 = v667;
							v669 = v668;
							v670 = (v660 as u32);
							v671 = { let v = words1(v669); let l = words1(splat(v670 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<1> = v671; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v674 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(8 * r))));
							v675 = v674;
							v676 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v676.0[r], v675.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v679 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v679; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v681 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<1> = v681; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v683 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(8 * r))));
							v684 = v683;
							v686 = { let v = words1(v684); let l = words1(splat(v670 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<1> = v686; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							v689 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(8 * r))));
							v690 = v689;
							v691 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v691.0[r], v690.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v132.0[r], v.0[r], o)); } }
							if v133 {
								v701 = v658.wrapping_shr(1u32 as u32);
								if v133 {
									if ((v701 > 0u32)) {
										v658 = v701;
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
			if v142 {
				v709 = mul_r(splat(2u32 as u32), v136);
				v712 = add64(splat64(v33 as u64), mul64(cat_w(v709, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v713 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(8 * r))));
				{ let i = words1(v709); stj_u32(v141, v713, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v715 = add_r(v709, splat(1u32 as u32));
				v718 = add64(splat64(v33 as u64), mul64(cat_w(v715, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v719 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(8 * r))));
				{ let i = words1(v715); stj_u32(v141, v719, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

