//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `updatePartitionNumbersBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i510d21e3213f09fb(cx: Cx) {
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
	let mut v168: u32;
	let mut v177: u32;
	let mut v178: u32;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v161: u32;
	let mut v194: R<1>;
	let mut v217: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: u16;
	let mut v221: i32;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v259: R<2>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v273: R<2>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<1>;
	let mut v308: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v321: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v342: R<1>;
	let mut v343: u32;
	let mut v344: u32;
	let mut v345: R<1>;
	let mut v346: u32;
	let mut v347: u32;
	let mut v349: u32;
	let mut v335: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v404: u32;
	let mut v362: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v408: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v383: R<1>;
	let mut v387: R<1>;
	let mut v389: R<2>;
	let mut v390: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v420: u64;
	let mut v424: R<1>;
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
				v148 = { let mut _a = [0u32; 16]; vst1q_u32(_a.as_mut_ptr(), R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v78.0[r], vdupq_n_s32(-4)))).0[0]); splat(_a[0]) };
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
									v168 = (((v125.wrapping_add((((v155.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v168.wrapping_shr(((v155 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										(v177, v178) = (0u32, 0u32);
										break 'b26;
									}
								} else {
									(v177, v178) = (0u32, 0u32);
									break 'b26;
								}
							}
							'l26: loop {
								'b32: {
									v180 = v155.wrapping_mul(32u32).wrapping_add(v177);
									v181 = v92;
									v182 = add_r(splat(v180 as u32), v181);
									v183 = clt_r(v182, splat(v43 as u32));
									v184 = v183;
									v185 = bic_r(v1, v184);
									v188 = add64(splat64(v121 as u64), mul64(cat_w(v182, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
									v189 = ld_i16(base_on(&v184, 0u64.wrapping_add((v121 as u64))), ix_on(v184, v182), 2);
									v192 = and_r(bsl_r(v185, splat(0u32 as u32), v189), splat(0xffff));
									if v157 {
										v194 = v192;
										v217 = v194;
										break 'b32;
									} else {
										v196 = mul_r(splat(2u32 as u32), v182);
										v200 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v196.0[r], v184.0[r])));
										v202 = and_r(v183, ({ let w0 = words1(v200); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
										v203 = v202;
										v204 = add_r(v196, splat(1u32 as u32));
										v208 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v204.0[r], v203.0[r])));
										v211 = and_r(v202, ({ let w0 = words1(v208); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
										v212 = bic_r(v1, v211);
										v215 = bsl_r(v212, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
										v217 = v215;
										break 'b32;
									}
								}
								'b37: {
									v218 = and_r(v217, splat(0xffff));
									v219 = v218;
									v220 = ((-1i64 as i32) as u16);
									v221 = (v220 as i32);
									v224 = and_r(v183, cne_r(v219, splat(v221 as u32)));
									v225 = any(&v224);
									if v225 {
										v229 = add64(splat64(v141 as u64), mul64(cat_w(v218, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
										v230 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v224, v218), 8);
										v231 = ceq_r(v230, splat((-1i64 as i32) as u32));
										v232 = v231;
										v233 = bic_r(v224, v232);
										v234 = add64(v229, splat64(4u64 as u64));
										v235 = ld_u32(base_on(&v233, 0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)), ix_on(v233, v218), 8);
										v238 = orr_r(v231, ceq_r(v235, splat((-1i64 as i32) as u32)));
										v239 = and_r(v224, v238);
										v240 = bic_r(v224, v238);
										v241 = bsl_r(v239, splat(v220 as u32), v218);
										v242 = any(&v240);
										if v242 {
											'b44: {
												v259 = add64(splat64(v139 as u64), mul64(cat_w(v241, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
												v261 = ld_i16((0u64.wrapping_add((v139 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v240, v241), 40);
												v263 = ld_i16((0u64.wrapping_add((v139 as u64)).wrapping_add(6u64)) as *const u8, ix_on(v240, v241), 40);
												v264 = and_r(v263, splat(0xffff));
												v266 = mul64(sx64(v261), splat64(4u64 as u64));
												v268 = lda_u32(add64(splat64(v16 as u64), v266), v240);
												v270 = lda_u32(add64(splat64(v14 as u64), v266), v240);
												v273 = add64(splat64(v13 as u64), mul64(cat_w(v270, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v275 = lda_u32(add64(splat64(v15 as u64), v266), v240);
												v277 = iffe0b0e71ee6c51d(cx, fp.wrapping_add(31232), v240, v273, and_r(v275, splat(0xffff)), v182);
												v279 = ceq_r(v268, splat(1u32 as u32));
												v280 = bic_r(v240, v279);
												v281 = v277;
												v282 = v264;
												v284 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v281.0[r]), vreinterpretq_s32_u32(v282.0[r])))), splat(1));
												v285 = any(&v280);
												if v285 {
													'b46: {
														v289 = ceq_r(v268, splat(2u32 as u32));
														v290 = and_r(v280, v289);
														v291 = bic_r(v280, v289);
														v292 = any(&v290);
														if v292 {
															v308 = ld_u32((0u64.wrapping_add((v139 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v290, v241), 40);
															v312 = add64(splat64(v11 as u64), mul64(cat_w(mul_r(v308, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v313 = v277;
															v314 = clt_r(v313, splat(512u32 as u32));
															v315 = v314;
															v316 = and_r(v290, v315);
															v321 = lda_u32(add64(v312, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v313.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v316);
															v328 = and_r(ceq_r(and_r(v314, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v321.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v313, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
															v331 = v328;
															break 'b46;
														} else {
															v331 = splat(v39 as u32);
															break 'b46;
														}
													}
													v335 = bsl_r(v280, bsl_r(v291, and_r(cne_r(v281, v282), splat(1)), v331), v284);
													v295 = v335;
													break 'b44;
												} else {
													v295 = v284;
													break 'b44;
												}
											}
											v298 = cne_r(and_r(v295, splat(0xffff)), R([vdupq_n_u32(0); 1]));
											v299 = and_r(v240, v298);
											v300 = bic_r(v240, v298);
											v301 = ld_u32(base_on(&v299, 0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)), ix_on(v299, v218), 8);
											v302 = ld_u32(base_on(&v300, 0u64.wrapping_add((v141 as u64))), ix_on(v300, v218), 8);
											v305 = bsl_r(v240, and_r(bsl_r(v300, v302, v301), splat(0xffff)), v241);
											v245 = v305;
											break 'b37;
										} else {
											v245 = v241;
											break 'b37;
										}
									} else {
										v245 = v218;
										break 'b37;
									}
								}
								'b45: {
									v246 = v245;
									v248 = and_r(v183, cne_r(v246, v219));
									v249 = cne_r(v246, splat(v221 as u32));
									v250 = and_r(v248, v249);
									v254 = and_r(v183, cne_r(v246, v192));
									v255 = any(&v254);
									if v255 {
										{ let i = words1(v182); stj_u16(v254, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v245.0[r])))))), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
										break 'b45;
									} else {
										break 'b45;
									}
								}
								'b51: {
									v342 = and_r(v183, v249);
									v343 = bits(&v342) as u32;
									v344 = (v178 | v343);
									v345 = v250;
									v346 = bits(&v345) as u32;
									v347 = (v346.count_ones() as u32);
									v349 = (((v347 as u16)) as u32);
									if ((v349 != 0u32)) {
										'b52: {
											v353 = ceq_r(v181, splat(0u32 as u32));
											v354 = any(&v353);
											if v354 {
												v357 = { let b = bits(&v353); let x = (v349 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v127 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v358 = bsl_r(v353, v357, splat(0u32 as u32));
												v361 = v358;
												break 'b52;
											} else {
												v361 = splat(0u32 as u32);
												break 'b52;
											}
										}
										v362 = { let mut _a = [0u32; 16]; vst1q_u32(_a.as_mut_ptr(), v361.0[0]); splat(_a[0]) };
										v366 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v346 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v181.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										v367 = and_r(v366, splat(0xffff));
										v368 = any(&v345);
										if v368 {
											v372 = ld_u8((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v345, v245), 1);
											v373 = v372;
											v374 = fla((fp as u64).wrapping_add(26368), 16);
											zrob((fp as u64).wrapping_add(26368), &v345, 16);
											{ let i = words1(iota(0)); stj_u32(v345, v182, |j| (((fp as u64).wrapping_add(26368)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v377 = fla((fp as u64).wrapping_add(26372), 16);
											{ let i = words1(iota(0)); stj_u16(v345, v245, |j| (((fp as u64).wrapping_add(26372)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v379 = fla((fp as u64).wrapping_add(26374), 16);
											{ let i = words1(iota(0)); stj_u16(v345, v373, |j| (((fp as u64).wrapping_add(26374)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v381 = fla((fp as u64).wrapping_add(26376), 16);
											zro(at((fp as u64).wrapping_add(26376), iota(0), 16), &v345, 8);
											v383 = mul_r(splat(2u32 as u32), v182);
											v387 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v383.0[r], v345.0[r])));
											{ let i = words1(iota(0)); stj_u32(v345, v387, |j| (((fp as u64).wrapping_add(26376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v389 = fla((fp as u64).wrapping_add(26380), 16);
											v390 = add_r(v383, splat(1u32 as u32));
											v394 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v390.0[r], v345.0[r])));
											{ let i = words1(iota(0)); stj_u32(v345, v394, |j| (((fp as u64).wrapping_add(26380)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v397 = add_r(v362, v367);
											cpy(at(0u64.wrapping_add((v131 as u64)), v397, 16), at((fp as u64).wrapping_add(26368), iota(0), 16), &v345, 16);
											break 'b51;
										} else {
											break 'b51;
										}
									} else {
										break 'b51;
									}
								}
								v404 = v177.wrapping_add(16u32);
								if ((v404 < 32u32)) {
									(v177, v178) = (v404, v344);
									continue 'l26;
								} else {
									'b59: {
										v408 = (v344 == 0u32);
										if v408 {
											v410 = ceq_r(v181, splat(0u32 as u32));
											v413 = v410;
											break 'b59;
										} else {
											v413 = splat(if v408 { u32::MAX } else { 0 });
											break 'b59;
										}
									}
									v414 = v413;
									v415 = any(&v414);
									if v415 {
										v420 = v125.wrapping_add((((v155.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
										{ let b = bits(&v414); let xs = words1(splat(((!1u32.wrapping_shl(((v155 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v420 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
										break 'b27;
									} else {
										break 'b27;
									}
								}
							}
						}
						v161 = v155.wrapping_add(v149);
						if ((v161 < v151)) {
							v155 = v161;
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

/// `rowBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i531654ff94627ba5(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
								v107 = iba914ccc28f47c9e(cx, fp.wrapping_add(11264), v99, v68, v89);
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

/// `packBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a075b4103c3cbd0(cx: Cx) {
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
			{ let v: R<1> = v77; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v53.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(529, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a1a1b82f125a1a4(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v19: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v538: R<1>;
	let mut v543: R<1>;
	let mut v550: R<2>;
	let mut v573: R<1>;
	let mut v554: u32;
	let mut v555: R<1>;
	let mut v574: R<1>;
	let mut v579: R<1>;
	let mut v582: R<2>;
	let mut v583: R<1>;
	let mut v558: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v591: u32;
	v19 = R([vdupq_n_u32(u32::MAX); 1]);
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v73 = (st.add(576) as *const u32).read_unaligned();
	v110 = (st.add(592) as *const u32).read_unaligned();
	v112 = (st.add(608) as *const R<1>).read_unaligned();
	v113 = (st.add(672) as *const R<1>).read_unaligned();
	v121 = (st.add(736) as *const R<1>).read_unaligned();
	v126 = (st.add(800) as *const R<1>).read_unaligned();
	v127 = (st.add(864) as *const R<1>).read_unaligned();
	v128 = (st.add(928) as *const bool).read_unaligned();
	v135 = (st.add(944) as *const R<1>).read_unaligned();
	v136 = (st.add(1008) as *const R<1>).read_unaligned();
	if ((v73 == 1u32)) {
		if v128 {
			v538 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v135, v538, v127); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v543 = add_r(v538, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v136, v543, v127); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v535 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v536 = any(&v535);
		if v536 {
			'b11: {
				v550 = fla((fp as u64).wrapping_add(19200), 4);
				{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v535, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				if v536 {
					if ((0u32 < v73)) {
						(v554, v555) = (0u32, splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v558 = mul_r(splat(2u32 as u32), add_r(splat(v554.wrapping_mul(v110) as u32), v112));
							v562 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v558.0[r], v535.0[r])));
							v563 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v555.0[r], v562.0[r])));
							v564 = add_r(v558, splat(1u32 as u32));
							v568 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v564.0[r], v535.0[r])));
							v569 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v569.0[r], v568.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v535, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							if v536 {
								v591 = v554.wrapping_add(1u32);
								if v536 {
									if ((v591 < v73)) {
										(v554, v555) = (v591, v563);
										continue 'l12;
									} else {
										v573 = v563;
										break 'b11;
									}
								} else {
									v573 = v563;
									break 'b11;
								}
							} else {
								v573 = v563;
								break 'b11;
							}
						}
					} else {
						v573 = splat(f32::from_bits(0u32).to_bits());
						break 'b11;
					}
				} else {
					v573 = splat(f32::from_bits(0u32).to_bits());
					break 'b11;
				}
			}
			v574 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v573, v574, v535); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v579 = add_r(v574, splat(1u32 as u32));
			v582 = add64(splat64(v32 as u64), mul64(cat_w(v579, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v583 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r))));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v583, v579, v535); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `clearBucketsBatchKernel`'s region 3 (Split(197, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b9268455e3c3601(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v31: u32;
	let mut v75: u32;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v128: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: u32;
	let mut v0: R<1>;
	let mut v198: u32;
	v0 = R([vdupq_n_u32(u32::MAX); 1]);
	v31 = (st.add(560) as *const u32).read_unaligned();
	v75 = (st.add(576) as *const u32).read_unaligned();
	v109 = (st.add(592) as *const u32).read_unaligned();
	v115 = (st.add(608) as *const u32).read_unaligned();
	v116 = (st.add(624) as *const u64).read_unaligned();
	v128 = (st.add(640) as *const u64).read_unaligned();
	v131 = (st.add(656) as *const u64).read_unaligned();
	v135 = (st.add(672) as *const u64).read_unaligned();
	v137 = (st.add(688) as *const u64).read_unaligned();
	v139 = (st.add(704) as *const R<1>).read_unaligned();
	v141 = (st.add(768) as *const R<1>).read_unaligned();
	v144 = (st.add(832) as *const u32).read_unaligned();
	v198 = v144.wrapping_add(v75);
	if ((v198 < v109)) {
		v144 = v198;
		(st.add(560) as *mut u32).write_unaligned(v31);
		(st.add(576) as *mut u32).write_unaligned(v75);
		(st.add(592) as *mut u32).write_unaligned(v109);
		(st.add(608) as *mut u32).write_unaligned(v115);
		(st.add(624) as *mut u64).write_unaligned(v116);
		(st.add(640) as *mut u64).write_unaligned(v128);
		(st.add(656) as *mut u64).write_unaligned(v131);
		(st.add(672) as *mut u64).write_unaligned(v135);
		(st.add(688) as *mut u64).write_unaligned(v137);
		(st.add(704) as *mut R<1>).write_unaligned(v139);
		(st.add(768) as *mut R<1>).write_unaligned(v141);
		(st.add(832) as *mut u32).write_unaligned(v144);
		return 1;
	} else {
		return 4294967295;
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74264c262f59a108(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	'b5: {
		v1 = k;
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
					v107 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = clt_r(v89, splat(v107 as u32));
					v110 = and_r(v88, v109);
					v111 = any(&v110);
					if v111 {
						v116 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
						v118 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v110, v89), 12);
						v120 = bsl_r(v110, add_r(v90, v118), v90);
						v122 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v110, v89), 12);
						v124 = bsl_r(v110, add_r(v91, v122), v91);
						v126 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v110, v89), 12);
						v128 = bsl_r(v110, add_r(v92, v126), v92);
						if v111 {
							v131 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v110, v131, v120, v124, v128);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v120, v124, v128);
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
				v100 = and_r(v1, v99);
				v101 = any(&v100);
				if v101 {
					{ let a = [(v79.wrapping_add(0u64) as u64); 16]; let xs = words1(v95); let ys = [0; 16]; let b = bits(&v100); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v139 = cne_r(v96, splat((0i64 as i32) as u32));
				v140 = and_r(v1, v139);
				v141 = any(&v140);
				if v141 {
					{ let a = [(v79.wrapping_add(4u64) as u64); 16]; let xs = words1(v96); let ys = [0; 16]; let b = bits(&v140); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v148 = cne_r(v97, splat((0i64 as i32) as u32));
				v149 = and_r(v1, v148);
				v150 = any(&v149);
				if v150 {
					{ let a = [(v79.wrapping_add(8u64) as u64); 16]; let xs = words1(v97); let ys = [0; 16]; let b = bits(&v149); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(16) as *mut R<1>).write_unaligned(v1);
			(st.add(80) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `decompressRowsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i761b723c362a1e6f(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v7: R<1>;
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
	let mut v77: R<1>;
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
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v97: u32;
	let mut v100: u64;
	let mut v108: u64;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v106: u64;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v115: u32;
	let mut v122: u32;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v126: u32;
	let mut v129: u32;
	let mut v136: u32;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v164: i64;
	let mut v165: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v197: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v215: R<2>;
	let mut v213: R<2>;
	let mut v217: R<1>;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v225: u64;
	let mut v226: i32;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v247: R<2>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v263: R<1>;
	let mut v278: R<1>;
	let mut v284: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v267: u64;
	let mut v271: R<1>;
	let mut v273: f32;
	let mut v285: R<1>;
	let mut v288: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v299: R<2>;
	let mut v303: R<1>;
	'b5: {
		v7 = k;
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
		v94 = fla((fp as u64).wrapping_add(12288), 4);
		{ let v = splat(v93 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v7, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v96 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
		v97 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v97 >= 64u32)) {
			v100 = ((-1i64 as i32) as u64);
			v108 = v100;
			break 'b15;
		} else {
			v102 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
			v103 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v106 = 1u64.wrapping_shl(((v103 as u64)) as u32).wrapping_sub(1u64);
			v108 = v106;
			break 'b15;
		}
	}
	'b18: {
		v109 = (v38 as u32);
		{ let v = splat(v109 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v7, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v111 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
		v112 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v122 = v115;
			break 'b18;
		} else {
			v117 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
			v118 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v120 = 1u32.wrapping_shl(v118 as u32).wrapping_sub(1u32);
			v122 = v120;
			break 'b18;
		}
	}
	'b21: {
		{ let v = splat(((v36 as u32)) as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v7, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v125 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
		v126 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v126 >= 32u32)) {
			v129 = ((-1i64 as i32) as u32);
			v136 = v129;
			break 'b21;
		} else {
			v131 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
			v132 = (((fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v134 = 1u32.wrapping_shl(v132 as u32).wrapping_sub(1u32);
			v136 = v134;
			break 'b21;
		}
	}
	v138 = 1u64.wrapping_shl(((v91 as u64)) as u32);
	(v140, v141, v142, v143, v144, v145, v146, v147) = (v7, v77, splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }), splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }));
	'l22: loop {
		v148 = any(&v140);
		if v148 {
			v151 = clt_r(v141, splat(v40 as u32));
			v152 = and_r(v140, v151);
			v153 = any(&v152);
			if v153 {
				'b29: {
					{ let v = v141; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v157 = fla((fp as u64).wrapping_add(12800), 4);
					{ let v = splat(v34 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v159 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
					v160 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r))));
					v161 = (((fp as u64).wrapping_add(12800).wrapping_add(first(&v152) as u64 * 4)) as *const u32).read_unaligned();
					v162 = fla((fp as u64).wrapping_add(17920), 4);
					{ let v = v159; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v164 = (v93 as i64);
					v165 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(16 * r))));
					v167 = mul64(splat64(v164 as u64), cat_w(v165, R([vdupq_n_u32(0); 1])));
					v169 = lo::<1, 2>(sar64(v167, ((6i64 as i64) as u32) % 64));
					v173 = lo::<1, 2>(sub64(v167, cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1]))));
					v175 = cge_r(v169, splat(v161 as u32));
					v176 = and_r(v152, v175);
					v177 = bic_r(v152, v176);
					v178 = any(&v177);
					if v178 {
						v182 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v173));
						v183 = sub_r(splat(v93 as u32), v182);
						v187 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v177, v169), 8);
						v189 = shrv64(v187, and_r(lo::<1, 2>(cat_w(v173, R([vdupq_n_u32(0); 1]))), splat(63)));
						v191 = cgt_r(v183, splat(0u32 as u32));
						v192 = and_r(v177, v191);
						v193 = add_r(v169, splat(1u32 as u32));
						v197 = ld_u64(base_on(&v192, 0u64.wrapping_add((v9 as u64))), ix_on(v192, v193), 8);
						v203 = bsl_w(v177, and_r(bsl_w(v192, orr_r(v189, shlv64(v197, and_r(lo::<1, 2>(cat_w(v182, R([vdupq_n_u32(0); 1]))), splat(63)))), v189), splat64(v108 as u64)), splat64(0u64 as u64));
						v206 = v203;
						break 'b29;
					} else {
						v206 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v109 == 0u32)) {
						v209 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
						v210 = cat_w(v209, R([vdupq_n_u32(0); 1]));
						v215 = v210;
						break 'b32;
					} else {
						v213 = and_r(v206, splat64(((v122 as u64)) as u64));
						v215 = v213;
						break 'b32;
					}
				}
				'b35: {
					v217 = bsl_r(v152, (lo::<1, 2>(v215)), v142);
					v218 = (v38 as u64);
					v219 = shr64(v206, (v218 as u32) % 64);
					v222 = lo::<1, 2>(and_r(v219, splat64(((v136 as u64)) as u64)));
					v223 = (v42 as u32);
					{ let v = splat(v44.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v225 = (v10 as u64);
					v226 = (v223 as i32);
					if ((v226 == (0i64 as i32))) {
						v229 = { let w0 = words1(v222); regs1(core::array::from_fn(|j| (((w0[j] as u32)) as f32).to_bits())) };
						v230 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(16 * r))));
						v231 = R(core::array::from_fn::<_, 1, _>(|r| vfmulq_f32_bits(v229.0[r], v230.0[r])));
						v235 = v231;
						break 'b35;
					} else {
						if ((v226 == (2i64 as i32))) {
							v263 = v222;
							v235 = v263;
							break 'b35;
						} else {
							if ((v226 == (1i64 as i32))) {
								v267 = (v225 as u64);
								v271 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v267 as u64))) as *const u32, v222.0[r], v152.0[r])));
								v235 = v271;
								break 'b35;
							} else {
								v273 = f32::from_bits(2139095040u32 as u32);
								v235 = splat(v273.to_bits());
								break 'b35;
							}
						}
					}
				}
				'b42: {
					v236 = bsl_r(v152, v235, v143);
					v239 = bsl_r(v152, ne64(and_r(v206, splat64(v138 as u64)), splat64(0u64 as u64)), v144);
					v240 = fla((fp as u64).wrapping_add(16896), 4);
					{ let v = v217; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					{ let v = v236; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					{ let v = and_r(v239, splat(1)); stj_u8(v152, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v247 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v152, 12);
					v250 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r))));
					v252 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r))));
					v254 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
					v255 = bsl_r(v152, v250, v145);
					v256 = bsl_r(v152, v252, v146);
					v257 = bsl_r(v152, v254, v147);
					if ((v46 != 0u32)) {
						v278 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v11 as u64))) as *const u32, v255.0[r], v152.0[r])));
						v284 = v278;
						break 'b42;
					} else {
						v280 = v257;
						v281 = bic_r(v152, v280);
						v282 = bsl_r(v281, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(1065353216u32).to_bits()));
						v284 = v282;
						break 'b42;
					}
				}
				v285 = mul_r(splat(2u32 as u32), v141);
				v288 = add64(splat64(v12 as u64), mul64(cat_w(v285, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let v = ({ let w0 = words1(v256); regs1(core::array::from_fn(|j| (-(f32::from_bits(w0[j] as u32))).to_bits())) }); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				{ let v = v256; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v292 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
				v293 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r))));
				v294 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v292.0[r], v284.0[r], v293.0[r])));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v294, v285, v152); for r in 0..1 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v296 = add_r(v285, splat(1u32 as u32));
				v299 = add64(splat64(v12 as u64), mul64(cat_w(v296, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (R(core::array::from_fn::<_, 1, _>(|r| vfmulq_f32_bits(v256.0[r], v284.0[r]))), v296, v152); for r in 0..1 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				if v153 {
					v303 = add_r(v141, splat(v88 as u32));
					(v140, v141, v142, v143, v144, v145, v146, v147) = (v152, v303, v217, v236, v239, v255, v256, v257);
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

/// `predictValuesForestKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80c20d0fee863cab(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i42fbb0f6e26dcf20(cx, st),
		1 => i5a1a1b82f125a1a4(cx, st),
		_ => 4294967295,
	}
}

/// `clearBucketsBatchKernel`'s region 2 (Split(186, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89fb951cf827eaab(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v31: u32;
	let mut v75: u32;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v128: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: u32;
	let mut v170: R<2>;
	let mut v174: R<1>;
	let mut v62: R<1>;
	let mut v0: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v198: u32;
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v0 = R([vdupq_n_u32(u32::MAX); 1]);
	v31 = (st.add(560) as *const u32).read_unaligned();
	v75 = (st.add(576) as *const u32).read_unaligned();
	v109 = (st.add(592) as *const u32).read_unaligned();
	v115 = (st.add(608) as *const u32).read_unaligned();
	v116 = (st.add(624) as *const u64).read_unaligned();
	v128 = (st.add(640) as *const u64).read_unaligned();
	v131 = (st.add(656) as *const u64).read_unaligned();
	v135 = (st.add(672) as *const u64).read_unaligned();
	v137 = (st.add(688) as *const u64).read_unaligned();
	v139 = (st.add(704) as *const R<1>).read_unaligned();
	v141 = (st.add(768) as *const R<1>).read_unaligned();
	v144 = (st.add(832) as *const u32).read_unaligned();
	v170 = (st.add(848) as *const R<2>).read_unaligned();
	v174 = (st.add(976) as *const R<1>).read_unaligned();
	'b3: {
		v190 = and_r(v174, ceq_r(and_r(v62, splat(31u32 as u32)), splat(0u32 as u32)));
		v191 = any(&v190);
		if v191 {
			{ let a = l64(v170); let xs = words1(mvn_r(v141)); let ys = [0; 16]; let b = bits(&v190); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_and((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	(st.add(560) as *mut u32).write_unaligned(v31);
	(st.add(576) as *mut u32).write_unaligned(v75);
	(st.add(592) as *mut u32).write_unaligned(v109);
	(st.add(608) as *mut u32).write_unaligned(v115);
	(st.add(624) as *mut u64).write_unaligned(v116);
	(st.add(640) as *mut u64).write_unaligned(v128);
	(st.add(656) as *mut u64).write_unaligned(v131);
	(st.add(672) as *mut u64).write_unaligned(v135);
	(st.add(688) as *mut u64).write_unaligned(v137);
	(st.add(704) as *mut R<1>).write_unaligned(v139);
	(st.add(768) as *mut R<1>).write_unaligned(v141);
	(st.add(832) as *mut u32).write_unaligned(v144);
	return 3;
}

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ac6c38fb0f38cdd(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v131: bool;
	let mut v132: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v518: R<1>;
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
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v313: bool;
	let mut v327: bool;
	let mut v315: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: f32;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v250: R<2>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v488: R<1>;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v340: R<2>;
	let mut v345: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v364: R<1>;
	let mut v369: R<1>;
	let mut v374: R<1>;
	let mut v379: R<1>;
	let mut v383: R<1>;
	let mut v430: R<1>;
	let mut v385: R<1>;
	let mut v389: R<1>;
	let mut v394: R<1>;
	let mut v399: R<1>;
	let mut v404: R<1>;
	let mut v409: R<1>;
	let mut v414: R<1>;
	let mut v419: R<1>;
	let mut v424: R<1>;
	let mut v428: R<1>;
	let mut v514: R<1>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v442: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v451: R<2>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v461: R<1>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v471: R<1>;
	let mut v474: R<1>;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v483: u32;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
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
		v112 = bsl_r(v19, { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v113 = bsl_r(v19, { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = bsl_r(v19, { let w0 = words1(v115); let w1 = words1(splat(v116 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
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
				v132 = fla((fp as u64).wrapping_add(19200), 4);
				if ((0u32 < v69)) {
					v141 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(0u64), v119);
					v144 = v141;
					break 'b15;
				} else {
					v144 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				{ let v = v144; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v128, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				if ((1u32 < v69)) {
					v149 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(32u64), v119);
					v152 = v149;
					break 'b21;
				} else {
					v152 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v156 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(64u64), v119);
					v159 = v156;
					break 'b24;
				} else {
					v159 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v163 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(96u64), v119);
					v166 = v163;
					break 'b27;
				} else {
					v166 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v170 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(128u64), v119);
					v173 = v170;
					break 'b30;
				} else {
					v173 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v177 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(160u64), v119);
					v180 = v177;
					break 'b33;
				} else {
					v180 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v184 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(192u64), v119);
					v187 = v184;
					break 'b36;
				} else {
					v187 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v191 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(224u64), v119);
					v194 = v191;
					break 'b39;
				} else {
					v194 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v195 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r))));
				v197 = orr_r(v195, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v152.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v199 = orr_r(v159, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v166.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v201 = orr_r(v173, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v180.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v203 = orr_r(v187, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				if ((!v131)) {
					'b45: {
						if ((8u32 < v69)) {
							v225 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(256u64), v119);
							v228 = v225;
							break 'b45;
						} else {
							v228 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v232 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(288u64), v119);
							v235 = v232;
							break 'b51;
						} else {
							v235 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v239 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(320u64), v119);
							v242 = v239;
							break 'b57;
						} else {
							v242 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v246 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(352u64), v119);
							v249 = v246;
							break 'b65;
						} else {
							v249 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						v250 = fla((fp as u64).wrapping_add(24320), 4);
						if ((12u32 < v69)) {
							v254 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(384u64), v119);
							v257 = v254;
							break 'b74;
						} else {
							v257 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						{ let v = v257; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v128, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						if ((13u32 < v69)) {
							v262 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(416u64), v119);
							v265 = v262;
							break 'b82;
						} else {
							v265 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v269 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(448u64), v119);
							v272 = v269;
							break 'b88;
						} else {
							v272 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v276 = if96515c6933e516a(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(480u64), v119);
							v279 = v276;
							break 'b93;
						} else {
							v279 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v281 = orr_r(v228, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v235.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v283 = orr_r(v242, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v249.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v284 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r))));
					v286 = orr_r(v284, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v265.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v288 = orr_r(v272, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v279.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(v209, v210, v211, v212) = (v281, v283, v286, v288);
					break 'b44;
				} else {
					(v209, v210, v211, v212) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v213 = add_r(v117, splat(1u32 as u32));
			v217 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v213.0[r], v128.0[r])));
			v221 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v117.0[r], v128.0[r])));
			v222 = add_r(v221, v113);
			(v290, v291, v292, v293, v294) = (v128, v222, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v295 = any(&v290);
				if v295 {
					v298 = clt_r(v291, v217);
					v299 = and_r(v290, v298);
					v300 = any(&v299);
					if v300 {
						v304 = mul64(cat_w(v291, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v306 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v291.0[r], v299.0[r])));
						v307 = v306;
						(v310, v311, v312) = (v299, 0u32, v307);
						'l56: loop {
							'b64: {
								v313 = any(&v310);
								if v313 {
									'b66: {
										v327 = (v311 < v71);
										if v327 {
											v332 = bsl_r(v310, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v312.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v327 { u32::MAX } else { 0 }));
											v335 = v332;
											break 'b66;
										} else {
											v335 = splat(if v327 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v336 = v335;
									v337 = and_r(v310, v336);
									v338 = any(&v337);
									if v338 {
										'b81: {
											v340 = fla((fp as u64).wrapping_add(24320), 4);
											{ let v = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v312.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v337, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
											v345 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r))));
											v349 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v345.0[r], v337.0[r])));
											v350 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r))));
											v351 = add_r(v350, splat(1u32 as u32));
											v355 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v351.0[r], v337.0[r])));
											v356 = and_r(v349, splat(65535u32 as u32));
											v357 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v349.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v131 {
												v360 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v364 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(0u32 as u32)), splat(1))), v197);
												v369 = orr_r(v364, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(1u32 as u32)), splat(1))), v199));
												v374 = orr_r(v369, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(2u32 as u32)), splat(1))), v201));
												v379 = orr_r(v374, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(3u32 as u32)), splat(1))), v203));
												v383 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v379.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v356, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v430 = v383;
												break 'b81;
											} else {
												v385 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v389 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(0u32 as u32)), splat(1))), v197);
												v394 = orr_r(v389, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(1u32 as u32)), splat(1))), v199));
												v399 = orr_r(v394, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(2u32 as u32)), splat(1))), v201));
												v404 = orr_r(v399, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(3u32 as u32)), splat(1))), v203));
												v409 = orr_r(v404, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(4u32 as u32)), splat(1))), v209));
												v414 = orr_r(v409, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(5u32 as u32)), splat(1))), v210));
												v419 = orr_r(v414, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(6u32 as u32)), splat(1))), v211));
												v424 = orr_r(v419, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(7u32 as u32)), splat(1))), v212));
												v428 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v424.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v356, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v430 = v428;
												break 'b81;
											}
										}
										'b87: {
											v431 = ceq_r(v357, splat(1u32 as u32));
											v432 = clt_r(v430, v355);
											v433 = and_r(v431, splat(1));
											v435 = and_r(v433, and_r(v432, splat(1)));
											v436 = ceq_r(v357, splat(0u32 as u32));
											v437 = ceq_r(v430, v355);
											v438 = and_r(v436, splat(1));
											v442 = cne_r(orr_r(v435, and_r(v438, and_r(v437, splat(1)))), R([vdupq_n_u32(0); 1]));
											v444 = ceq_r(v357, splat(2u32 as u32));
											v445 = and_r(v337, v444);
											v446 = any(&v445);
											if v446 {
												v451 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v355, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v453 = and_r(v430, splat(0xffff));
												v454 = clt_r(v453, splat(512u32 as u32));
												v455 = v454;
												v456 = and_r(v445, v455);
												v461 = lda_u32(add64(v451, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v453.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v456);
												v467 = bsl_r(v445, and_r(v454, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v461.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v453, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v442);
												v470 = v467;
												break 'b87;
											} else {
												v470 = v442;
												break 'b87;
											}
										}
										v471 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r))));
										v474 = add_r(v471, sub_r(splat(3u32 as u32), and_r(v470, splat(1))));
										v478 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v474.0[r], v337.0[r])));
										v481 = bsl_r(v337, v478, v312);
										if v338 {
											v483 = v311.wrapping_add(1u32);
											(v310, v311, v312) = (v337, v483, v481);
											continue 'l56;
										} else {
											v315 = v481;
											break 'b64;
										}
									} else {
										v315 = v312;
										break 'b64;
									}
								} else {
									v315 = v312;
									break 'b64;
								}
							}
							'b73: {
								v316 = v315;
								v318 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v316.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v319 = and_r(v299, v318);
								v320 = f32::from_bits(2143289344u32 as u32);
								v321 = bsl_r(v319, splat(v320.to_bits()), v293);
								v322 = bsl_r(v319, splat(v320.to_bits()), v294);
								v323 = orr_r(v292, v319);
								v324 = bic_r(v299, v323);
								v325 = any(&v324);
								if v325 {
									v488 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v316, splat((1i64 as i32) as u32)));
									v489 = fla((fp as u64).wrapping_add(24320), 4);
									v491 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v291.0[r], v324.0[r])));
									{ let v = v491; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v324, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v493 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r))));
									v494 = mul_r(splat(2u32 as u32), v488);
									v498 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v494.0[r], v324.0[r])));
									v499 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v493.0[r], v498.0[r], v322.0[r])));
									v500 = bsl_r(v324, v499, v322);
									v501 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r))));
									v502 = add_r(v494, splat(1u32 as u32));
									v506 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v502.0[r], v324.0[r])));
									v507 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v501.0[r], v506.0[r], v321.0[r])));
									v508 = bsl_r(v324, v507, v321);
									(v511, v512) = (v508, v500);
									break 'b73;
								} else {
									(v511, v512) = (v321, v322);
									break 'b73;
								}
							}
							if v325 {
								v514 = add_r(v291, splat(v73 as u32));
								(v290, v291, v292, v293, v294) = (v324, v514, v323, v511, v512);
								continue 'l46;
							} else {
								(v136, v137) = (v512, v511);
								break 'b14;
							}
						}
					} else {
						(v136, v137) = (v294, v293);
						break 'b14;
					}
				} else {
					(v136, v137) = (v294, v293);
					break 'b14;
				}
			}
		} else {
			(v136, v137) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v518 = mul_r(splat((2i64 as i32) as u32), v107);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(v518), splat64(4u64 as u64))), v19, v136);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v518, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v19, v137);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(16) as *mut R<1>).write_unaligned(v19);
	(st.add(80) as *mut u32).write_unaligned(v73);
	(st.add(96) as *mut u32).write_unaligned(v110);
	(st.add(112) as *mut R<1>).write_unaligned(v112);
	(st.add(176) as *mut R<1>).write_unaligned(v113);
	(st.add(240) as *mut R<1>).write_unaligned(v121);
	(st.add(304) as *mut R<1>).write_unaligned(v126);
	(st.add(368) as *mut R<1>).write_unaligned(v128);
	(st.add(432) as *mut bool).write_unaligned(v129);
	(st.add(448) as *mut R<1>).write_unaligned(v136);
	(st.add(512) as *mut R<1>).write_unaligned(v137);
	return 1;
}

