//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `updatePartitionNumbersBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i6bf3be949b965a80(cx: Cx, k: R<2>) {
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
	let mut v79: R<2>;
	let mut v69: u32;
	let mut v74: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v88: u32;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: R<2>;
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
	let mut v149: R<2>;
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
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v200: bool;
	let mut v205: R<2>;
	let mut v229: R<2>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: u16;
	let mut v233: i32;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v258: R<2>;
	let mut v441: u64;
	let mut v445: R<2>;
	let mut v273: R<4>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v280: R<4>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v287: R<4>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v322: R<2>;
	let mut v326: R<4>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v335: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: u32;
	let mut v359: u32;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: u32;
	let mut v363: u32;
	let mut v365: u32;
	let mut v349: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v421: u32;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<4>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v398: R<4>;
	let mut v400: R<2>;
	let mut v404: R<2>;
	let mut v406: R<4>;
	let mut v407: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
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
				v149 = { let v = words2(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-3))))); let l = words2(splat(0u32 as u32)); let b = bits(&v2); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v150 = v90.checked_div(8u32).unwrap_or(0);
				v152 = v44.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v153 = (words2(v149)[first(&v2) & 7] as u32);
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
												v193 = add64(splat64(v122 as u64), mul64(cat_w(v186, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64)));
												v194 = ld_i16(base_on(&v189, 0u64.wrapping_add((v122 as u64))), ix_on(v189, v186), 2);
												v197 = and_r(bsl_r(v190, splat(0u32 as u32), v194), splat(0xffff));
												if v158 {
													v205 = v197;
													v229 = v205;
													break 'b44;
												} else {
													v207 = mul_r(splat(2u32 as u32), v186);
													v211 = ld_u32(base_on(&v189, 0u64.wrapping_add((v147 as u64))), ix_on(v189, v207), 4);
													v213 = and_r(v187, ({ let w0 = words2(v211); let w1 = words2(splat(f32::from_bits(0u32).to_bits())); regs2(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
													v214 = v213;
													v215 = and_r(v2, v214);
													v216 = add_r(v207, splat(1u32 as u32));
													v220 = ld_u32(base_on(&v215, 0u64.wrapping_add((v147 as u64))), ix_on(v215, v216), 4);
													v223 = and_r(v213, ({ let w0 = words2(v220); let w1 = words2(splat(f32::from_bits(0u32).to_bits())); regs2(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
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
													v242 = add64(splat64(v142 as u64), mul64(cat_w(v230, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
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
															v273 = add64(splat64(v140 as u64), mul64(cat_w(v254, R([vdupq_n_u32(0); 2])), splat64(40u64 as u64)));
															v275 = ld_i16((0u64.wrapping_add((v140 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v253, v254), 40);
															v277 = ld_i16((0u64.wrapping_add((v140 as u64)).wrapping_add(6u64)) as *const u8, ix_on(v253, v254), 40);
															v278 = and_r(v277, splat(0xffff));
															v280 = mul64(sx64(v275), splat64(4u64 as u64));
															v282 = lda_u32(add64(splat64(v17 as u64), v280), v253);
															v284 = lda_u32(add64(splat64(v15 as u64), v280), v253);
															v287 = add64(splat64(v14 as u64), mul64(cat_w(v284, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v289 = lda_u32(add64(splat64(v16 as u64), v280), v253);
															v291 = { let c0: R<2> = and_r(v289, splat(0xffff)); i10cd3d73d290fcb0(cx, fp.wrapping_add(31232), v253[0], v253[1], v287[0], v287[1], v287[2], v287[3], c0[0], c0[1], v186[0], v186[1]) };
															v293 = ceq_r(v282, splat(1u32 as u32));
															v294 = bic_r(v253, v293);
															v295 = v291;
															v296 = v278;
															v298 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v295.0[r]), vreinterpretq_s32_u32(v296.0[r])))), splat(1));
															v299 = any(&v294);
															if v299 {
																'b61: {
																	v303 = ceq_r(v282, splat(2u32 as u32));
																	v304 = and_r(v294, v303);
																	v305 = bic_r(v294, v303);
																	v306 = any(&v304);
																	if v306 {
																		v322 = ld_u32((0u64.wrapping_add((v140 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v304, v254), 40);
																		v326 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v322, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																		v327 = v291;
																		v328 = clt_r(v327, splat(512u32 as u32));
																		v329 = v328;
																		v330 = and_r(v304, v329);
																		v335 = lda_u32(add64(v326, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v327.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v330);
																		v342 = and_r(ceq_r(and_r(v328, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v335.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v327, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 2])), splat(1));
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
														v312 = cne_r(and_r(v309, splat(0xffff)), R([vdupq_n_u32(0); 2]));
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
													{ let i = words2(v186); stj_u16(v268, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v258.0[r])))))), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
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
															v374 = { let b = bits(&v370); let x = (v365 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v128 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															v375 = bsl_r(v370, v374, splat(0u32 as u32));
															v378 = v375;
															break 'b67;
														} else {
															v378 = splat(0u32 as u32);
															break 'b67;
														}
													}
													v379 = { let v = words2(v378); let l = words2(splat(0u32 as u32)); let b = bits(&v2); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
													v383 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v362 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v185.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
													v384 = and_r(v383, splat(0xffff));
													v385 = any(&v361);
													if v385 {
														v389 = ld_u8((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v361, v258), 1);
														v390 = v389;
														v391 = fla((fp as u64).wrapping_add(26368), 16);
														zrob((fp as u64).wrapping_add(26368), &v361, 16);
														{ let i = words2(iota(0)); stj_u32(v361, v186, |j| (((fp as u64).wrapping_add(26368)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v394 = fla((fp as u64).wrapping_add(26372), 16);
														{ let i = words2(iota(0)); stj_u16(v361, v258, |j| (((fp as u64).wrapping_add(26372)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v396 = fla((fp as u64).wrapping_add(26374), 16);
														{ let i = words2(iota(0)); stj_u16(v361, v390, |j| (((fp as u64).wrapping_add(26374)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v398 = fla((fp as u64).wrapping_add(26376), 16);
														zro(at((fp as u64).wrapping_add(26376), iota(0), 16), &v361, 8);
														v400 = mul_r(splat(2u32 as u32), v186);
														v404 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v361, v400), 4);
														{ let i = words2(iota(0)); stj_u32(v361, v404, |j| (((fp as u64).wrapping_add(26376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v406 = fla((fp as u64).wrapping_add(26380), 16);
														v407 = add_r(v400, splat(1u32 as u32));
														v411 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v361, v407), 4);
														{ let i = words2(iota(0)); stj_u32(v361, v411, |j| (((fp as u64).wrapping_add(26380)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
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
									{ let b = bits(&v435); let xs = words2(splat(((!1u32.wrapping_shl(((v156 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v441 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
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

/// `emitFlatTreesBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i6c37bdba508267b6(cx: Cx, k: R<2>) {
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
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v80: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u32;
	let mut v107: u64;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: i32;
	let mut v123: f32;
	let mut v124: u64;
	let mut v125: i32;
	let mut v127: f32;
	let mut v128: f32;
	let mut v129: u32;
	let mut v133: u64;
	let mut v136: u32;
	let mut v141: u64;
	let mut v144: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: u32;
	let mut v173: i32;
	let mut v174: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v179: u32;
	let mut v181: u8;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u8;
	let mut v185: u32;
	let mut v191: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v197: i16;
	let mut v201: u32;
	let mut v203: u16;
	let mut v206: u8;
	let mut v209: u8;
	let mut v210: u64;
	let mut v211: i16;
	let mut v212: u32;
	let mut v225: u32;
	let mut v226: u32;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u64;
	let mut v231: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v468: u64;
	let mut v469: u64;
	let mut v471: u64;
	let mut v474: u32;
	let mut v476: u64;
	let mut v478: u64;
	let mut v480: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: i32;
	let mut v222: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v247: u64;
	let mut v251: u64;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v260: u64;
	let mut v262: u64;
	let mut v264: u32;
	let mut v267: u64;
	let mut v269: u64;
	let mut v270: u32;
	let mut v484: u64;
	let mut v485: i16;
	let mut v502: u8;
	let mut v503: u32;
	let mut v223: bool;
	let mut v274: u32;
	let mut v278: u64;
	let mut v279: u32;
	let mut v280: u32;
	let mut v285: u32;
	let mut v287: bool;
	let mut v289: u32;
	let mut v304: i32;
	let mut v318: i32;
	let mut v306: u64;
	let mut v308: u64;
	let mut v311: u32;
	let mut v314: u8;
	let mut v490: u64;
	let mut v493: u64;
	let mut v495: i16;
	let mut v496: u32;
	let mut v497: u64;
	let mut v498: u32;
	let mut v293: u32;
	let mut v320: u64;
	let mut v322: u64;
	let mut v324: u32;
	let mut v327: u32;
	let mut v331: u64;
	let mut v332: i32;
	let mut v335: u32;
	let mut v339: u64;
	let mut v340: i32;
	let mut v506: u32;
	let mut v507: i16;
	let mut v509: u32;
	let mut v512: u64;
	let mut v513: u64;
	let mut v515: u64;
	let mut v516: u32;
	let mut v561: u64;
	let mut v562: u64;
	let mut v567: u64;
	let mut v572: u32;
	let mut v574: u32;
	let mut v575: u32;
	let mut v576: u32;
	let mut v577: u64;
	let mut v578: u64;
	let mut v579: i32;
	let mut v583: u64;
	let mut v584: u64;
	let mut v585: i32;
	let mut v589: f32;
	let mut v590: f32;
	let mut v591: f32;
	let mut v592: u32;
	let mut v595: u64;
	let mut v596: f32;
	let mut v602: u64;
	let mut v603: f32;
	let mut v609: u64;
	let mut v298: u32;
	let mut v343: i16;
	let mut v360: bool;
	let mut v361: u32;
	let mut v540: bool;
	let mut v521: u64;
	let mut v522: i16;
	let mut v348: u64;
	let mut v351: u64;
	let mut v353: i16;
	let mut v354: u32;
	let mut v355: u64;
	let mut v356: u32;
	let mut v541: u8;
	let mut v527: u64;
	let mut v528: i16;
	let mut v363: u32;
	let mut v364: i16;
	let mut v366: u32;
	let mut v369: u64;
	let mut v370: u64;
	let mut v372: u64;
	let mut v373: u32;
	let mut v420: u64;
	let mut v421: u64;
	let mut v426: u64;
	let mut v431: u32;
	let mut v433: u32;
	let mut v434: u32;
	let mut v435: u32;
	let mut v436: u64;
	let mut v437: i32;
	let mut v439: f32;
	let mut v440: u64;
	let mut v441: i32;
	let mut v443: f32;
	let mut v444: f32;
	let mut v445: u32;
	let mut v448: u64;
	let mut v454: u64;
	let mut v457: u32;
	let mut v461: u64;
	let mut v533: u64;
	let mut v534: i32;
	let mut v535: u64;
	let mut v536: i32;
	let mut v378: u64;
	let mut v379: i16;
	let mut v544: u64;
	let mut v545: i32;
	let mut v546: u64;
	let mut v547: i32;
	let mut v384: u64;
	let mut v385: i16;
	let mut v552: u64;
	let mut v553: i32;
	let mut v554: u64;
	let mut v555: i32;
	let mut v390: bool;
	let mut v392: u64;
	let mut v393: i32;
	let mut v394: u64;
	let mut v395: i32;
	let mut v402: u64;
	let mut v403: i32;
	let mut v404: u64;
	let mut v405: i32;
	let mut v411: u64;
	let mut v412: i32;
	let mut v413: u64;
	let mut v414: i32;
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
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v26 = (cx.tg as u64).wrapping_add(0);
		v27 = (cx.tg as u64).wrapping_add(128);
		v28 = (cx.tg as u64).wrapping_add(256);
		v29 = (cx.tg as u64).wrapping_add(288);
		v44 = false;
		v45 = (((v7 as u64)) as *const u32).read_unaligned();
		v47 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
			v52 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v56 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v52 >= v56)) {
				return;
			} else {
				v61 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v66 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v61 >= v66)) {
					return;
				} else {
					v70 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v75 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v70 >= v75)) {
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
	v80 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v80 >= v45)) {
		return;
	} else {
		v84 = (fp as u64).wrapping_add(14080);
		v85 = (v80 as u64);
		v87 = v15.wrapping_add(v85.wrapping_mul(32u64));
		core::ptr::copy((v87 as u64) as *const u8, (v84 as u64) as *mut u8, 32);
		v89 = (fp as u64).wrapping_add(14108);
		v90 = (((v89 as u64)) as *const u32).read_unaligned();
		if ((((v90 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v99 = v15.wrapping_add((((v80.checked_div(v47).unwrap_or(0).wrapping_mul(v47) as u64)).wrapping_mul(32u64)));
			v100 = (((v99 as u64)) as *const u32).read_unaligned();
			v102 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v84 as u64)) as *const u32).read_unaligned();
			v106 = v105.wrapping_sub(v100);
			v107 = (fp as u64).wrapping_add(14088);
			v108 = (((v107 as u64)) as *const u32).read_unaligned();
			v109 = v108.wrapping_sub(v102);
			v110 = (fp as u64).wrapping_add(14096);
			v111 = (((v110 as u64)) as *const u32).read_unaligned();
			v112 = v111.wrapping_sub(v104);
			v113 = (fp as u64).wrapping_add(14084);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			if ((v114 == 0u32)) {
				v117 = (fp as u64).wrapping_add(17152);
				v119 = v10.wrapping_add(v85.wrapping_mul(12u64));
				core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 12);
				v121 = (((v117 as u64)) as *const i32).read_unaligned();
				v123 = (((v121 as f32)) * f32::from_bits(813694976u32));
				v124 = (fp as u64).wrapping_add(17156);
				v125 = (((v124 as u64)) as *const i32).read_unaligned();
				v127 = (((v125 as f32)) * f32::from_bits(813694976u32));
				v128 = (v123 + v127);
				v129 = (((v107 as u64)) as *const u32).read_unaligned();
				v133 = v17.wrapping_add((((v129.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v133 as u64)) as *mut f32).write_unaligned(((v123 / v128)));
				v136 = (((v107 as u64)) as *const u32).read_unaligned();
				v141 = v17.wrapping_add((((v136.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v141 as u64)) as *mut f32).write_unaligned(((v127 / v128)));
				v144 = v87.wrapping_add(24u64);
				(((v144 as u64)) as *mut i32).write_unaligned(((((v109 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v150 = (fp as u64).wrapping_add(17152);
				v152 = v9.wrapping_add(v85.wrapping_mul(28u64));
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 28);
				v157 = v11.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(8u64)));
				v158 = (((v150 as u64)) as *const u32).read_unaligned();
				v159 = v26.wrapping_add(0u64);
				v161 = (((v157.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v159 as u64)) as *mut u32).write_unaligned(v161);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v170, v171, v172, v173, v174) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b28: {
						v175 = v170.wrapping_sub(1u32);
						v176 = (v175 as u64);
						v177 = v176.wrapping_mul(4u64);
						v179 = (((v26.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
						v181 = (((v28.wrapping_add(v176) as u64)) as *const u8).read_unaligned();
						v182 = (v181 as u32);
						v183 = v29.wrapping_add(v176);
						v184 = (((v183 as u64)) as *const u8).read_unaligned();
						v185 = (v184 as u32);
						if ((v185 == 0u32)) {
							'b25: {
								v191 = (fp as u64).wrapping_add(20992);
								v192 = (v179 as u64);
								v194 = v12.wrapping_add(v192.wrapping_mul(40u64));
								core::ptr::copy((v194 as u64) as *const u8, (v191 as u64) as *mut u8, 40);
								v196 = (fp as u64).wrapping_add(20996);
								v197 = (((v196 as u64)) as *const i16).read_unaligned();
								v201 = (((v8.wrapping_add((((v197 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v203 = (((v201 & 65535u32)) as u16);
								v206 = (((v201.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v209 = (((v201.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v210 = (fp as u64).wrapping_add(20998);
								v211 = (((v210 as u64)) as *const i16).read_unaligned();
								v212 = (v211 as u32);
								if ((((v209 as u32)) == 2u32)) {
									'b30: {
										v225 = v112.wrapping_add(v171);
										v226 = (((v110 as u64)) as *const u32).read_unaligned();
										v228 = v226.wrapping_add(v171).wrapping_mul(16u32);
										v229 = (fp as u64).wrapping_add(23808);
										v230 = (fp as u64).wrapping_add(21028);
										v231 = (((v230 as u64)) as *const u32).read_unaligned();
										(((v229 as u64)) as *mut u32).write_unaligned(v231.wrapping_mul(16u32));
										v234 = (fp as u64).wrapping_add(24064);
										(((v234 as u64)) as *mut u32).write_unaligned(0u32);
										v236 = (((v234 as u64)) as *const u32).read_unaligned();
										if ((v236 < 16u32)) {
											'l29: loop {
												v274 = (((v234 as u64)) as *const u32).read_unaligned();
												v278 = v18.wrapping_add((((v228.wrapping_add(v274) as u64)).wrapping_mul(4u64)));
												v279 = (((v229 as u64)) as *const u32).read_unaligned();
												v280 = (((v234 as u64)) as *const u32).read_unaligned();
												v285 = (((v13.wrapping_add((((v279.wrapping_add(v280) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												(((v278 as u64)) as *mut u32).write_unaligned(v285);
												v287 = any(&v6);
												if v287 {
													v293 = (((v234 as u64)) as *const u32).read_unaligned();
													(((v234 as u64)) as *mut u32).write_unaligned(v293.wrapping_add(1u32));
													if v287 {
														v298 = (((v234 as u64)) as *const u32).read_unaligned();
														if ((v298 < 16u32)) {
															continue 'l29;
														} else {
															break 'b30;
														}
													} else {
														break 'b30;
													}
												} else {
													break 'b30;
												}
											}
										} else {
											break 'b30;
										}
									}
									v289 = v171.wrapping_add(1u32);
									(v240, v241) = (v225, v289);
									break 'b25;
								} else {
									(v240, v241) = (v212, v171);
									break 'b25;
								}
							}
							'b40: {
								v242 = v172.wrapping_add(1u32);
								v243 = (fp as u64).wrapping_add(23808);
								v244 = (((v84 as u64)) as *const u32).read_unaligned();
								(((v243 as u64)) as *mut u32).write_unaligned(v244.wrapping_add(v172));
								v247 = (fp as u64).wrapping_add(24064);
								(((v247 as u64)) as *mut i32).write_unaligned(((v106.wrapping_add(v172) as i32)));
								v251 = (fp as u64).wrapping_add(24320);
								core::ptr::write_bytes((v251 as u64) as *mut u8, 0, 16);
								(((v251 as u64)) as *mut u16).write_unaligned(v203);
								v254 = (fp as u64).wrapping_add(24322);
								(((v254 as u64)) as *mut u8).write_unaligned(v206);
								v256 = (fp as u64).wrapping_add(24323);
								(((v256 as u64)) as *mut u8).write_unaligned(v209);
								v258 = (fp as u64).wrapping_add(24324);
								(((v258 as u64)) as *mut u32).write_unaligned(v240);
								v260 = (fp as u64).wrapping_add(24328);
								(((v260 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v262 = (fp as u64).wrapping_add(24332);
								(((v262 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v264 = (((v243 as u64)) as *const u32).read_unaligned();
								v267 = v16.wrapping_add((((v264 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v251 as u64) as *const u8, (v267 as u64) as *mut u8, 16);
								v269 = v27.wrapping_add(v177);
								v270 = (((v243 as u64)) as *const u32).read_unaligned();
								(((v269 as u64)) as *mut u32).write_unaligned(v270);
								if ((v170 == 1u32)) {
									v304 = (((v247 as u64)) as *const i32).read_unaligned();
									v318 = v304;
									break 'b40;
								} else {
									v306 = (fp as u64).wrapping_add(24832);
									v308 = (v175.wrapping_sub(1u32) as u64);
									v311 = (((v27.wrapping_add(v308.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									(((v306 as u64)) as *mut u32).write_unaligned(v311);
									v314 = (((v29.wrapping_add(v308) as u64)) as *const u8).read_unaligned();
									if ((((v314 as u32)) == 1u32)) {
										v327 = (((v306 as u64)) as *const u32).read_unaligned();
										v331 = v16.wrapping_add((((v327 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										v332 = (((v247 as u64)) as *const i32).read_unaligned();
										(((v331 as u64)) as *mut i32).write_unaligned(v332);
										v318 = v173;
										break 'b40;
									} else {
										v335 = (((v306 as u64)) as *const u32).read_unaligned();
										v339 = v16.wrapping_add((((v335 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										v340 = (((v247 as u64)) as *const i32).read_unaligned();
										(((v339 as u64)) as *mut i32).write_unaligned(v340);
										v318 = v173;
										break 'b40;
									}
								}
							}
							'b60: {
								(((v183 as u64)) as *mut u8).write_unaligned(1u8);
								v320 = (fp as u64).wrapping_add(24832);
								v322 = v14.wrapping_add(v192.wrapping_mul(4u64));
								core::ptr::copy((v322 as u64) as *const u8, (v320 as u64) as *mut u8, 4);
								v324 = v182.wrapping_add(1u32);
								if ((v324 < v158)) {
									v343 = (((v320 as u64)) as *const i16).read_unaligned();
									if ((((v343 as i32)) >= (0i64 as i32))) {
										v348 = (fp as u64).wrapping_add(25600);
										v351 = v157.wrapping_add((((v324 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v351 as u64) as *const u8, (v348 as u64) as *mut u8, 8);
										v353 = (((v320 as u64)) as *const i16).read_unaligned();
										v354 = (v353 as u32);
										v355 = (fp as u64).wrapping_add(25604);
										v356 = (((v355 as u64)) as *const u32).read_unaligned();
										if ((v354 < v356)) {
											v363 = (((v348 as u64)) as *const u32).read_unaligned();
											v364 = (((v320 as u64)) as *const i16).read_unaligned();
											v366 = v363.wrapping_add(((v364 as u32)));
											v369 = v12.wrapping_add((((v366 as u64)).wrapping_mul(40u64)));
											v370 = (fp as u64).wrapping_add(27648);
											core::ptr::copy((v369 as u64) as *const u8, (v370 as u64) as *mut u8, 40);
											v372 = (fp as u64).wrapping_add(27680);
											v373 = (((v372 as u64)) as *const u32).read_unaligned();
											if ((v373 == 0u32)) {
												(v360, v361) = (false, v366);
												break 'b60;
											} else {
												v378 = (fp as u64).wrapping_add(27652);
												v379 = (((v378 as u64)) as *const i16).read_unaligned();
												if ((((v379 as i32)) < (0i64 as i32))) {
													(v360, v361) = (false, v366);
													break 'b60;
												} else {
													v384 = (fp as u64).wrapping_add(27654);
													v385 = (((v384 as u64)) as *const i16).read_unaligned();
													if ((((v385 as i32)) < (0i64 as i32))) {
														(v360, v361) = (false, v366);
														break 'b60;
													} else {
														v390 = any(&v6);
														if v390 {
															v392 = (fp as u64).wrapping_add(27664);
															v393 = (((v392 as u64)) as *const i32).read_unaligned();
															v394 = (fp as u64).wrapping_add(27676);
															v395 = (((v394 as u64)) as *const i32).read_unaligned();
															if ((v393.wrapping_add(v395) == (0i64 as i32))) {
																(v360, v361) = (false, v366);
																break 'b60;
															} else {
																if v390 {
																	v402 = (fp as u64).wrapping_add(27656);
																	v403 = (((v402 as u64)) as *const i32).read_unaligned();
																	v404 = (fp as u64).wrapping_add(27668);
																	v405 = (((v404 as u64)) as *const i32).read_unaligned();
																	if ((v403.wrapping_add(v405) == (0i64 as i32))) {
																		(v360, v361) = (false, v366);
																		break 'b60;
																	} else {
																		v411 = (fp as u64).wrapping_add(27660);
																		v412 = (((v411 as u64)) as *const i32).read_unaligned();
																		v413 = (fp as u64).wrapping_add(27672);
																		v414 = (((v413 as u64)) as *const i32).read_unaligned();
																		if ((v412.wrapping_add(v414) == (0i64 as i32))) {
																			(v360, v361) = (false, v366);
																			break 'b60;
																		} else {
																			(v360, v361) = (true, v366);
																			break 'b60;
																		}
																	}
																} else {
																	(v360, v361) = (v44, v366);
																	break 'b60;
																}
															}
														} else {
															(v360, v361) = (v44, v366);
															break 'b60;
														}
													}
												}
											}
										} else {
											(v360, v361) = (false, 0u32);
											break 'b60;
										}
									} else {
										(v360, v361) = (false, 0u32);
										break 'b60;
									}
								} else {
									(v360, v361) = (false, 0u32);
									break 'b60;
								}
							}
							if v360 {
								v420 = (v170 as u64);
								v421 = v420.wrapping_mul(4u64);
								(((v26.wrapping_add(v421) as u64)) as *mut u32).write_unaligned(v361);
								(((v27.wrapping_add(v421) as u64)) as *mut u32).write_unaligned(0u32);
								v426 = v28.wrapping_add(v420);
								(((v426 as u64)) as *mut u8).write_unaligned(((v324 as u8)));
								(((v29.wrapping_add(v420) as u64)) as *mut u8).write_unaligned(0u8);
								v431 = v170.wrapping_add(1u32);
								(v218, v219, v220, v221, v222) = (v431, v241, v242, v318, v174);
								break 'b28;
							} else {
								v433 = v174.wrapping_add(1u32);
								v434 = (((v107 as u64)) as *const u32).read_unaligned();
								v435 = v434.wrapping_add(v174);
								v436 = (fp as u64).wrapping_add(21000);
								v437 = (((v436 as u64)) as *const i32).read_unaligned();
								v439 = (((v437 as f32)) * f32::from_bits(813694976u32));
								v440 = (fp as u64).wrapping_add(21004);
								v441 = (((v440 as u64)) as *const i32).read_unaligned();
								v443 = (((v441 as f32)) * f32::from_bits(813694976u32));
								v444 = (v439 + v443);
								v445 = v435.wrapping_mul(2u32);
								v448 = v17.wrapping_add((((v445 as u64)).wrapping_mul(4u64)));
								(((v448 as u64)) as *mut f32).write_unaligned(((v439 / v444)));
								v454 = v17.wrapping_add((((v445.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v454 as u64)) as *mut f32).write_unaligned(((v443 / v444)));
								v457 = (((v243 as u64)) as *const u32).read_unaligned();
								v461 = v16.wrapping_add((((v457 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
								(((v461 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v218, v219, v220, v221, v222) = (v170, v241, v242, v318, v433);
								break 'b28;
							}
						} else {
							if ((v185 == 1u32)) {
								'b35: {
									v468 = (fp as u64).wrapping_add(20992);
									v469 = (v179 as u64);
									v471 = v12.wrapping_add(v469.wrapping_mul(40u64));
									core::ptr::copy((v471 as u64) as *const u8, (v468 as u64) as *mut u8, 40);
									v474 = (((v27.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
									(((v183 as u64)) as *mut u8).write_unaligned(2u8);
									v476 = (fp as u64).wrapping_add(22528);
									v478 = v14.wrapping_add(v469.wrapping_mul(4u64));
									core::ptr::copy((v478 as u64) as *const u8, (v476 as u64) as *mut u8, 4);
									v480 = v182.wrapping_add(1u32);
									if ((v480 < v158)) {
										v484 = (fp as u64).wrapping_add(22530);
										v485 = (((v484 as u64)) as *const i16).read_unaligned();
										if ((((v485 as i32)) >= (0i64 as i32))) {
											v490 = (fp as u64).wrapping_add(23296);
											v493 = v157.wrapping_add((((v480 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v493 as u64) as *const u8, (v490 as u64) as *mut u8, 8);
											v495 = (((v484 as u64)) as *const i16).read_unaligned();
											v496 = (v495 as u32);
											v497 = (fp as u64).wrapping_add(23300);
											v498 = (((v497 as u64)) as *const u32).read_unaligned();
											if ((v496 < v498)) {
												'b61: {
													v506 = (((v490 as u64)) as *const u32).read_unaligned();
													v507 = (((v484 as u64)) as *const i16).read_unaligned();
													v509 = v506.wrapping_add(((v507 as u32)));
													v512 = v12.wrapping_add((((v509 as u64)).wrapping_mul(40u64)));
													v513 = (fp as u64).wrapping_add(27648);
													core::ptr::copy((v512 as u64) as *const u8, (v513 as u64) as *mut u8, 40);
													v515 = (fp as u64).wrapping_add(27680);
													v516 = (((v515 as u64)) as *const u32).read_unaligned();
													if ((v516 == 0u32)) {
														v540 = false;
														break 'b61;
													} else {
														v521 = (fp as u64).wrapping_add(27652);
														v522 = (((v521 as u64)) as *const i16).read_unaligned();
														if ((((v522 as i32)) < (0i64 as i32))) {
															v540 = false;
															break 'b61;
														} else {
															v527 = (fp as u64).wrapping_add(27654);
															v528 = (((v527 as u64)) as *const i16).read_unaligned();
															if ((((v528 as i32)) < (0i64 as i32))) {
																v540 = false;
																break 'b61;
															} else {
																v533 = (fp as u64).wrapping_add(27664);
																v534 = (((v533 as u64)) as *const i32).read_unaligned();
																v535 = (fp as u64).wrapping_add(27676);
																v536 = (((v535 as u64)) as *const i32).read_unaligned();
																if ((v534.wrapping_add(v536) == (0i64 as i32))) {
																	v540 = false;
																	break 'b61;
																} else {
																	v544 = (fp as u64).wrapping_add(27656);
																	v545 = (((v544 as u64)) as *const i32).read_unaligned();
																	v546 = (fp as u64).wrapping_add(27668);
																	v547 = (((v546 as u64)) as *const i32).read_unaligned();
																	if ((v545.wrapping_add(v547) == (0i64 as i32))) {
																		v540 = false;
																		break 'b61;
																	} else {
																		v552 = (fp as u64).wrapping_add(27660);
																		v553 = (((v552 as u64)) as *const i32).read_unaligned();
																		v554 = (fp as u64).wrapping_add(27672);
																		v555 = (((v554 as u64)) as *const i32).read_unaligned();
																		if ((v553.wrapping_add(v555) == (0i64 as i32))) {
																			v540 = false;
																			break 'b61;
																		} else {
																			v540 = true;
																			break 'b61;
																		}
																	}
																}
															}
														}
													}
												}
												v541 = (v540 as u8);
												(v502, v503) = (v541, v509);
												break 'b35;
											} else {
												(v502, v503) = (0u8, 0u32);
												break 'b35;
											}
										} else {
											(v502, v503) = (0u8, 0u32);
											break 'b35;
										}
									} else {
										(v502, v503) = (0u8, 0u32);
										break 'b35;
									}
								}
								if ((v502 != 0)) {
									v561 = (v170 as u64);
									v562 = v561.wrapping_mul(4u64);
									(((v26.wrapping_add(v562) as u64)) as *mut u32).write_unaligned(v503);
									(((v27.wrapping_add(v562) as u64)) as *mut u32).write_unaligned(0u32);
									v567 = v28.wrapping_add(v561);
									(((v567 as u64)) as *mut u8).write_unaligned(((v480 as u8)));
									(((v29.wrapping_add(v561) as u64)) as *mut u8).write_unaligned(0u8);
									v572 = v170.wrapping_add(1u32);
									(v218, v219, v220, v221, v222) = (v572, v171, v172, v173, v174);
									break 'b28;
								} else {
									v574 = v174.wrapping_add(1u32);
									v575 = (((v107 as u64)) as *const u32).read_unaligned();
									v576 = v575.wrapping_add(v174);
									v577 = (fp as u64).wrapping_add(23808);
									v578 = (fp as u64).wrapping_add(21012);
									v579 = (((v578 as u64)) as *const i32).read_unaligned();
									(((v577 as u64)) as *mut f32).write_unaligned(((((v579 as f32)) * f32::from_bits(813694976u32))));
									v583 = (fp as u64).wrapping_add(24064);
									v584 = (fp as u64).wrapping_add(21016);
									v585 = (((v584 as u64)) as *const i32).read_unaligned();
									(((v583 as u64)) as *mut f32).write_unaligned(((((v585 as f32)) * f32::from_bits(813694976u32))));
									v589 = (((v577 as u64)) as *const f32).read_unaligned();
									v590 = (((v583 as u64)) as *const f32).read_unaligned();
									v591 = (v589 + v590);
									v592 = v576.wrapping_mul(2u32);
									v595 = v17.wrapping_add((((v592 as u64)).wrapping_mul(4u64)));
									v596 = (((v577 as u64)) as *const f32).read_unaligned();
									(((v595 as u64)) as *mut f32).write_unaligned(((v596 / v591)));
									v602 = v17.wrapping_add((((v592.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									v603 = (((v583 as u64)) as *const f32).read_unaligned();
									(((v602 as u64)) as *mut f32).write_unaligned(((v603 / v591)));
									v609 = v16.wrapping_add((((v474 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v609 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v218, v219, v220, v221, v222) = (v170, v171, v172, v173, v574);
									break 'b28;
								}
							} else {
								(v218, v219, v220, v221, v222) = (v175, v171, v172, v173, v174);
								break 'b28;
							}
						}
					}
					'b49: {
						v223 = any(&v6);
						if v223 {
							if ((v218 > 0u32)) {
								(v170, v171, v172, v173, v174) = (v218, v219, v220, v221, v222);
								continue 'l16;
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					(((v87.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v221);
					return;
				}
			}
		}
	}
}

/// `numericBucketsKernel`'s chunk of some lanes.
pub(super) unsafe fn i6cd9ecf6a0447520(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<2>;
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
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v56: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v74: R<2>;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v71: R<2>;
	let mut v78: bool;
	let mut v84: bool;
	let mut v80: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v82: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v111: u32;
	'b5: {
		v2 = k;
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
	v52 = and_r(v2, v51);
	v53 = bic_r(v2, v52);
	v54 = any(&v53);
	if v54 {
		'b15: {
			v56 = cat_w(v49, R([vdupq_n_u32(0); 2]));
			v59 = ld_u64((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v53, v49), 8);
			v61 = add64(splat64(v6 as u64), mul64(v56, splat64(4u64 as u64)));
			v64 = eq64(v59, splat64(((9223372036854775808u64 as i64)) as u64));
			v65 = bic_r(v53, v64);
			v66 = any(&v65);
			if v66 {
				(v74, v75, v76, v77) = (v65, 0u32, splat(0u32 as u32), splat(v16 as u32));
				'l14: loop {
					'b20: {
						v78 = any(&v74);
						if v78 {
							'b21: {
								v84 = (v75 < 32u32);
								if v84 {
									v88 = bsl_r(v74, clt_r(v76, v77), splat(if v84 { u32::MAX } else { 0 }));
									v91 = v88;
									break 'b21;
								} else {
									v91 = splat(if v84 { u32::MAX } else { 0 });
									break 'b21;
								}
							}
							v92 = v91;
							v93 = and_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v97 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v76, v77).0[r], vdupq_n_s32(-1))));
								v101 = ld_u64((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v93, v97), 8);
								v103 = lt64s(v101, v59);
								v104 = and_r(v93, v103);
								v105 = bic_r(v93, v103);
								v107 = bsl_r(v104, add_r(v97, splat(1u32 as u32)), v76);
								v108 = bsl_r(v105, v97, v77);
								if v94 {
									v111 = v75.wrapping_add(1u32);
									(v74, v75, v76, v77) = (v93, v111, v107, v108);
									continue 'l14;
								} else {
									v80 = v107;
									break 'b20;
								}
							} else {
								v80 = v76;
								break 'b20;
							}
						} else {
							v80 = v76;
							break 'b20;
						}
					}
					v82 = bsl_r(v65, add_r(splat(v18 as u32), v80), splat(0u32 as u32));
					v71 = v82;
					break 'b15;
				}
			} else {
				v71 = splat(0u32 as u32);
				break 'b15;
			}
		}
		stj_u32(v53, v71, |j| ((0u64.wrapping_add((v6 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
		return;
	} else {
		return;
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i711ca49062fd7b77(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v58: R<2>;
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
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
						v115 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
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
					{ let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words2(v95); let ys = [0; 8]; let b = bits(&v99); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v138 = cne_r(v96, splat((0i64 as i32) as u32));
				v139 = any(&v138);
				if v139 {
					{ let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words2(v96); let ys = [0; 8]; let b = bits(&v138); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v146 = cne_r(v97, splat((0i64 as i32) as u32));
				v147 = any(&v146);
				if v147 {
					{ let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words2(v97); let ys = [0; 8]; let b = bits(&v146); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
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

/// `predictForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i74b8619c653b1958(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v635: R<2>;
	let mut v401: bool;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v410: R<4>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v417: u32;
	let mut v418: R<2>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v419: bool;
	let mut v433: bool;
	let mut v421: R<2>;
	let mut v196: u64;
	let mut v198: u32;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: f32;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v205: R<4>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v605: R<2>;
	let mut v606: R<4>;
	let mut v608: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v211: u64;
	let mut v213: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v446: R<4>;
	let mut v451: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v470: R<2>;
	let mut v475: R<2>;
	let mut v480: R<2>;
	let mut v485: R<2>;
	let mut v489: R<2>;
	let mut v492: R<2>;
	let mut v631: R<2>;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v510: R<2>;
	let mut v514: R<2>;
	let mut v519: R<2>;
	let mut v524: R<2>;
	let mut v529: R<2>;
	let mut v534: R<2>;
	let mut v539: R<2>;
	let mut v544: R<2>;
	let mut v549: R<2>;
	let mut v553: R<2>;
	let mut v558: R<4>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v568: R<4>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v578: R<2>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v595: R<2>;
	let mut v598: R<2>;
	let mut v600: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v280: u64;
	let mut v282: u32;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v294: u64;
	let mut v296: u32;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v308: u64;
	let mut v310: u32;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v322: u64;
	let mut v324: u32;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v336: u64;
	let mut v338: u32;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v350: u64;
	let mut v352: u32;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v364: u64;
	let mut v366: u32;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v378: u64;
	let mut v380: u32;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v394: R<2>;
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
		v107 = { let w0 = words2(v106); let w1 = words2(splat(v105 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v108 = { let w0 = words2(v106); let w1 = words2(splat(v105 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = { let w0 = words2(v110); let w1 = words2(splat(v111 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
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
							v158 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v154, ((v156 as u16)), v114[0], v114[1]);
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
							v172 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v168, ((v170 as u16)), v114[0], v114[1]);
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
							v186 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v182, ((v184 as u16)), v114[0], v114[1]);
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
							v200 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v196, ((v198 as u16)), v114[0], v114[1]);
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
							v215 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v211, ((v213 as u16)), v114[0], v114[1]);
							v216 = v215;
							v219 = v216;
							break 'b50;
						} else {
							v219 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						{ let v = v219; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v118, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						if ((5u32 < v62)) {
							v226 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v228 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v230 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v226, ((v228 as u16)), v114[0], v114[1]);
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
							v244 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v240, ((v242 as u16)), v114[0], v114[1]);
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
							v258 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v254, ((v256 as u16)), v114[0], v114[1]);
							v259 = v258;
							v262 = v259;
							break 'b71;
						} else {
							v262 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v264 = orr_r(v162, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v266 = orr_r(v190, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v204.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v267 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r))));
					v269 = orr_r(v267, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v271 = orr_r(v248, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					if ((!v121)) {
						'b76: {
							if ((8u32 < v62)) {
								v280 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v282 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v284 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v280, ((v282 as u16)), v114[0], v114[1]);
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
								v298 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v294, ((v296 as u16)), v114[0], v114[1]);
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
								v312 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v308, ((v310 as u16)), v114[0], v114[1]);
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
								v326 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v322, ((v324 as u16)), v114[0], v114[1]);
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
								v340 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v336, ((v338 as u16)), v114[0], v114[1]);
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
								v354 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v350, ((v352 as u16)), v114[0], v114[1]);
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
								v368 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v364, ((v366 as u16)), v114[0], v114[1]);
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
								v382 = i3b456bda7f659169(cx, fp.wrapping_add(23552), v118[0], v118[1], v378, ((v380 as u16)), v114[0], v114[1]);
								v383 = v382;
								v386 = v383;
								break 'b97;
							} else {
								v386 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v388 = orr_r(v288, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v302.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v390 = orr_r(v316, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v330.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v392 = orr_r(v344, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v358.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v394 = orr_r(v372, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v386.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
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
			v144 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v118, v140), 4);
			v148 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v118, v112), 4);
			v149 = add_r(v148, v108);
			(v396, v397, v398, v399, v400) = (v118, v149, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v401 = any(&v396);
				if v401 {
					v404 = clt_r(v397, v144);
					v405 = and_r(v396, v404);
					v406 = any(&v405);
					if v406 {
						v410 = mul64(cat_w(v397, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v412 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v405, v397), 4);
						v413 = v412;
						(v416, v417, v418) = (v405, 0u32, v413);
						'l32: loop {
							'b40: {
								v419 = any(&v416);
								if v419 {
									'b42: {
										v433 = (v417 < v64);
										if v433 {
											v438 = bsl_r(v416, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v418.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v433 { u32::MAX } else { 0 }));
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
											{ let v = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v418.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v443, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v451 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r))));
											v455 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v443, v451), 4);
											v456 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r))));
											v457 = add_r(v456, splat(1u32 as u32));
											v461 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v443, v457), 4);
											v462 = and_r(v455, splat(65535u32 as u32));
											v463 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v455.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v121 {
												v466 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v462.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v470 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v466, splat(0u32 as u32)), splat(1))), v132);
												v475 = orr_r(v470, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v466, splat(1u32 as u32)), splat(1))), v133));
												v480 = orr_r(v475, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v466, splat(2u32 as u32)), splat(1))), v134));
												v485 = orr_r(v480, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v466, splat(3u32 as u32)), splat(1))), v135));
												v489 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v485.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v462, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v492 = v489;
												break 'b57;
											} else {
												if v122 {
													v510 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v462.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v514 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(0u32 as u32)), splat(1))), v132);
													v519 = orr_r(v514, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(1u32 as u32)), splat(1))), v133));
													v524 = orr_r(v519, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(2u32 as u32)), splat(1))), v134));
													v529 = orr_r(v524, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(3u32 as u32)), splat(1))), v135));
													v534 = orr_r(v529, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(4u32 as u32)), splat(1))), v136));
													v539 = orr_r(v534, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(5u32 as u32)), splat(1))), v137));
													v544 = orr_r(v539, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(6u32 as u32)), splat(1))), v138));
													v549 = orr_r(v544, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v510, splat(7u32 as u32)), splat(1))), v139));
													v553 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v549.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v462, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v492 = v553;
													break 'b57;
												} else {
													v558 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v462, splat(v68 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v562 = { let c0: R<2> = and_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v455.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)); i10cd3d73d290fcb0(cx, fp.wrapping_add(23552), v443[0], v443[1], v558[0], v558[1], v558[2], v558[3], c0[0], c0[1], v114[0], v114[1]) };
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
											v504 = cne_r(orr_r(v497, and_r(v500, and_r(v499, splat(1)))), R([vdupq_n_u32(0); 2]));
											v506 = ceq_r(v463, splat(2u32 as u32));
											v507 = and_r(v443, v506);
											v508 = any(&v507);
											if v508 {
												v568 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v461, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v570 = and_r(v492, splat(0xffff));
												v571 = clt_r(v570, splat(512u32 as u32));
												v572 = v571;
												v573 = and_r(v507, v572);
												v578 = lda_u32(add64(v568, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v570.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v573);
												v584 = bsl_r(v507, and_r(v571, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v578.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v570, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v504);
												v587 = v584;
												break 'b65;
											} else {
												v587 = v504;
												break 'b65;
											}
										}
										v588 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r))));
										v591 = add_r(v588, sub_r(splat(3u32 as u32), and_r(v587, splat(1))));
										v595 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v443, v591), 4);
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
								v424 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v422.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v425 = and_r(v405, v424);
								v426 = f32::from_bits(2143289344u32 as u32);
								v427 = bsl_r(v425, splat(v426.to_bits()), v399);
								v428 = bsl_r(v425, splat(v426.to_bits()), v400);
								v429 = orr_r(v398, v425);
								v430 = bic_r(v405, v429);
								v431 = any(&v430);
								if v431 {
									v605 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v422, splat((1i64 as i32) as u32)));
									v606 = fla((fp as u64).wrapping_add(19968), 4);
									v608 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v430, v397), 4);
									{ let v = v608; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v430, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v610 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r))));
									v611 = mul_r(splat(2u32 as u32), v605);
									v615 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v430, v611), 4);
									v616 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v610.0[r], v615.0[r], v428.0[r])));
									v617 = bsl_r(v430, v616, v428);
									v618 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19968)).wrapping_add(0) as *const u32).add(4 * r))));
									v619 = add_r(v611, splat(1u32 as u32));
									v623 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v430, v619), 4);
									v624 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v618.0[r], v623.0[r], v427.0[r])));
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

/// `copyContinuationBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i77278fb4a2a9edb3(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<2>;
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
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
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
					v89 = mul64(cat_w(v87, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64));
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
				v102 = cat_w(v101, R([vdupq_n_u32(0); 2]));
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

