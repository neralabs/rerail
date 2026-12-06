//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `updatePartitionNumbersBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ac18022529c1c43(cx: Cx, k: R<1>) {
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
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v39: i32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u32;
	let mut v54: u32;
	let mut v59: u32;
	let mut v64: u32;
	let mut v78: R<1>;
	let mut v68: u32;
	let mut v73: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v89: u32;
	let mut v87: u32;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v112: u16;
	let mut v114: u16;
	let mut v115: u32;
	let mut v117: u32;
	let mut v121: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v146: u64;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v155: u32;
	let mut v157: bool;
	let mut v167: u32;
	let mut v176: bool;
	let mut v161: bool;
	let mut v447: u32;
	let mut v180: u32;
	let mut v181: u32;
	let mut v198: u32;
	let mut v183: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v199: bool;
	let mut v204: R<1>;
	let mut v228: R<1>;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: u16;
	let mut v232: i32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: R<1>;
	let mut v440: u64;
	let mut v444: R<1>;
	let mut v272: R<2>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<2>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v286: R<2>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v308: R<1>;
	let mut v321: R<1>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v334: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: u32;
	let mut v358: u32;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: u32;
	let mut v362: u32;
	let mut v364: u32;
	let mut v348: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v420: u32;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v399: R<1>;
	let mut v403: R<1>;
	let mut v405: R<2>;
	let mut v406: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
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
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u32).read_unaligned();
		v39 = 0i32;
		v41 = (((v2 as u64)) as *const u32).read_unaligned();
		v43 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v45 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v48 = (v18 != 0);
		if v48 {
			v50 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v54 = (((v18.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v50 >= v54)) {
				return;
			} else {
				v59 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v64 = (((v18.wrapping_add((((v19.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v59 >= v64)) {
					return;
				} else {
					v68 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v73 = (((v18.wrapping_add((((v19.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v68 >= v73)) {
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
		v78 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v48 {
			v83 = (((v18.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v85 = v83.wrapping_mul(v84);
			v89 = v85;
			break 'b12;
		} else {
			v87 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v89 = v87;
			break 'b12;
		}
	}
	v90 = iota(cx.lid0);
	v91 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	v92 = and_r(v90, splat(0xffff));
	if ((v91 >= v41)) {
		return;
	} else {
		v96 = (v91 as u64);
		v97 = v96.wrapping_mul(28u64);
		v98 = v4.wrapping_add(v97);
		v100 = (((v98.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v100 != 0u32)) {
			return;
		} else {
			v105 = (((v98.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v105 == 0u32)) {
				return;
			} else {
				v109 = v3.wrapping_add(v97);
				v110 = (((v98 as u64)) as *const u32).read_unaligned();
				v112 = (v110.wrapping_sub(1u32) as u16);
				v114 = (((v109.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
				v115 = (v114 as u32);
				v117 = v43.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
				v121 = v5.wrapping_add((((v91.wrapping_mul(v43) as u64)).wrapping_mul(2u64)));
				v125 = v6.wrapping_add((((v91.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
				v127 = v7.wrapping_add(v96.wrapping_mul(4u64));
				v131 = v8.wrapping_add((((v91.wrapping_mul(v117) as u64)).wrapping_mul(16u64)));
				v133 = (v91.wrapping_mul(v45) as u64);
				v134 = v9.wrapping_add(v133);
				v136 = (((v98.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v139 = v10.wrapping_add((((v136 as u64)).wrapping_mul(40u64)));
				v141 = v12.wrapping_add(v133.wrapping_mul(8u64));
				v146 = v17.wrapping_add((((v115.wrapping_mul(v43).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				v148 = { let v = words1(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v78.0[r], vdupq_n_s32(-4))))); let l = words1(splat(0u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v149 = v89.checked_div(16u32).unwrap_or(0);
				v151 = v43.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v152 = (words1(v148)[first(&v1) & 15] as u32);
				if ((v152 < v151)) {
					v155 = v152;
					'l21: loop {
						'b27: {
							'b26: {
								v157 = (((v112 as u32)) != 0u32);
								if v157 {
									v167 = (((v125.wrapping_add((((v155.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v167.wrapping_shr(((v155 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										break 'b26;
									}
								} else {
									break 'b26;
								}
							}
							v176 = any(&v1);
							if v176 {
								'b37: {
									if v176 {
										(v180, v181) = (0u32, 0u32);
										'l36: loop {
											'b44: {
												v183 = v155.wrapping_mul(32u32).wrapping_add(v180);
												v184 = v92;
												v185 = add_r(splat(v183 as u32), v184);
												v186 = clt_r(v185, splat(v43 as u32));
												v187 = v186;
												v188 = and_r(v1, v187);
												v189 = bic_r(v1, v187);
												v192 = add64(splat64(v121 as u64), mul64(cat_w(v185, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
												v193 = ld_i16(base_on(&v188, 0u64.wrapping_add((v121 as u64))), ix_on(v188, v185), 2);
												v196 = and_r(bsl_r(v189, splat(0u32 as u32), v193), splat(0xffff));
												if v157 {
													v204 = v196;
													v228 = v204;
													break 'b44;
												} else {
													v206 = mul_r(splat(2u32 as u32), v185);
													v210 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v206.0[r], v188.0[r])));
													v212 = and_r(v186, ({ let w0 = words1(v210); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
													v213 = v212;
													v214 = and_r(v1, v213);
													v215 = add_r(v206, splat(1u32 as u32));
													v219 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v215.0[r], v214.0[r])));
													v222 = and_r(v212, ({ let w0 = words1(v219); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
													v223 = bic_r(v1, v222);
													v226 = bsl_r(v223, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
													v228 = v226;
													break 'b44;
												}
											}
											'b52: {
												v229 = and_r(v228, splat(0xffff));
												v230 = v229;
												v231 = ((-1i64 as i32) as u16);
												v232 = (v231 as i32);
												v235 = and_r(v186, cne_r(v230, splat(v232 as u32)));
												v236 = and_r(v1, v235);
												v237 = any(&v236);
												if v237 {
													v241 = add64(splat64(v141 as u64), mul64(cat_w(v229, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
													v242 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v236, v229), 8);
													v243 = ceq_r(v242, splat((-1i64 as i32) as u32));
													v244 = v243;
													v245 = bic_r(v236, v244);
													v246 = add64(v241, splat64(4u64 as u64));
													v247 = ld_u32(base_on(&v245, 0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)), ix_on(v245, v229), 8);
													v250 = orr_r(v243, ceq_r(v247, splat((-1i64 as i32) as u32)));
													v251 = and_r(v236, v250);
													v252 = bic_r(v236, v250);
													v253 = bsl_r(v251, splat(v231 as u32), v229);
													v254 = any(&v252);
													if v254 {
														'b59: {
															v272 = add64(splat64(v139 as u64), mul64(cat_w(v253, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
															v274 = ld_i16((0u64.wrapping_add((v139 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v252, v253), 40);
															v276 = ld_i16((0u64.wrapping_add((v139 as u64)).wrapping_add(6u64)) as *const u8, ix_on(v252, v253), 40);
															v277 = and_r(v276, splat(0xffff));
															v279 = mul64(sx64(v274), splat64(4u64 as u64));
															v281 = lda_u32(add64(splat64(v16 as u64), v279), v252);
															v283 = lda_u32(add64(splat64(v14 as u64), v279), v252);
															v286 = add64(splat64(v13 as u64), mul64(cat_w(v283, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v288 = lda_u32(add64(splat64(v15 as u64), v279), v252);
															v290 = i445bf51bda385124(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v252, v286, and_r(v288, splat(0xffff)), v185);
															v292 = ceq_r(v281, splat(1u32 as u32));
															v293 = bic_r(v252, v292);
															v294 = v290;
															v295 = v277;
															v297 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v294.0[r]), vreinterpretq_s32_u32(v295.0[r])))), splat(1));
															v298 = any(&v293);
															if v298 {
																'b61: {
																	v302 = ceq_r(v281, splat(2u32 as u32));
																	v303 = and_r(v293, v302);
																	v304 = bic_r(v293, v302);
																	v305 = any(&v303);
																	if v305 {
																		v321 = ld_u32((0u64.wrapping_add((v139 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v303, v253), 40);
																		v325 = add64(splat64(v11 as u64), mul64(cat_w(mul_r(v321, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v326 = v290;
																		v327 = clt_r(v326, splat(512u32 as u32));
																		v328 = v327;
																		v329 = and_r(v303, v328);
																		v334 = lda_u32(add64(v325, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v326.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v329);
																		v341 = and_r(ceq_r(and_r(v327, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v334.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v326, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
																		v344 = v341;
																		break 'b61;
																	} else {
																		v344 = splat(v39 as u32);
																		break 'b61;
																	}
																}
																v348 = bsl_r(v293, bsl_r(v304, and_r(cne_r(v294, v295), splat(1)), v344), v297);
																v308 = v348;
																break 'b59;
															} else {
																v308 = v297;
																break 'b59;
															}
														}
														v311 = cne_r(and_r(v308, splat(0xffff)), R([vdupq_n_u32(0); 1]));
														v312 = and_r(v252, v311);
														v313 = bic_r(v252, v311);
														v314 = ld_u32(base_on(&v312, 0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)), ix_on(v312, v229), 8);
														v315 = ld_u32(base_on(&v313, 0u64.wrapping_add((v141 as u64))), ix_on(v313, v229), 8);
														v318 = bsl_r(v252, and_r(bsl_r(v313, v315, v314), splat(0xffff)), v253);
														v257 = v318;
														break 'b52;
													} else {
														v257 = v253;
														break 'b52;
													}
												} else {
													v257 = v229;
													break 'b52;
												}
											}
											'b60: {
												v258 = v257;
												v260 = and_r(v186, cne_r(v258, v230));
												v261 = cne_r(v258, splat(v232 as u32));
												v262 = and_r(v260, v261);
												v266 = and_r(v186, cne_r(v258, v196));
												v267 = and_r(v1, v266);
												v268 = any(&v267);
												if v268 {
													{ let i = words1(v185); stj_u16(v267, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v257.0[r])))))), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													break 'b60;
												} else {
													break 'b60;
												}
											}
											'b66: {
												v355 = and_r(v186, v261);
												v356 = and_r(v1, v355);
												v357 = bits(&v356) as u32;
												v358 = (v181 | v357);
												v359 = v262;
												v360 = and_r(v1, v359);
												v361 = bits(&v360) as u32;
												v362 = (v361.count_ones() as u32);
												v364 = (((v362 as u16)) as u32);
												if ((v364 != 0u32)) {
													'b67: {
														v368 = ceq_r(v184, splat(0u32 as u32));
														v369 = and_r(v1, v368);
														v370 = any(&v369);
														if v370 {
															v373 = { let b = bits(&v369); let x = (v364 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v127 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															v374 = bsl_r(v369, v373, splat(0u32 as u32));
															v377 = v374;
															break 'b67;
														} else {
															v377 = splat(0u32 as u32);
															break 'b67;
														}
													}
													v378 = { let v = words1(v377); let l = words1(splat(0u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v382 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v361 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v184.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
													v383 = and_r(v382, splat(0xffff));
													v384 = any(&v360);
													if v384 {
														v388 = ld_u8((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v360, v257), 1);
														v389 = v388;
														v390 = fla((cx.fp as u64).wrapping_add(26368), 16);
														zrob((cx.fp as u64).wrapping_add(26368), &v360, 16);
														{ let i = words1(iota(0)); stj_u32(v360, v185, |j| (((cx.fp as u64).wrapping_add(26368)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v393 = fla((cx.fp as u64).wrapping_add(26372), 16);
														{ let i = words1(iota(0)); stj_u16(v360, v257, |j| (((cx.fp as u64).wrapping_add(26372)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v395 = fla((cx.fp as u64).wrapping_add(26374), 16);
														{ let i = words1(iota(0)); stj_u16(v360, v389, |j| (((cx.fp as u64).wrapping_add(26374)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v397 = fla((cx.fp as u64).wrapping_add(26376), 16);
														zro(at((cx.fp as u64).wrapping_add(26376), iota(0), 16), &v360, 8);
														v399 = mul_r(splat(2u32 as u32), v185);
														v403 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v399.0[r], v360.0[r])));
														{ let i = words1(iota(0)); stj_u32(v360, v403, |j| (((cx.fp as u64).wrapping_add(26376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v405 = fla((cx.fp as u64).wrapping_add(26380), 16);
														v406 = add_r(v399, splat(1u32 as u32));
														v410 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v406.0[r], v360.0[r])));
														{ let i = words1(iota(0)); stj_u32(v360, v410, |j| (((cx.fp as u64).wrapping_add(26380)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v413 = add_r(v378, v383);
														cpy(at(0u64.wrapping_add((v131 as u64)), v413, 16), at((cx.fp as u64).wrapping_add(26368), iota(0), 16), &v360, 16);
														break 'b66;
													} else {
														break 'b66;
													}
												} else {
													break 'b66;
												}
											}
											if v176 {
												v420 = v180.wrapping_add(16u32);
												if v176 {
													if ((v420 < 32u32)) {
														(v180, v181) = (v420, v358);
														continue 'l36;
													} else {
														v198 = v358;
														break 'b37;
													}
												} else {
													v198 = v358;
													break 'b37;
												}
											} else {
												v198 = v358;
												break 'b37;
											}
										}
									} else {
										v198 = 0u32;
										break 'b37;
									}
								}
								'b45: {
									v199 = (v198 == 0u32);
									if v199 {
										v429 = ceq_r(v92, splat(0u32 as u32));
										v432 = v429;
										break 'b45;
									} else {
										v432 = splat(if v199 { u32::MAX } else { 0 });
										break 'b45;
									}
								}
								v433 = v432;
								v434 = and_r(v1, v433);
								v435 = any(&v434);
								if v435 {
									v440 = v125.wrapping_add((((v155.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
									{ let b = bits(&v434); let xs = words1(splat(((!1u32.wrapping_shl(((v155 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v440 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
									break 'b27;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v161 = any(&v1);
						if v161 {
							v447 = v155.wrapping_add(v149);
							if v161 {
								if ((v447 < v151)) {
									v155 = v447;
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

/// `scanFlatTreesKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c1899adb7415165(cx: Cx) {
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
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
		v0 = R([vdupq_n_u32(u32::MAX); 1]);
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

/// `clearBucketsBatchKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i102273a2b7802cee(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i6e238ea6b5521a7d(cx, k, st),
		1 => i2aa565cd178bea78(cx, k, st),
		2 => i894a4c0d43dc2338(cx, k, st),
		3 => i91cc5435ae1f0176(cx, k, st),
		_ => 4294967295,
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(530, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10cc7c62ee29ffb0(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v19: R<1>;
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v540: R<1>;
	let mut v545: R<1>;
	let mut v552: R<2>;
	let mut v575: R<1>;
	let mut v556: u32;
	let mut v557: R<1>;
	let mut v576: R<1>;
	let mut v581: R<1>;
	let mut v584: R<2>;
	let mut v585: R<1>;
	let mut v560: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v593: u32;
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v19 = (st.add(16) as *const R<1>).read_unaligned();
	v73 = (st.add(80) as *const u32).read_unaligned();
	v110 = (st.add(96) as *const u32).read_unaligned();
	v112 = (st.add(112) as *const R<1>).read_unaligned();
	v113 = (st.add(176) as *const R<1>).read_unaligned();
	v121 = (st.add(240) as *const R<1>).read_unaligned();
	v126 = (st.add(304) as *const R<1>).read_unaligned();
	v128 = (st.add(368) as *const R<1>).read_unaligned();
	v129 = (st.add(432) as *const bool).read_unaligned();
	v136 = (st.add(448) as *const R<1>).read_unaligned();
	v137 = (st.add(512) as *const R<1>).read_unaligned();
	if ((v73 == 1u32)) {
		if v129 {
			v540 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v136, v540, v128); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v545 = add_r(v540, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v137, v545, v128); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v536 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v537 = and_r(v19, v536);
		v538 = any(&v537);
		if v538 {
			'b11: {
				v552 = fla((cx.fp as u64).wrapping_add(19200), 4);
				{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
				if v538 {
					if ((0u32 < v73)) {
						(v556, v557) = (0u32, splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v560 = mul_r(splat(2u32 as u32), add_r(splat(v556.wrapping_mul(v110) as u32), v112));
							v564 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v560.0[r], v537.0[r])));
							v565 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v557.0[r], v564.0[r])));
							v566 = add_r(v560, splat(1u32 as u32));
							v570 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v566.0[r], v537.0[r])));
							v571 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(16 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v571.0[r], v570.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
							if v538 {
								v593 = v556.wrapping_add(1u32);
								if v538 {
									if ((v593 < v73)) {
										(v556, v557) = (v593, v565);
										continue 'l12;
									} else {
										v575 = v565;
										break 'b11;
									}
								} else {
									v575 = v565;
									break 'b11;
								}
							} else {
								v575 = v565;
								break 'b11;
							}
						}
					} else {
						v575 = splat(f32::from_bits(0u32).to_bits());
						break 'b11;
					}
				} else {
					v575 = splat(f32::from_bits(0u32).to_bits());
					break 'b11;
				}
			}
			v576 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v575, v576, v537); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v581 = add_r(v576, splat(1u32 as u32));
			v584 = add64(splat64(v32 as u64), mul64(cat_w(v581, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(16 * r))));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v585, v581, v537); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11a95844dc789ea3(cx: Cx, st: *mut u8) -> u32 {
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
					{ let a = [(v79.wrapping_add(0u64) as u64); 16]; let xs = words1(v95); let ys = [0; 16]; let b = bits(&v99); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v138 = cne_r(v96, splat((0i64 as i32) as u32));
				v139 = any(&v138);
				if v139 {
					{ let a = [(v79.wrapping_add(4u64) as u64); 16]; let xs = words1(v96); let ys = [0; 16]; let b = bits(&v138); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v146 = cne_r(v97, splat((0i64 as i32) as u32));
				v147 = any(&v146);
				if v147 {
					{ let a = [(v79.wrapping_add(8u64) as u64); 16]; let xs = words1(v97); let ys = [0; 16]; let b = bits(&v146); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(96) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `predictValuesForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d099cc7be9cff65(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => iba393e0673582c61(cx, k, st),
		1 => i10cc7c62ee29ffb0(cx, k, st),
		_ => 4294967295,
	}
}

/// `emitFlatTreesBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1dfdc1f099655d58(cx: Cx) {
	let mut v6: R<1>;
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
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v55: u32;
	let mut v60: u32;
	let mut v65: u32;
	let mut v79: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: i32;
	let mut v122: f32;
	let mut v123: u64;
	let mut v124: i32;
	let mut v126: f32;
	let mut v127: f32;
	let mut v128: u32;
	let mut v132: u64;
	let mut v135: u32;
	let mut v140: u64;
	let mut v143: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: i32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v180: u8;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u8;
	let mut v184: u32;
	let mut v187: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v193: i16;
	let mut v197: u32;
	let mut v199: u16;
	let mut v202: u8;
	let mut v205: u8;
	let mut v206: u64;
	let mut v207: i16;
	let mut v208: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: u32;
	let mut v230: u64;
	let mut v232: u32;
	let mut v236: u32;
	let mut v237: u32;
	let mut v454: u64;
	let mut v455: u64;
	let mut v457: u64;
	let mut v460: u32;
	let mut v462: u64;
	let mut v464: u64;
	let mut v466: u32;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: u32;
	let mut v217: i32;
	let mut v218: u32;
	let mut v238: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v243: u64;
	let mut v247: u64;
	let mut v250: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v260: u32;
	let mut v263: u64;
	let mut v265: u64;
	let mut v266: u32;
	let mut v470: u64;
	let mut v471: i16;
	let mut v488: u8;
	let mut v489: u32;
	let mut v270: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v276: u32;
	let mut v281: u32;
	let mut v283: u32;
	let mut v286: u32;
	let mut v289: u32;
	let mut v295: i32;
	let mut v309: i32;
	let mut v297: u64;
	let mut v299: u64;
	let mut v302: u32;
	let mut v305: u8;
	let mut v476: u64;
	let mut v479: u64;
	let mut v481: i16;
	let mut v482: u32;
	let mut v483: u64;
	let mut v484: u32;
	let mut v311: u64;
	let mut v313: u64;
	let mut v315: u32;
	let mut v318: u32;
	let mut v322: u64;
	let mut v323: i32;
	let mut v326: u32;
	let mut v330: u64;
	let mut v331: i32;
	let mut v492: u32;
	let mut v493: i16;
	let mut v495: u32;
	let mut v498: u64;
	let mut v499: u64;
	let mut v501: u64;
	let mut v502: u32;
	let mut v547: u64;
	let mut v548: u64;
	let mut v553: u64;
	let mut v558: u32;
	let mut v560: u32;
	let mut v561: u32;
	let mut v562: u32;
	let mut v563: u64;
	let mut v564: u64;
	let mut v565: i32;
	let mut v569: u64;
	let mut v570: u64;
	let mut v571: i32;
	let mut v575: f32;
	let mut v576: f32;
	let mut v577: f32;
	let mut v578: u32;
	let mut v581: u64;
	let mut v582: f32;
	let mut v588: u64;
	let mut v589: f32;
	let mut v595: u64;
	let mut v334: i16;
	let mut v351: bool;
	let mut v352: u32;
	let mut v526: bool;
	let mut v507: u64;
	let mut v508: i16;
	let mut v339: u64;
	let mut v342: u64;
	let mut v344: i16;
	let mut v345: u32;
	let mut v346: u64;
	let mut v347: u32;
	let mut v527: u8;
	let mut v513: u64;
	let mut v514: i16;
	let mut v354: u32;
	let mut v355: i16;
	let mut v357: u32;
	let mut v360: u64;
	let mut v361: u64;
	let mut v363: u64;
	let mut v364: u32;
	let mut v406: u64;
	let mut v407: u64;
	let mut v412: u64;
	let mut v417: u32;
	let mut v419: u32;
	let mut v420: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v423: i32;
	let mut v425: f32;
	let mut v426: u64;
	let mut v427: i32;
	let mut v429: f32;
	let mut v430: f32;
	let mut v431: u32;
	let mut v434: u64;
	let mut v440: u64;
	let mut v443: u32;
	let mut v447: u64;
	let mut v519: u64;
	let mut v520: i32;
	let mut v521: u64;
	let mut v522: i32;
	let mut v369: u64;
	let mut v370: i16;
	let mut v530: u64;
	let mut v531: i32;
	let mut v532: u64;
	let mut v533: i32;
	let mut v375: u64;
	let mut v376: i16;
	let mut v538: u64;
	let mut v539: i32;
	let mut v540: u64;
	let mut v541: i32;
	let mut v381: u64;
	let mut v382: i32;
	let mut v383: u64;
	let mut v384: i32;
	let mut v389: u64;
	let mut v390: i32;
	let mut v391: u64;
	let mut v392: i32;
	let mut v397: u64;
	let mut v398: i32;
	let mut v399: u64;
	let mut v400: i32;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v44 = (((v7 as u64)) as *const u32).read_unaligned();
		v46 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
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
	v79 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v79 >= v44)) {
		return;
	} else {
		v83 = (cx.fp as u64).wrapping_add(14080);
		v84 = (v79 as u64);
		v86 = v15.wrapping_add(v84.wrapping_mul(32u64));
		core::ptr::copy((v86 as u64) as *const u8, (v83 as u64) as *mut u8, 32);
		v88 = (cx.fp as u64).wrapping_add(14108);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		if ((((v89 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v98 = v15.wrapping_add((((v79.checked_div(v46).unwrap_or(0).wrapping_mul(v46) as u64)).wrapping_mul(32u64)));
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v101 = (((v98.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v103 = (((v98.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v83 as u64)) as *const u32).read_unaligned();
			v105 = v104.wrapping_sub(v99);
			v106 = (cx.fp as u64).wrapping_add(14088);
			v107 = (((v106 as u64)) as *const u32).read_unaligned();
			v108 = v107.wrapping_sub(v101);
			v109 = (cx.fp as u64).wrapping_add(14096);
			v110 = (((v109 as u64)) as *const u32).read_unaligned();
			v111 = v110.wrapping_sub(v103);
			v112 = (cx.fp as u64).wrapping_add(14084);
			v113 = (((v112 as u64)) as *const u32).read_unaligned();
			if ((v113 == 0u32)) {
				v116 = (cx.fp as u64).wrapping_add(17152);
				v118 = v10.wrapping_add(v84.wrapping_mul(12u64));
				core::ptr::copy((v118 as u64) as *const u8, (v116 as u64) as *mut u8, 12);
				v120 = (((v116 as u64)) as *const i32).read_unaligned();
				v122 = (((v120 as f32)) * f32::from_bits(813694976u32));
				v123 = (cx.fp as u64).wrapping_add(17156);
				v124 = (((v123 as u64)) as *const i32).read_unaligned();
				v126 = (((v124 as f32)) * f32::from_bits(813694976u32));
				v127 = (v122 + v126);
				v128 = (((v106 as u64)) as *const u32).read_unaligned();
				v132 = v17.wrapping_add((((v128.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v132 as u64)) as *mut f32).write_unaligned(((v122 / v127)));
				v135 = (((v106 as u64)) as *const u32).read_unaligned();
				v140 = v17.wrapping_add((((v135.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v140 as u64)) as *mut f32).write_unaligned(((v126 / v127)));
				v143 = v86.wrapping_add(24u64);
				(((v143 as u64)) as *mut i32).write_unaligned(((((v108 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v149 = (cx.fp as u64).wrapping_add(17152);
				v151 = v9.wrapping_add(v84.wrapping_mul(28u64));
				core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 28);
				v156 = v11.wrapping_add((((v79.wrapping_mul(v48) as u64)).wrapping_mul(8u64)));
				v157 = (((v149 as u64)) as *const u32).read_unaligned();
				v158 = v26.wrapping_add(0u64);
				v160 = (((v156.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v158 as u64)) as *mut u32).write_unaligned(v160);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v169, v170, v171, v172, v173) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b28: {
						v174 = v169.wrapping_sub(1u32);
						v175 = (v174 as u64);
						v176 = v175.wrapping_mul(4u64);
						v178 = (((v26.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
						v180 = (((v28.wrapping_add(v175) as u64)) as *const u8).read_unaligned();
						v181 = (v180 as u32);
						v182 = v29.wrapping_add(v175);
						v183 = (((v182 as u64)) as *const u8).read_unaligned();
						v184 = (v183 as u32);
						if ((v184 == 0u32)) {
							'b25: {
								v187 = (cx.fp as u64).wrapping_add(20992);
								v188 = (v178 as u64);
								v190 = v12.wrapping_add(v188.wrapping_mul(40u64));
								core::ptr::copy((v190 as u64) as *const u8, (v187 as u64) as *mut u8, 40);
								v192 = (cx.fp as u64).wrapping_add(20996);
								v193 = (((v192 as u64)) as *const i16).read_unaligned();
								v197 = (((v8.wrapping_add((((v193 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v199 = (((v197 & 65535u32)) as u16);
								v202 = (((v197.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v205 = (((v197.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v206 = (cx.fp as u64).wrapping_add(20998);
								v207 = (((v206 as u64)) as *const i16).read_unaligned();
								v208 = (v207 as u32);
								if ((((v205 as u32)) == 2u32)) {
									'b30: {
										v221 = v111.wrapping_add(v170);
										v222 = (((v109 as u64)) as *const u32).read_unaligned();
										v224 = v222.wrapping_add(v170).wrapping_mul(16u32);
										v225 = (cx.fp as u64).wrapping_add(23808);
										v226 = (cx.fp as u64).wrapping_add(21028);
										v227 = (((v226 as u64)) as *const u32).read_unaligned();
										(((v225 as u64)) as *mut u32).write_unaligned(v227.wrapping_mul(16u32));
										v230 = (cx.fp as u64).wrapping_add(24064);
										(((v230 as u64)) as *mut u32).write_unaligned(0u32);
										v232 = (((v230 as u64)) as *const u32).read_unaligned();
										if ((v232 < 16u32)) {
											'l29: loop {
												v270 = (((v230 as u64)) as *const u32).read_unaligned();
												v274 = v18.wrapping_add((((v224.wrapping_add(v270) as u64)).wrapping_mul(4u64)));
												v275 = (((v225 as u64)) as *const u32).read_unaligned();
												v276 = (((v230 as u64)) as *const u32).read_unaligned();
												v281 = (((v13.wrapping_add((((v275.wrapping_add(v276) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												(((v274 as u64)) as *mut u32).write_unaligned(v281);
												v283 = (((v230 as u64)) as *const u32).read_unaligned();
												(((v230 as u64)) as *mut u32).write_unaligned(v283.wrapping_add(1u32));
												v286 = (((v230 as u64)) as *const u32).read_unaligned();
												if ((v286 < 16u32)) {
													continue 'l29;
												} else {
													break 'b30;
												}
											}
										} else {
											break 'b30;
										}
									}
									v289 = v170.wrapping_add(1u32);
									(v236, v237) = (v221, v289);
									break 'b25;
								} else {
									(v236, v237) = (v208, v170);
									break 'b25;
								}
							}
							'b40: {
								v238 = v171.wrapping_add(1u32);
								v239 = (cx.fp as u64).wrapping_add(23808);
								v240 = (((v83 as u64)) as *const u32).read_unaligned();
								(((v239 as u64)) as *mut u32).write_unaligned(v240.wrapping_add(v171));
								v243 = (cx.fp as u64).wrapping_add(24064);
								(((v243 as u64)) as *mut i32).write_unaligned(((v105.wrapping_add(v171) as i32)));
								v247 = (cx.fp as u64).wrapping_add(24320);
								core::ptr::write_bytes((v247 as u64) as *mut u8, 0, 16);
								(((v247 as u64)) as *mut u16).write_unaligned(v199);
								v250 = (cx.fp as u64).wrapping_add(24322);
								(((v250 as u64)) as *mut u8).write_unaligned(v202);
								v252 = (cx.fp as u64).wrapping_add(24323);
								(((v252 as u64)) as *mut u8).write_unaligned(v205);
								v254 = (cx.fp as u64).wrapping_add(24324);
								(((v254 as u64)) as *mut u32).write_unaligned(v236);
								v256 = (cx.fp as u64).wrapping_add(24328);
								(((v256 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v258 = (cx.fp as u64).wrapping_add(24332);
								(((v258 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v260 = (((v239 as u64)) as *const u32).read_unaligned();
								v263 = v16.wrapping_add((((v260 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v247 as u64) as *const u8, (v263 as u64) as *mut u8, 16);
								v265 = v27.wrapping_add(v176);
								v266 = (((v239 as u64)) as *const u32).read_unaligned();
								(((v265 as u64)) as *mut u32).write_unaligned(v266);
								if ((v169 == 1u32)) {
									v295 = (((v243 as u64)) as *const i32).read_unaligned();
									v309 = v295;
									break 'b40;
								} else {
									v297 = (cx.fp as u64).wrapping_add(24832);
									v299 = (v174.wrapping_sub(1u32) as u64);
									v302 = (((v27.wrapping_add(v299.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									(((v297 as u64)) as *mut u32).write_unaligned(v302);
									v305 = (((v29.wrapping_add(v299) as u64)) as *const u8).read_unaligned();
									if ((((v305 as u32)) == 1u32)) {
										v318 = (((v297 as u64)) as *const u32).read_unaligned();
										v322 = v16.wrapping_add((((v318 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										v323 = (((v243 as u64)) as *const i32).read_unaligned();
										(((v322 as u64)) as *mut i32).write_unaligned(v323);
										v309 = v172;
										break 'b40;
									} else {
										v326 = (((v297 as u64)) as *const u32).read_unaligned();
										v330 = v16.wrapping_add((((v326 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										v331 = (((v243 as u64)) as *const i32).read_unaligned();
										(((v330 as u64)) as *mut i32).write_unaligned(v331);
										v309 = v172;
										break 'b40;
									}
								}
							}
							'b53: {
								(((v182 as u64)) as *mut u8).write_unaligned(1u8);
								v311 = (cx.fp as u64).wrapping_add(24832);
								v313 = v14.wrapping_add(v188.wrapping_mul(4u64));
								core::ptr::copy((v313 as u64) as *const u8, (v311 as u64) as *mut u8, 4);
								v315 = v181.wrapping_add(1u32);
								if ((v315 < v157)) {
									v334 = (((v311 as u64)) as *const i16).read_unaligned();
									if ((((v334 as i32)) >= (0i64 as i32))) {
										v339 = (cx.fp as u64).wrapping_add(25600);
										v342 = v156.wrapping_add((((v315 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v342 as u64) as *const u8, (v339 as u64) as *mut u8, 8);
										v344 = (((v311 as u64)) as *const i16).read_unaligned();
										v345 = (v344 as u32);
										v346 = (cx.fp as u64).wrapping_add(25604);
										v347 = (((v346 as u64)) as *const u32).read_unaligned();
										if ((v345 < v347)) {
											v354 = (((v339 as u64)) as *const u32).read_unaligned();
											v355 = (((v311 as u64)) as *const i16).read_unaligned();
											v357 = v354.wrapping_add(((v355 as u32)));
											v360 = v12.wrapping_add((((v357 as u64)).wrapping_mul(40u64)));
											v361 = (cx.fp as u64).wrapping_add(27648);
											core::ptr::copy((v360 as u64) as *const u8, (v361 as u64) as *mut u8, 40);
											v363 = (cx.fp as u64).wrapping_add(27680);
											v364 = (((v363 as u64)) as *const u32).read_unaligned();
											if ((v364 == 0u32)) {
												(v351, v352) = (false, v357);
												break 'b53;
											} else {
												v369 = (cx.fp as u64).wrapping_add(27652);
												v370 = (((v369 as u64)) as *const i16).read_unaligned();
												if ((((v370 as i32)) < (0i64 as i32))) {
													(v351, v352) = (false, v357);
													break 'b53;
												} else {
													v375 = (cx.fp as u64).wrapping_add(27654);
													v376 = (((v375 as u64)) as *const i16).read_unaligned();
													if ((((v376 as i32)) < (0i64 as i32))) {
														(v351, v352) = (false, v357);
														break 'b53;
													} else {
														v381 = (cx.fp as u64).wrapping_add(27664);
														v382 = (((v381 as u64)) as *const i32).read_unaligned();
														v383 = (cx.fp as u64).wrapping_add(27676);
														v384 = (((v383 as u64)) as *const i32).read_unaligned();
														if ((v382.wrapping_add(v384) == (0i64 as i32))) {
															(v351, v352) = (false, v357);
															break 'b53;
														} else {
															v389 = (cx.fp as u64).wrapping_add(27656);
															v390 = (((v389 as u64)) as *const i32).read_unaligned();
															v391 = (cx.fp as u64).wrapping_add(27668);
															v392 = (((v391 as u64)) as *const i32).read_unaligned();
															if ((v390.wrapping_add(v392) == (0i64 as i32))) {
																(v351, v352) = (false, v357);
																break 'b53;
															} else {
																v397 = (cx.fp as u64).wrapping_add(27660);
																v398 = (((v397 as u64)) as *const i32).read_unaligned();
																v399 = (cx.fp as u64).wrapping_add(27672);
																v400 = (((v399 as u64)) as *const i32).read_unaligned();
																if ((v398.wrapping_add(v400) == (0i64 as i32))) {
																	(v351, v352) = (false, v357);
																	break 'b53;
																} else {
																	(v351, v352) = (true, v357);
																	break 'b53;
																}
															}
														}
													}
												}
											}
										} else {
											(v351, v352) = (false, 0u32);
											break 'b53;
										}
									} else {
										(v351, v352) = (false, 0u32);
										break 'b53;
									}
								} else {
									(v351, v352) = (false, 0u32);
									break 'b53;
								}
							}
							if v351 {
								v406 = (v169 as u64);
								v407 = v406.wrapping_mul(4u64);
								(((v26.wrapping_add(v407) as u64)) as *mut u32).write_unaligned(v352);
								(((v27.wrapping_add(v407) as u64)) as *mut u32).write_unaligned(0u32);
								v412 = v28.wrapping_add(v406);
								(((v412 as u64)) as *mut u8).write_unaligned(((v315 as u8)));
								(((v29.wrapping_add(v406) as u64)) as *mut u8).write_unaligned(0u8);
								v417 = v169.wrapping_add(1u32);
								(v214, v215, v216, v217, v218) = (v417, v237, v238, v309, v173);
								break 'b28;
							} else {
								v419 = v173.wrapping_add(1u32);
								v420 = (((v106 as u64)) as *const u32).read_unaligned();
								v421 = v420.wrapping_add(v173);
								v422 = (cx.fp as u64).wrapping_add(21000);
								v423 = (((v422 as u64)) as *const i32).read_unaligned();
								v425 = (((v423 as f32)) * f32::from_bits(813694976u32));
								v426 = (cx.fp as u64).wrapping_add(21004);
								v427 = (((v426 as u64)) as *const i32).read_unaligned();
								v429 = (((v427 as f32)) * f32::from_bits(813694976u32));
								v430 = (v425 + v429);
								v431 = v421.wrapping_mul(2u32);
								v434 = v17.wrapping_add((((v431 as u64)).wrapping_mul(4u64)));
								(((v434 as u64)) as *mut f32).write_unaligned(((v425 / v430)));
								v440 = v17.wrapping_add((((v431.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v440 as u64)) as *mut f32).write_unaligned(((v429 / v430)));
								v443 = (((v239 as u64)) as *const u32).read_unaligned();
								v447 = v16.wrapping_add((((v443 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
								(((v447 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v214, v215, v216, v217, v218) = (v169, v237, v238, v309, v419);
								break 'b28;
							}
						} else {
							if ((v184 == 1u32)) {
								'b35: {
									v454 = (cx.fp as u64).wrapping_add(20992);
									v455 = (v178 as u64);
									v457 = v12.wrapping_add(v455.wrapping_mul(40u64));
									core::ptr::copy((v457 as u64) as *const u8, (v454 as u64) as *mut u8, 40);
									v460 = (((v27.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
									(((v182 as u64)) as *mut u8).write_unaligned(2u8);
									v462 = (cx.fp as u64).wrapping_add(22528);
									v464 = v14.wrapping_add(v455.wrapping_mul(4u64));
									core::ptr::copy((v464 as u64) as *const u8, (v462 as u64) as *mut u8, 4);
									v466 = v181.wrapping_add(1u32);
									if ((v466 < v157)) {
										v470 = (cx.fp as u64).wrapping_add(22530);
										v471 = (((v470 as u64)) as *const i16).read_unaligned();
										if ((((v471 as i32)) >= (0i64 as i32))) {
											v476 = (cx.fp as u64).wrapping_add(23296);
											v479 = v156.wrapping_add((((v466 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v479 as u64) as *const u8, (v476 as u64) as *mut u8, 8);
											v481 = (((v470 as u64)) as *const i16).read_unaligned();
											v482 = (v481 as u32);
											v483 = (cx.fp as u64).wrapping_add(23300);
											v484 = (((v483 as u64)) as *const u32).read_unaligned();
											if ((v482 < v484)) {
												'b54: {
													v492 = (((v476 as u64)) as *const u32).read_unaligned();
													v493 = (((v470 as u64)) as *const i16).read_unaligned();
													v495 = v492.wrapping_add(((v493 as u32)));
													v498 = v12.wrapping_add((((v495 as u64)).wrapping_mul(40u64)));
													v499 = (cx.fp as u64).wrapping_add(27648);
													core::ptr::copy((v498 as u64) as *const u8, (v499 as u64) as *mut u8, 40);
													v501 = (cx.fp as u64).wrapping_add(27680);
													v502 = (((v501 as u64)) as *const u32).read_unaligned();
													if ((v502 == 0u32)) {
														v526 = false;
														break 'b54;
													} else {
														v507 = (cx.fp as u64).wrapping_add(27652);
														v508 = (((v507 as u64)) as *const i16).read_unaligned();
														if ((((v508 as i32)) < (0i64 as i32))) {
															v526 = false;
															break 'b54;
														} else {
															v513 = (cx.fp as u64).wrapping_add(27654);
															v514 = (((v513 as u64)) as *const i16).read_unaligned();
															if ((((v514 as i32)) < (0i64 as i32))) {
																v526 = false;
																break 'b54;
															} else {
																v519 = (cx.fp as u64).wrapping_add(27664);
																v520 = (((v519 as u64)) as *const i32).read_unaligned();
																v521 = (cx.fp as u64).wrapping_add(27676);
																v522 = (((v521 as u64)) as *const i32).read_unaligned();
																if ((v520.wrapping_add(v522) == (0i64 as i32))) {
																	v526 = false;
																	break 'b54;
																} else {
																	v530 = (cx.fp as u64).wrapping_add(27656);
																	v531 = (((v530 as u64)) as *const i32).read_unaligned();
																	v532 = (cx.fp as u64).wrapping_add(27668);
																	v533 = (((v532 as u64)) as *const i32).read_unaligned();
																	if ((v531.wrapping_add(v533) == (0i64 as i32))) {
																		v526 = false;
																		break 'b54;
																	} else {
																		v538 = (cx.fp as u64).wrapping_add(27660);
																		v539 = (((v538 as u64)) as *const i32).read_unaligned();
																		v540 = (cx.fp as u64).wrapping_add(27672);
																		v541 = (((v540 as u64)) as *const i32).read_unaligned();
																		if ((v539.wrapping_add(v541) == (0i64 as i32))) {
																			v526 = false;
																			break 'b54;
																		} else {
																			v526 = true;
																			break 'b54;
																		}
																	}
																}
															}
														}
													}
												}
												v527 = (v526 as u8);
												(v488, v489) = (v527, v495);
												break 'b35;
											} else {
												(v488, v489) = (0u8, 0u32);
												break 'b35;
											}
										} else {
											(v488, v489) = (0u8, 0u32);
											break 'b35;
										}
									} else {
										(v488, v489) = (0u8, 0u32);
										break 'b35;
									}
								}
								if ((v488 != 0)) {
									v547 = (v169 as u64);
									v548 = v547.wrapping_mul(4u64);
									(((v26.wrapping_add(v548) as u64)) as *mut u32).write_unaligned(v489);
									(((v27.wrapping_add(v548) as u64)) as *mut u32).write_unaligned(0u32);
									v553 = v28.wrapping_add(v547);
									(((v553 as u64)) as *mut u8).write_unaligned(((v466 as u8)));
									(((v29.wrapping_add(v547) as u64)) as *mut u8).write_unaligned(0u8);
									v558 = v169.wrapping_add(1u32);
									(v214, v215, v216, v217, v218) = (v558, v170, v171, v172, v173);
									break 'b28;
								} else {
									v560 = v173.wrapping_add(1u32);
									v561 = (((v106 as u64)) as *const u32).read_unaligned();
									v562 = v561.wrapping_add(v173);
									v563 = (cx.fp as u64).wrapping_add(23808);
									v564 = (cx.fp as u64).wrapping_add(21012);
									v565 = (((v564 as u64)) as *const i32).read_unaligned();
									(((v563 as u64)) as *mut f32).write_unaligned(((((v565 as f32)) * f32::from_bits(813694976u32))));
									v569 = (cx.fp as u64).wrapping_add(24064);
									v570 = (cx.fp as u64).wrapping_add(21016);
									v571 = (((v570 as u64)) as *const i32).read_unaligned();
									(((v569 as u64)) as *mut f32).write_unaligned(((((v571 as f32)) * f32::from_bits(813694976u32))));
									v575 = (((v563 as u64)) as *const f32).read_unaligned();
									v576 = (((v569 as u64)) as *const f32).read_unaligned();
									v577 = (v575 + v576);
									v578 = v562.wrapping_mul(2u32);
									v581 = v17.wrapping_add((((v578 as u64)).wrapping_mul(4u64)));
									v582 = (((v563 as u64)) as *const f32).read_unaligned();
									(((v581 as u64)) as *mut f32).write_unaligned(((v582 / v577)));
									v588 = v17.wrapping_add((((v578.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									v589 = (((v569 as u64)) as *const f32).read_unaligned();
									(((v588 as u64)) as *mut f32).write_unaligned(((v589 / v577)));
									v595 = v16.wrapping_add((((v460 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v595 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v214, v215, v216, v217, v218) = (v169, v170, v171, v172, v560);
									break 'b28;
								}
							} else {
								(v214, v215, v216, v217, v218) = (v174, v170, v171, v172, v173);
								break 'b28;
							}
						}
					}
					if ((v214 > 0u32)) {
						(v169, v170, v171, v172, v173) = (v214, v215, v216, v217, v218);
						continue 'l16;
					} else {
						(((v86.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v217);
						return;
					}
				}
			}
		}
	}
}

/// `predictForestKernel`'s region 1 (Split(647, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1eae67509edd6afb(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v656: R<1>;
	let mut v661: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v670: u32;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v690: R<1>;
	let mut v695: R<1>;
	let mut v675: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v706: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v66 = (st.add(576) as *const u32).read_unaligned();
	v105 = (st.add(592) as *const u32).read_unaligned();
	v107 = (st.add(608) as *const R<1>).read_unaligned();
	v108 = (st.add(672) as *const R<1>).read_unaligned();
	v116 = (st.add(736) as *const R<1>).read_unaligned();
	v117 = (st.add(800) as *const R<1>).read_unaligned();
	v118 = (st.add(864) as *const R<1>).read_unaligned();
	v119 = (st.add(928) as *const bool).read_unaligned();
	v125 = (st.add(944) as *const R<1>).read_unaligned();
	v126 = (st.add(1008) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v119 {
			v656 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v125, v656, v118); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v661 = add_r(v656, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v126, v661, v118); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v653 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v654 = any(&v653);
		if v654 {
			'b11: {
				if v654 {
					if ((0u32 < v66)) {
						(v670, v671, v672) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v675 = mul_r(splat(2u32 as u32), add_r(splat(v670.wrapping_mul(v105) as u32), v107));
							v679 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v675.0[r], v653.0[r])));
							v680 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v671.0[r], v679.0[r])));
							v681 = add_r(v675, splat(1u32 as u32));
							v685 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v681.0[r], v653.0[r])));
							v686 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v672.0[r], v685.0[r])));
							if v654 {
								v706 = v670.wrapping_add(1u32);
								if v654 {
									if ((v706 < v66)) {
										(v670, v671, v672) = (v706, v680, v686);
										continue 'l12;
									} else {
										(v688, v689) = (v680, v686);
										break 'b11;
									}
								} else {
									(v688, v689) = (v680, v686);
									break 'b11;
								}
							} else {
								(v688, v689) = (v680, v686);
								break 'b11;
							}
						}
					} else {
						(v688, v689) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v688, v689) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v690 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v688, v690, v653); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v695 = add_r(v690, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v689, v695, v653); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `rowBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25153ee515401981(cx: Cx) {
	let mut v5: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v123: u32;
	'b5: {
		v5 = R([vdupq_n_u32(u32::MAX); 1]);
		v6 = (*cx.argv.add(0) as u64);
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v19 = R([vdupq_n_u32(0); 1]);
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
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b16: {
			v63 = bsl_r(v60, { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v65 = mul_r(bsl_r(v60, { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(8u32 as u32));
			v68 = add64(splat64(v7 as u64), mul64(cat_w(v65, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v70 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u32, v65.0[r], v60.0[r])));
			v72 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u32, v65.0[r], v60.0[r])));
			v74 = clt_r(v63, v72);
			v75 = and_r(v60, v74);
			v76 = any(&v75);
			if v76 {
				v79 = mul_r(splat(32u32 as u32), v63);
				v80 = bsl_r(v75, { let w0 = words1(v79); let w1 = words1(v70); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
				if v76 {
					(v85, v86, v87, v88) = (v75, 0u32, v19, splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v89 = add_r(v80, splat(v86 as u32));
							v90 = cge_r(v89, splat(v21 as u32));
							v91 = mul_r(v89, v70);
							v95 = orr_r(v90, cge_r(v91, add_r(v79, splat(32u32 as u32))));
							v96 = and_r(v85, v95);
							v97 = orr_r(v87, v96);
							v98 = bic_r(v85, v97);
							v99 = bic_r(v98, v59);
							v100 = any(&v99);
							if v100 {
								v104 = v91;
								v106 = sub_r(v104, v79);
								v107 = i6c67d232c0444193(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v99, v68, v8, v9, v10, v11, v89);
								v109 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v106.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v110 = bic_r(v99, v109);
								v112 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v107.0[r], vreinterpretq_s32_u32(vandq_u32(v106.0[r], vdupq_n_u32(31))))));
								v118 = bsl_r(v99, orr_r(v88, bsl_r(v110, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v107.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v106).0[r], vdupq_n_u32(31))))))), v112)), v88);
								v121 = v118;
								break 'b22;
							} else {
								v121 = v88;
								break 'b22;
							}
						}
						if v100 {
							v123 = v86.wrapping_add(1u32);
							if v100 {
								if ((v123 < 34u32)) {
									(v85, v86, v87, v88) = (v99, v123, v97, v121);
									continue 'l17;
								} else {
									v83 = v121;
									break 'b16;
								}
							} else {
								v83 = v121;
								break 'b16;
							}
						} else {
							v83 = v121;
							break 'b16;
						}
					}
				} else {
					v83 = splat(0u32 as u32);
					break 'b16;
				}
			} else {
				v83 = splat(0u32 as u32);
				break 'b16;
			}
		}
		if v61 {
			{ let v: R<1> = v83; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v12 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v60.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i288238da160edbb0(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v131: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v517: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: u32;
	let mut v311: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v312: bool;
	let mut v326: bool;
	let mut v314: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: f32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v249: R<2>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v487: R<1>;
	let mut v488: R<2>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v339: R<2>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v363: R<1>;
	let mut v368: R<1>;
	let mut v373: R<1>;
	let mut v378: R<1>;
	let mut v382: R<1>;
	let mut v429: R<1>;
	let mut v384: R<1>;
	let mut v388: R<1>;
	let mut v393: R<1>;
	let mut v398: R<1>;
	let mut v403: R<1>;
	let mut v408: R<1>;
	let mut v413: R<1>;
	let mut v418: R<1>;
	let mut v423: R<1>;
	let mut v427: R<1>;
	let mut v513: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v450: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v460: R<1>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v482: u32;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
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
				v131 = fla((cx.fp as u64).wrapping_add(19200), 4);
				if ((0u32 < v69)) {
					v140 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(0u64), v22, v23, v24, v25, v119);
					v143 = v140;
					break 'b15;
				} else {
					v143 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<1> = v143; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v127.0[r], v.0[r], o)); } }
				if ((1u32 < v69)) {
					v148 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(32u64), v22, v23, v24, v25, v119);
					v151 = v148;
					break 'b21;
				} else {
					v151 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v155 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(64u64), v22, v23, v24, v25, v119);
					v158 = v155;
					break 'b24;
				} else {
					v158 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v162 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(96u64), v22, v23, v24, v25, v119);
					v165 = v162;
					break 'b27;
				} else {
					v165 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v169 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(128u64), v22, v23, v24, v25, v119);
					v172 = v169;
					break 'b30;
				} else {
					v172 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v176 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(160u64), v22, v23, v24, v25, v119);
					v179 = v176;
					break 'b33;
				} else {
					v179 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v183 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(192u64), v22, v23, v24, v25, v119);
					v186 = v183;
					break 'b36;
				} else {
					v186 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v190 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(224u64), v22, v23, v24, v25, v119);
					v193 = v190;
					break 'b39;
				} else {
					v193 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v194 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(16 * r))));
				v196 = orr_r(v194, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v151.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v198 = orr_r(v158, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v165.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v200 = orr_r(v172, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v179.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v202 = orr_r(v186, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				if ((!v130)) {
					'b45: {
						if ((8u32 < v69)) {
							v224 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(256u64), v22, v23, v24, v25, v119);
							v227 = v224;
							break 'b45;
						} else {
							v227 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v231 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(288u64), v22, v23, v24, v25, v119);
							v234 = v231;
							break 'b51;
						} else {
							v234 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v238 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(320u64), v22, v23, v24, v25, v119);
							v241 = v238;
							break 'b57;
						} else {
							v241 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v245 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(352u64), v22, v23, v24, v25, v119);
							v248 = v245;
							break 'b65;
						} else {
							v248 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						v249 = fla((cx.fp as u64).wrapping_add(24320), 4);
						if ((12u32 < v69)) {
							v253 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(384u64), v22, v23, v24, v25, v119);
							v256 = v253;
							break 'b74;
						} else {
							v256 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						{ let p = ((cx.fp as u64).wrapping_add(24320)) as *mut u32; let v: R<1> = v256; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v127.0[r], v.0[r], o)); } }
						if ((13u32 < v69)) {
							v261 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(416u64), v22, v23, v24, v25, v119);
							v264 = v261;
							break 'b82;
						} else {
							v264 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v268 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(448u64), v22, v23, v24, v25, v119);
							v271 = v268;
							break 'b88;
						} else {
							v271 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v275 = ibf388614afd1dd23(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v127, v21.wrapping_add(480u64), v22, v23, v24, v25, v119);
							v278 = v275;
							break 'b93;
						} else {
							v278 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v280 = orr_r(v227, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v282 = orr_r(v241, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v248.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v283 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(16 * r))));
					v285 = orr_r(v283, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v264.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v287 = orr_r(v271, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v278.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(v208, v209, v210, v211) = (v280, v282, v285, v287);
					break 'b44;
				} else {
					(v208, v209, v210, v211) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v212 = add_r(v117, splat(1u32 as u32));
			v216 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v212.0[r], v127.0[r])));
			v220 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v117.0[r], v127.0[r])));
			v221 = add_r(v220, v113);
			(v289, v290, v291, v292, v293) = (v127, v221, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v294 = any(&v289);
				if v294 {
					v297 = clt_r(v290, v216);
					v298 = and_r(v289, v297);
					v299 = any(&v298);
					if v299 {
						v303 = mul64(cat_w(v290, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v305 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v290.0[r], v298.0[r])));
						v306 = v305;
						(v309, v310, v311) = (v298, 0u32, v306);
						'l56: loop {
							'b64: {
								v312 = any(&v309);
								if v312 {
									'b66: {
										v326 = (v310 < v71);
										if v326 {
											v331 = bsl_r(v309, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v311.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v326 { u32::MAX } else { 0 }));
											v334 = v331;
											break 'b66;
										} else {
											v334 = splat(if v326 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v335 = v334;
									v336 = and_r(v309, v335);
									v337 = any(&v336);
									if v337 {
										'b81: {
											v339 = fla((cx.fp as u64).wrapping_add(24320), 4);
											{ let p = ((cx.fp as u64).wrapping_add(24320)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v311.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v336.0[r], v.0[r], o)); } }
											v344 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(16 * r))));
											v348 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v344.0[r], v336.0[r])));
											v349 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(16 * r))));
											v350 = add_r(v349, splat(1u32 as u32));
											v354 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v350.0[r], v336.0[r])));
											v355 = and_r(v348, splat(65535u32 as u32));
											v356 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v348.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v130 {
												v359 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v355.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v363 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v359, splat(0u32 as u32)), splat(1))), v196);
												v368 = orr_r(v363, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v359, splat(1u32 as u32)), splat(1))), v198));
												v373 = orr_r(v368, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v359, splat(2u32 as u32)), splat(1))), v200));
												v378 = orr_r(v373, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v359, splat(3u32 as u32)), splat(1))), v202));
												v382 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v378.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v355, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v429 = v382;
												break 'b81;
											} else {
												v384 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v355.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v388 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(0u32 as u32)), splat(1))), v196);
												v393 = orr_r(v388, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(1u32 as u32)), splat(1))), v198));
												v398 = orr_r(v393, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(2u32 as u32)), splat(1))), v200));
												v403 = orr_r(v398, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(3u32 as u32)), splat(1))), v202));
												v408 = orr_r(v403, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(4u32 as u32)), splat(1))), v208));
												v413 = orr_r(v408, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(5u32 as u32)), splat(1))), v209));
												v418 = orr_r(v413, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(6u32 as u32)), splat(1))), v210));
												v423 = orr_r(v418, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v384, splat(7u32 as u32)), splat(1))), v211));
												v427 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v423.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v355, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v429 = v427;
												break 'b81;
											}
										}
										'b87: {
											v430 = ceq_r(v356, splat(1u32 as u32));
											v431 = clt_r(v429, v354);
											v432 = and_r(v430, splat(1));
											v434 = and_r(v432, and_r(v431, splat(1)));
											v435 = ceq_r(v356, splat(0u32 as u32));
											v436 = ceq_r(v429, v354);
											v437 = and_r(v435, splat(1));
											v441 = cne_r(orr_r(v434, and_r(v437, and_r(v436, splat(1)))), R([vdupq_n_u32(0); 1]));
											v443 = ceq_r(v356, splat(2u32 as u32));
											v444 = and_r(v336, v443);
											v445 = any(&v444);
											if v445 {
												v450 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v354, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v452 = and_r(v429, splat(0xffff));
												v453 = clt_r(v452, splat(512u32 as u32));
												v454 = v453;
												v455 = and_r(v444, v454);
												v460 = lda_u32(add64(v450, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v452.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v455);
												v466 = bsl_r(v444, and_r(v453, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v460.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v452, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v441);
												v469 = v466;
												break 'b87;
											} else {
												v469 = v441;
												break 'b87;
											}
										}
										v470 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(16 * r))));
										v473 = add_r(v470, sub_r(splat(3u32 as u32), and_r(v469, splat(1))));
										v477 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v473.0[r], v336.0[r])));
										v480 = bsl_r(v336, v477, v311);
										if v337 {
											v482 = v310.wrapping_add(1u32);
											(v309, v310, v311) = (v336, v482, v480);
											continue 'l56;
										} else {
											v314 = v480;
											break 'b64;
										}
									} else {
										v314 = v311;
										break 'b64;
									}
								} else {
									v314 = v311;
									break 'b64;
								}
							}
							'b73: {
								v315 = v314;
								v317 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v315.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v318 = and_r(v298, v317);
								v319 = f32::from_bits(2143289344u32 as u32);
								v320 = bsl_r(v318, splat(v319.to_bits()), v292);
								v321 = bsl_r(v318, splat(v319.to_bits()), v293);
								v322 = orr_r(v291, v318);
								v323 = bic_r(v298, v322);
								v324 = any(&v323);
								if v324 {
									v487 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v315, splat((1i64 as i32) as u32)));
									v488 = fla((cx.fp as u64).wrapping_add(24320), 4);
									v490 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v290.0[r], v323.0[r])));
									{ let p = ((cx.fp as u64).wrapping_add(24320)) as *mut u32; let v: R<1> = v490; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v323.0[r], v.0[r], o)); } }
									v492 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(16 * r))));
									v493 = mul_r(splat(2u32 as u32), v487);
									v497 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v493.0[r], v323.0[r])));
									v498 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v492.0[r], v497.0[r], v321.0[r])));
									v499 = bsl_r(v323, v498, v321);
									v500 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(16 * r))));
									v501 = add_r(v493, splat(1u32 as u32));
									v505 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v501.0[r], v323.0[r])));
									v506 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v500.0[r], v505.0[r], v320.0[r])));
									v507 = bsl_r(v323, v506, v320);
									(v510, v511) = (v507, v499);
									break 'b73;
								} else {
									(v510, v511) = (v320, v321);
									break 'b73;
								}
							}
							if v324 {
								v513 = add_r(v290, splat(v73 as u32));
								(v289, v290, v291, v292, v293) = (v323, v513, v322, v510, v511);
								continue 'l46;
							} else {
								(v135, v136) = (v511, v510);
								break 'b14;
							}
						}
					} else {
						(v135, v136) = (v293, v292);
						break 'b14;
					}
				} else {
					(v135, v136) = (v293, v292);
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
			v517 = mul_r(splat((2i64 as i32) as u32), v107);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(v517), splat64(4u64 as u64))), v135);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v517, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v136);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(576) as *mut u32).write_unaligned(v73);
	(st.add(592) as *mut u32).write_unaligned(v110);
	(st.add(608) as *mut R<1>).write_unaligned(v112);
	(st.add(672) as *mut R<1>).write_unaligned(v113);
	(st.add(736) as *mut R<1>).write_unaligned(v121);
	(st.add(800) as *mut R<1>).write_unaligned(v126);
	(st.add(864) as *mut R<1>).write_unaligned(v127);
	(st.add(928) as *mut bool).write_unaligned(v128);
	(st.add(944) as *mut R<1>).write_unaligned(v135);
	(st.add(1008) as *mut R<1>).write_unaligned(v136);
	return 1;
}

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2985ce3425c6b7eb(cx: Cx, k: R<1>, a0: u64, a1: u16, a2: R<1>) -> R<1> {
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
pub(super) unsafe fn i2a5ddba8139b4265(cx: Cx) {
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

/// `clearBucketsBatchKernel`'s region 1 (Join(27)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2aa565cd178bea78(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v0: R<1>;
	let mut v31: u32;
	let mut v75: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: u32;
	let mut v62: R<1>;
	let mut v149: u16;
	let mut v150: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v160: u64;
	let mut v167: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v0 = (st.add(16) as *const R<1>).read_unaligned();
	v31 = (st.add(80) as *const u32).read_unaligned();
	v75 = (st.add(96) as *const u32).read_unaligned();
	v110 = (st.add(112) as *const u32).read_unaligned();
	v116 = (st.add(128) as *const u32).read_unaligned();
	v117 = (st.add(144) as *const u64).read_unaligned();
	v129 = (st.add(160) as *const u64).read_unaligned();
	v132 = (st.add(176) as *const u64).read_unaligned();
	v136 = (st.add(192) as *const u64).read_unaligned();
	v138 = (st.add(208) as *const u64).read_unaligned();
	v140 = (st.add(224) as *const R<1>).read_unaligned();
	v142 = (st.add(288) as *const R<1>).read_unaligned();
	v145 = (st.add(352) as *const u32).read_unaligned();
	'b3: {
		v149 = (((v138.wrapping_add((((v145 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
		v150 = (v149 as u32);
		v152 = ceq_r(v62, splat(0u32 as u32));
		v153 = and_r(v0, v152);
		v154 = any(&v153);
		if v154 {
			v160 = v132.wrapping_add((((v149 as u64)).wrapping_mul(12u64)));
			core::ptr::copy((v117 as u64) as *const u8, (v160 as u64) as *mut u8, 12);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v167 = v136.wrapping_add((((v150.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
		v168 = clt_r(v62, splat(v116 as u32));
		v169 = v168;
		v170 = and_r(v0, v169);
		v173 = add64(splat64(v167 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v174 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v167 as u64))) as *const u32, v140.0[r], v170.0[r])));
		v177 = and_r(v168, cne_r(and_r(v174, v142), splat(0u32 as u32)));
		v178 = v177;
		v179 = and_r(v0, v178);
		v180 = any(&v179);
		if v180 {
			v183 = add_r(splat(v150.wrapping_mul(v116) as u32), v62);
			cpy(at(0u64.wrapping_add((v129 as u64)), v183, 12), [(v117 as u64); 16], &v179, 12);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	(st.add(16) as *mut R<1>).write_unaligned(v0);
	(st.add(80) as *mut u32).write_unaligned(v31);
	(st.add(96) as *mut u32).write_unaligned(v75);
	(st.add(112) as *mut u32).write_unaligned(v110);
	(st.add(128) as *mut u32).write_unaligned(v116);
	(st.add(144) as *mut u64).write_unaligned(v117);
	(st.add(160) as *mut u64).write_unaligned(v129);
	(st.add(176) as *mut u64).write_unaligned(v132);
	(st.add(192) as *mut u64).write_unaligned(v136);
	(st.add(208) as *mut u64).write_unaligned(v138);
	(st.add(224) as *mut R<1>).write_unaligned(v140);
	(st.add(288) as *mut R<1>).write_unaligned(v142);
	(st.add(352) as *mut u32).write_unaligned(v145);
	(st.add(368) as *mut R<2>).write_unaligned(v173);
	(st.add(496) as *mut R<1>).write_unaligned(v177);
	return 2;
}

/// `categoricalBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c2df908e726658b(cx: Cx, k: R<1>) {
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
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	'b5: {
		v1 = k;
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
	v47 = and_r(v1, v46);
	v48 = bic_r(v1, v47);
	v49 = any(&v48);
	if v49 {
		v52 = mul64(cat_w(v44, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v54 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v48.0[r])));
		v55 = add64(splat64(v5 as u64), v52);
		v57 = clt_r(v54, splat(v13 as u32));
		v58 = bic_r(v48, v57);
		v59 = bsl_r(v58, splat(v13 as u32), v54);
		v63 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v59.0[r], v48.0[r])));
		{ let v: R<1> = v63; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v48.0[r]); } }
		return;
	} else {
		return;
	}
}

