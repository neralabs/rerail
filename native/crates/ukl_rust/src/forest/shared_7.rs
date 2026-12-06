//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `updatePartitionNumbersBatchKernel`'s chunk of every lane.
pub(super) unsafe fn ia83c4fb5e0f8607d(cx: Cx) {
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
	let mut v169: u32;
	let mut v178: u32;
	let mut v179: u32;
	let mut v181: u32;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v162: u32;
	let mut v195: R<2>;
	let mut v218: R<2>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: u16;
	let mut v222: i32;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v230: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v246: R<2>;
	let mut v260: R<4>;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v267: R<4>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v274: R<4>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v296: R<2>;
	let mut v309: R<2>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v322: R<2>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v343: R<2>;
	let mut v344: u32;
	let mut v345: u32;
	let mut v346: R<2>;
	let mut v347: u32;
	let mut v348: u32;
	let mut v350: u32;
	let mut v336: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v362: R<2>;
	let mut v405: u32;
	let mut v363: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v409: bool;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<4>;
	let mut v378: R<4>;
	let mut v380: R<4>;
	let mut v382: R<4>;
	let mut v384: R<2>;
	let mut v388: R<2>;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v421: u64;
	let mut v425: R<2>;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 2]);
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
				v149 = splat(words2(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-3)))))[0]);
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
									v169 = (((v126.wrapping_add((((v156.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v169.wrapping_shr(((v156 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										(v178, v179) = (0u32, 0u32);
										break 'b26;
									}
								} else {
									(v178, v179) = (0u32, 0u32);
									break 'b26;
								}
							}
							'l26: loop {
								'b32: {
									v181 = v156.wrapping_mul(32u32).wrapping_add(v178);
									v182 = v93;
									v183 = add_r(splat(v181 as u32), v182);
									v184 = clt_r(v183, splat(v44 as u32));
									v185 = v184;
									v186 = bic_r(v2, v185);
									v189 = add64(splat64(v122 as u64), mul64(cat_w(v183, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64)));
									v190 = ld_i16(base_on(&v185, 0u64.wrapping_add((v122 as u64))), ix_on(v185, v183), 2);
									v193 = and_r(bsl_r(v186, splat(0u32 as u32), v190), splat(0xffff));
									if v158 {
										v195 = v193;
										v218 = v195;
										break 'b32;
									} else {
										v197 = mul_r(splat(2u32 as u32), v183);
										v201 = ld_u32(base_on(&v185, 0u64.wrapping_add((v147 as u64))), ix_on(v185, v197), 4);
										v203 = and_r(v184, ({ let w0 = words2(v201); let w1 = words2(splat(f32::from_bits(0u32).to_bits())); regs2(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
										v204 = v203;
										v205 = add_r(v197, splat(1u32 as u32));
										v209 = ld_u32(base_on(&v204, 0u64.wrapping_add((v147 as u64))), ix_on(v204, v205), 4);
										v212 = and_r(v203, ({ let w0 = words2(v209); let w1 = words2(splat(f32::from_bits(0u32).to_bits())); regs2(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
										v213 = bic_r(v2, v212);
										v216 = bsl_r(v213, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
										v218 = v216;
										break 'b32;
									}
								}
								'b37: {
									v219 = and_r(v218, splat(0xffff));
									v220 = v219;
									v221 = ((-1i64 as i32) as u16);
									v222 = (v221 as i32);
									v225 = and_r(v184, cne_r(v220, splat(v222 as u32)));
									v226 = any(&v225);
									if v226 {
										v230 = add64(splat64(v142 as u64), mul64(cat_w(v219, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
										v231 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v225, v219), 8);
										v232 = ceq_r(v231, splat((-1i64 as i32) as u32));
										v233 = v232;
										v234 = bic_r(v225, v233);
										v235 = add64(v230, splat64(4u64 as u64));
										v236 = ld_u32(base_on(&v234, 0u64.wrapping_add((v142 as u64)).wrapping_add(4u64)), ix_on(v234, v219), 8);
										v239 = orr_r(v232, ceq_r(v236, splat((-1i64 as i32) as u32)));
										v240 = and_r(v225, v239);
										v241 = bic_r(v225, v239);
										v242 = bsl_r(v240, splat(v221 as u32), v219);
										v243 = any(&v241);
										if v243 {
											'b44: {
												v260 = add64(splat64(v140 as u64), mul64(cat_w(v242, R([vdupq_n_u32(0); 2])), splat64(40u64 as u64)));
												v262 = ld_i16((0u64.wrapping_add((v140 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v241, v242), 40);
												v264 = ld_i16((0u64.wrapping_add((v140 as u64)).wrapping_add(6u64)) as *const u8, ix_on(v241, v242), 40);
												v265 = and_r(v264, splat(0xffff));
												v267 = mul64(sx64(v262), splat64(4u64 as u64));
												v269 = lda_u32(add64(splat64(v17 as u64), v267), v241);
												v271 = lda_u32(add64(splat64(v15 as u64), v267), v241);
												v274 = add64(splat64(v14 as u64), mul64(cat_w(v271, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v276 = lda_u32(add64(splat64(v16 as u64), v267), v241);
												v278 = i50178e4c936261ab(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v241, v274, and_r(v276, splat(0xffff)), v183);
												v280 = ceq_r(v269, splat(1u32 as u32));
												v281 = bic_r(v241, v280);
												v282 = v278;
												v283 = v265;
												v285 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v282.0[r]), vreinterpretq_s32_u32(v283.0[r])))), splat(1));
												v286 = any(&v281);
												if v286 {
													'b46: {
														v290 = ceq_r(v269, splat(2u32 as u32));
														v291 = and_r(v281, v290);
														v292 = bic_r(v281, v290);
														v293 = any(&v291);
														if v293 {
															v309 = ld_u32((0u64.wrapping_add((v140 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v291, v242), 40);
															v313 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v309, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v314 = v278;
															v315 = clt_r(v314, splat(512u32 as u32));
															v316 = v315;
															v317 = and_r(v291, v316);
															v322 = lda_u32(add64(v313, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v314.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v317);
															v329 = and_r(ceq_r(and_r(v315, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v322.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v314, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 2])), splat(1));
															v332 = v329;
															break 'b46;
														} else {
															v332 = splat(v40 as u32);
															break 'b46;
														}
													}
													v336 = bsl_r(v281, bsl_r(v292, and_r(cne_r(v282, v283), splat(1)), v332), v285);
													v296 = v336;
													break 'b44;
												} else {
													v296 = v285;
													break 'b44;
												}
											}
											v299 = cne_r(and_r(v296, splat(0xffff)), R([vdupq_n_u32(0); 2]));
											v300 = and_r(v241, v299);
											v301 = bic_r(v241, v299);
											v302 = ld_u32(base_on(&v300, 0u64.wrapping_add((v142 as u64)).wrapping_add(4u64)), ix_on(v300, v219), 8);
											v303 = ld_u32(base_on(&v301, 0u64.wrapping_add((v142 as u64))), ix_on(v301, v219), 8);
											v306 = bsl_r(v241, and_r(bsl_r(v301, v303, v302), splat(0xffff)), v242);
											v246 = v306;
											break 'b37;
										} else {
											v246 = v242;
											break 'b37;
										}
									} else {
										v246 = v219;
										break 'b37;
									}
								}
								'b45: {
									v247 = v246;
									v249 = and_r(v184, cne_r(v247, v220));
									v250 = cne_r(v247, splat(v222 as u32));
									v251 = and_r(v249, v250);
									v255 = and_r(v184, cne_r(v247, v193));
									v256 = any(&v255);
									if v256 {
										{ let i = words2(v183); stj_u16(v255, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v246.0[r])))))), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
										break 'b45;
									} else {
										break 'b45;
									}
								}
								'b51: {
									v343 = and_r(v184, v250);
									v344 = bits(&v343) as u32;
									v345 = (v179 | v344);
									v346 = v251;
									v347 = bits(&v346) as u32;
									v348 = (v347.count_ones() as u32);
									v350 = (((v348 as u16)) as u32);
									if ((v350 != 0u32)) {
										'b52: {
											v354 = ceq_r(v182, splat(0u32 as u32));
											v355 = any(&v354);
											if v355 {
												v358 = { let b = bits(&v354); let x = (v350 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v128 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v359 = bsl_r(v354, v358, splat(0u32 as u32));
												v362 = v359;
												break 'b52;
											} else {
												v362 = splat(0u32 as u32);
												break 'b52;
											}
										}
										v363 = splat(words2(v362)[0]);
										v367 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v347 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v182.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										v368 = and_r(v367, splat(0xffff));
										v369 = any(&v346);
										if v369 {
											v373 = ld_u8((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v346, v246), 1);
											v374 = v373;
											v375 = fla((cx.fp as u64).wrapping_add(26368), 16);
											zrob((cx.fp as u64).wrapping_add(26368), &v346, 16);
											{ let i = words2(iota(0)); stj_u32(v346, v183, |j| (((cx.fp as u64).wrapping_add(26368)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v378 = fla((cx.fp as u64).wrapping_add(26372), 16);
											{ let i = words2(iota(0)); stj_u16(v346, v246, |j| (((cx.fp as u64).wrapping_add(26372)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v380 = fla((cx.fp as u64).wrapping_add(26374), 16);
											{ let i = words2(iota(0)); stj_u16(v346, v374, |j| (((cx.fp as u64).wrapping_add(26374)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v382 = fla((cx.fp as u64).wrapping_add(26376), 16);
											zro(at((cx.fp as u64).wrapping_add(26376), iota(0), 16), &v346, 8);
											v384 = mul_r(splat(2u32 as u32), v183);
											v388 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v346, v384), 4);
											{ let i = words2(iota(0)); stj_u32(v346, v388, |j| (((cx.fp as u64).wrapping_add(26376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v390 = fla((cx.fp as u64).wrapping_add(26380), 16);
											v391 = add_r(v384, splat(1u32 as u32));
											v395 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v346, v391), 4);
											{ let i = words2(iota(0)); stj_u32(v346, v395, |j| (((cx.fp as u64).wrapping_add(26380)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v398 = add_r(v363, v368);
											cpy(at(0u64.wrapping_add((v132 as u64)), v398, 16), at((cx.fp as u64).wrapping_add(26368), iota(0), 16), &v346, 16);
											break 'b51;
										} else {
											break 'b51;
										}
									} else {
										break 'b51;
									}
								}
								v405 = v178.wrapping_add(8u32);
								if ((v405 < 32u32)) {
									(v178, v179) = (v405, v345);
									continue 'l26;
								} else {
									'b59: {
										v409 = (v345 == 0u32);
										if v409 {
											v411 = ceq_r(v182, splat(0u32 as u32));
											v414 = v411;
											break 'b59;
										} else {
											v414 = splat(if v409 { u32::MAX } else { 0 });
											break 'b59;
										}
									}
									v415 = v414;
									v416 = any(&v415);
									if v416 {
										v421 = v126.wrapping_add((((v156.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
										{ let b = bits(&v415); let xs = words2(splat(((!1u32.wrapping_shl(((v156 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v421 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
										break 'b27;
									} else {
										break 'b27;
									}
								}
							}
						}
						v162 = v156.wrapping_add(v150);
						if ((v162 < v152)) {
							v156 = v162;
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

/// `countFlatTreesBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn iad3973409b6c883f(cx: Cx, k: R<2>) {
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v71: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v75: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v103: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v133: bool;
	let mut v125: bool;
	let mut v458: u64;
	let mut v136: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: bool;
	let mut v151: u64;
	let mut v152: i16;
	let mut v157: u64;
	let mut v158: i16;
	let mut v191: u64;
	let mut v193: u32;
	let mut v200: u32;
	let mut v201: u32;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v163: u64;
	let mut v164: i32;
	let mut v165: u64;
	let mut v166: i32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v211: u8;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u8;
	let mut v215: u32;
	let mut v171: u64;
	let mut v172: i32;
	let mut v173: u64;
	let mut v174: i32;
	let mut v225: u64;
	let mut v229: i16;
	let mut v233: u32;
	let mut v179: u64;
	let mut v180: i32;
	let mut v181: u64;
	let mut v182: i32;
	let mut v218: bool;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v247: u32;
	let mut v351: u64;
	let mut v352: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v223: bool;
	let mut v252: u32;
	let mut v255: u32;
	let mut v356: u64;
	let mut v357: i16;
	let mut v372: bool;
	let mut v373: u32;
	let mut v244: bool;
	let mut v258: u64;
	let mut v259: u32;
	let mut v364: u64;
	let mut v365: i16;
	let mut v366: u32;
	let mut v368: u32;
	let mut v262: i16;
	let mut v277: bool;
	let mut v278: u32;
	let mut v375: u32;
	let mut v376: i16;
	let mut v378: u32;
	let mut v381: u64;
	let mut v382: u64;
	let mut v384: u64;
	let mut v385: u32;
	let mut v427: u64;
	let mut v431: u64;
	let mut v436: u32;
	let mut v438: u32;
	let mut v269: u64;
	let mut v270: i16;
	let mut v271: u32;
	let mut v273: u32;
	let mut v390: u64;
	let mut v391: i16;
	let mut v280: u32;
	let mut v281: i16;
	let mut v283: u32;
	let mut v286: u64;
	let mut v287: u64;
	let mut v289: u64;
	let mut v290: u32;
	let mut v332: u64;
	let mut v336: u64;
	let mut v341: u32;
	let mut v343: u32;
	let mut v396: u64;
	let mut v397: i16;
	let mut v295: u64;
	let mut v296: i16;
	let mut v402: u64;
	let mut v403: i32;
	let mut v404: u64;
	let mut v405: i32;
	let mut v301: u64;
	let mut v302: i16;
	let mut v410: u64;
	let mut v411: i32;
	let mut v412: u64;
	let mut v413: i32;
	let mut v307: u64;
	let mut v308: i32;
	let mut v309: u64;
	let mut v310: i32;
	let mut v418: u64;
	let mut v419: i32;
	let mut v420: u64;
	let mut v421: i32;
	let mut v315: u64;
	let mut v316: i32;
	let mut v317: u64;
	let mut v318: i32;
	let mut v323: u64;
	let mut v324: i32;
	let mut v325: u64;
	let mut v326: i32;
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
		v15 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v20 = (cx.tg as u64).wrapping_add(0);
		v21 = (cx.tg as u64).wrapping_add(128);
		v22 = (cx.tg as u64).wrapping_add(160);
		v36 = (((v7 as u64)) as *const u32).read_unaligned();
		v38 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v14 != 0)) {
			v43 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v47 = (((v14.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v43 >= v47)) {
				return;
			} else {
				v52 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v57 = (((v14.wrapping_add((((v15.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v52 >= v57)) {
					return;
				} else {
					v61 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v66 = (((v14.wrapping_add((((v15.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v61 >= v66)) {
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
	v71 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v71 >= v36)) {
		return;
	} else {
		'b14: {
			v75 = (v71 as u64);
			v77 = v9.wrapping_add(v75.wrapping_mul(28u64));
			v78 = (cx.fp as u64).wrapping_add(10496);
			core::ptr::write_bytes((v78 as u64) as *mut u8, 0, 32);
			(((v78 as u64)) as *mut u32).write_unaligned(0u32);
			v81 = (cx.fp as u64).wrapping_add(10500);
			(((v81 as u64)) as *mut u32).write_unaligned(0u32);
			v83 = (cx.fp as u64).wrapping_add(10504);
			(((v83 as u64)) as *mut u32).write_unaligned(0u32);
			v85 = (cx.fp as u64).wrapping_add(10508);
			(((v85 as u64)) as *mut u32).write_unaligned(0u32);
			v87 = (cx.fp as u64).wrapping_add(10512);
			(((v87 as u64)) as *mut u32).write_unaligned(0u32);
			v89 = (cx.fp as u64).wrapping_add(10516);
			(((v89 as u64)) as *mut u32).write_unaligned(0u32);
			v91 = (cx.fp as u64).wrapping_add(10520);
			(((v91 as u64)) as *mut i32).write_unaligned((0i64 as i32));
			v93 = (cx.fp as u64).wrapping_add(10524);
			(((v93 as u64)) as *mut u32).write_unaligned(0u32);
			v96 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v97 = (v96 != 0u32);
			if v97 {
				v103 = v97;
				break 'b14;
			} else {
				v100 = (((v77 as u64)) as *const u32).read_unaligned();
				v101 = (v100 < v40);
				if v101 {
					v106 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 > 0u32);
					v103 = v107;
					break 'b14;
				} else {
					v103 = v101;
					break 'b14;
				}
			}
		}
		'b19: {
			if v103 {
				v114 = v103;
				break 'b19;
			} else {
				v111 = (((v77 as u64)) as *const u32).read_unaligned();
				v112 = (v111 > 31u32);
				v114 = v112;
				break 'b19;
			}
		}
		'b24: {
			if ((!v114)) {
				'b25: {
					v120 = v10.wrapping_add((((v71.wrapping_mul(v38) as u64)).wrapping_mul(8u64)));
					v121 = (((v77 as u64)) as *const u32).read_unaligned();
					v122 = (v121 > 0u32);
					if v122 {
						v129 = (((v120.wrapping_add(0u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v130 = (v129 > 0u32);
						v133 = v130;
						break 'b25;
					} else {
						v133 = v122;
						break 'b25;
					}
				}
				'b32: {
					if v133 {
						v136 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v139 = v11.wrapping_add((((v136 as u64)).wrapping_mul(40u64)));
						v140 = (cx.fp as u64).wrapping_add(18432);
						core::ptr::copy((v139 as u64) as *const u8, (v140 as u64) as *mut u8, 40);
						v142 = (cx.fp as u64).wrapping_add(18464);
						v143 = (((v142 as u64)) as *const u32).read_unaligned();
						if ((v143 == 0u32)) {
							v147 = false;
							break 'b32;
						} else {
							v151 = (cx.fp as u64).wrapping_add(18436);
							v152 = (((v151 as u64)) as *const i16).read_unaligned();
							if ((((v152 as i32)) < (0i64 as i32))) {
								v147 = false;
								break 'b32;
							} else {
								v157 = (cx.fp as u64).wrapping_add(18438);
								v158 = (((v157 as u64)) as *const i16).read_unaligned();
								if ((((v158 as i32)) < (0i64 as i32))) {
									v147 = false;
									break 'b32;
								} else {
									v163 = (cx.fp as u64).wrapping_add(18448);
									v164 = (((v163 as u64)) as *const i32).read_unaligned();
									v165 = (cx.fp as u64).wrapping_add(18460);
									v166 = (((v165 as u64)) as *const i32).read_unaligned();
									if ((v164.wrapping_add(v166) == (0i64 as i32))) {
										v147 = false;
										break 'b32;
									} else {
										v171 = (cx.fp as u64).wrapping_add(18440);
										v172 = (((v171 as u64)) as *const i32).read_unaligned();
										v173 = (cx.fp as u64).wrapping_add(18452);
										v174 = (((v173 as u64)) as *const i32).read_unaligned();
										if ((v172.wrapping_add(v174) == (0i64 as i32))) {
											v147 = false;
											break 'b32;
										} else {
											v179 = (cx.fp as u64).wrapping_add(18444);
											v180 = (((v179 as u64)) as *const i32).read_unaligned();
											v181 = (cx.fp as u64).wrapping_add(18456);
											v182 = (((v181 as u64)) as *const i32).read_unaligned();
											if ((v180.wrapping_add(v182) == (0i64 as i32))) {
												v147 = false;
												break 'b32;
											} else {
												v147 = true;
												break 'b32;
											}
										}
									}
								}
							}
						}
					} else {
						v147 = v133;
						break 'b32;
					}
				}
				if ((!v147)) {
					(((v85 as u64)) as *mut u32).write_unaligned(1u32);
					(((v93 as u64)) as *mut u32).write_unaligned(2147483648u32);
					break 'b24;
				} else {
					v191 = v20.wrapping_add(0u64);
					v193 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					(((v191 as u64)) as *mut u32).write_unaligned(v193);
					(((v21.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(((v22.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(v200, v201, v202, v203, v204) = (1u32, 0u32, 0u32, 0u32, 0u32);
					'l39: loop {
						'b52: {
							'b57: {
								v205 = v200.wrapping_sub(1u32);
								v206 = (v205 as u64);
								v209 = (((v20.wrapping_add(v206.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
								v211 = (((v21.wrapping_add(v206) as u64)) as *const u8).read_unaligned();
								v212 = (v211 as u32);
								v213 = v22.wrapping_add(v206);
								v214 = (((v213 as u64)) as *const u8).read_unaligned();
								v215 = (v214 as u32);
								if ((v215 == 0u32)) {
									v225 = (v209 as u64);
									v229 = (((v11.wrapping_add(v225.wrapping_mul(40u64)).wrapping_add(4u64) as u64)) as *const i16).read_unaligned();
									v233 = (((v8.wrapping_add((((v229 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v233 & 65535u32)) == 65535u32)) {
										(v218, v219, v220, v221, v222) = (false, v201, v203, v202, v204);
										break 'b52;
									} else {
										'b60: {
											v247 = v201.wrapping_add(1u32);
											if ((((v233.wrapping_shr(24u32 as u32) & 255u32)) == 2u32)) {
												v252 = v202.wrapping_add(1u32);
												v255 = v252;
												break 'b60;
											} else {
												v255 = v202;
												break 'b60;
											}
										}
										'b78: {
											(((v213 as u64)) as *mut u8).write_unaligned(1u8);
											v258 = v12.wrapping_add(v225.wrapping_mul(4u64));
											v259 = v212.wrapping_add(1u32);
											if ((v259 < v121)) {
												v262 = (((v258 as u64)) as *const i16).read_unaligned();
												if ((((v262 as i32)) >= (0i64 as i32))) {
													v269 = v120.wrapping_add((((v259 as u64)).wrapping_mul(8u64)));
													v270 = (((v258 as u64)) as *const i16).read_unaligned();
													v271 = (v270 as u32);
													v273 = (((v269.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v271 < v273)) {
														v280 = (((v269 as u64)) as *const u32).read_unaligned();
														v281 = (((v258 as u64)) as *const i16).read_unaligned();
														v283 = v280.wrapping_add(((v281 as u32)));
														v286 = v11.wrapping_add((((v283 as u64)).wrapping_mul(40u64)));
														v287 = (cx.fp as u64).wrapping_add(18432);
														core::ptr::copy((v286 as u64) as *const u8, (v287 as u64) as *mut u8, 40);
														v289 = (cx.fp as u64).wrapping_add(18464);
														v290 = (((v289 as u64)) as *const u32).read_unaligned();
														if ((v290 == 0u32)) {
															(v277, v278) = (false, v283);
															break 'b78;
														} else {
															v295 = (cx.fp as u64).wrapping_add(18436);
															v296 = (((v295 as u64)) as *const i16).read_unaligned();
															if ((((v296 as i32)) < (0i64 as i32))) {
																(v277, v278) = (false, v283);
																break 'b78;
															} else {
																v301 = (cx.fp as u64).wrapping_add(18438);
																v302 = (((v301 as u64)) as *const i16).read_unaligned();
																if ((((v302 as i32)) < (0i64 as i32))) {
																	(v277, v278) = (false, v283);
																	break 'b78;
																} else {
																	v307 = (cx.fp as u64).wrapping_add(18448);
																	v308 = (((v307 as u64)) as *const i32).read_unaligned();
																	v309 = (cx.fp as u64).wrapping_add(18460);
																	v310 = (((v309 as u64)) as *const i32).read_unaligned();
																	if ((v308.wrapping_add(v310) == (0i64 as i32))) {
																		(v277, v278) = (false, v283);
																		break 'b78;
																	} else {
																		v315 = (cx.fp as u64).wrapping_add(18440);
																		v316 = (((v315 as u64)) as *const i32).read_unaligned();
																		v317 = (cx.fp as u64).wrapping_add(18452);
																		v318 = (((v317 as u64)) as *const i32).read_unaligned();
																		if ((v316.wrapping_add(v318) == (0i64 as i32))) {
																			(v277, v278) = (false, v283);
																			break 'b78;
																		} else {
																			v323 = (cx.fp as u64).wrapping_add(18444);
																			v324 = (((v323 as u64)) as *const i32).read_unaligned();
																			v325 = (cx.fp as u64).wrapping_add(18456);
																			v326 = (((v325 as u64)) as *const i32).read_unaligned();
																			if ((v324.wrapping_add(v326) == (0i64 as i32))) {
																				(v277, v278) = (false, v283);
																				break 'b78;
																			} else {
																				(v277, v278) = (true, v283);
																				break 'b78;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v277, v278) = (false, 0u32);
														break 'b78;
													}
												} else {
													(v277, v278) = (false, 0u32);
													break 'b78;
												}
											} else {
												(v277, v278) = (false, 0u32);
												break 'b78;
											}
										}
										if v277 {
											v332 = (v200 as u64);
											(((v20.wrapping_add(v332.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v278);
											v336 = v21.wrapping_add(v332);
											(((v336 as u64)) as *mut u8).write_unaligned(((v259 as u8)));
											(((v22.wrapping_add(v332) as u64)) as *mut u8).write_unaligned(0u8);
											v341 = v200.wrapping_add(1u32);
											(v239, v240, v241, v242, v243) = (v341, v247, v255, v203, v204);
											break 'b57;
										} else {
											v343 = v203.wrapping_add(1u32);
											if ((v259 > v204)) {
												(v239, v240, v241, v242, v243) = (v200, v247, v255, v343, v259);
												break 'b57;
											} else {
												(v239, v240, v241, v242, v243) = (v200, v247, v255, v343, v204);
												break 'b57;
											}
										}
									}
								} else {
									if ((v215 == 1u32)) {
										'b63: {
											(((v213 as u64)) as *mut u8).write_unaligned(2u8);
											v351 = v12.wrapping_add((((v209 as u64)).wrapping_mul(4u64)));
											v352 = v212.wrapping_add(1u32);
											if ((v352 < v121)) {
												v356 = v351.wrapping_add(2u64);
												v357 = (((v356 as u64)) as *const i16).read_unaligned();
												if ((((v357 as i32)) >= (0i64 as i32))) {
													v364 = v120.wrapping_add((((v352 as u64)).wrapping_mul(8u64)));
													v365 = (((v356 as u64)) as *const i16).read_unaligned();
													v366 = (v365 as u32);
													v368 = (((v364.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v366 < v368)) {
														v375 = (((v364 as u64)) as *const u32).read_unaligned();
														v376 = (((v356 as u64)) as *const i16).read_unaligned();
														v378 = v375.wrapping_add(((v376 as u32)));
														v381 = v11.wrapping_add((((v378 as u64)).wrapping_mul(40u64)));
														v382 = (cx.fp as u64).wrapping_add(18432);
														core::ptr::copy((v381 as u64) as *const u8, (v382 as u64) as *mut u8, 40);
														v384 = (cx.fp as u64).wrapping_add(18464);
														v385 = (((v384 as u64)) as *const u32).read_unaligned();
														if ((v385 == 0u32)) {
															(v372, v373) = (false, v378);
															break 'b63;
														} else {
															v390 = (cx.fp as u64).wrapping_add(18436);
															v391 = (((v390 as u64)) as *const i16).read_unaligned();
															if ((((v391 as i32)) < (0i64 as i32))) {
																(v372, v373) = (false, v378);
																break 'b63;
															} else {
																v396 = (cx.fp as u64).wrapping_add(18438);
																v397 = (((v396 as u64)) as *const i16).read_unaligned();
																if ((((v397 as i32)) < (0i64 as i32))) {
																	(v372, v373) = (false, v378);
																	break 'b63;
																} else {
																	v402 = (cx.fp as u64).wrapping_add(18448);
																	v403 = (((v402 as u64)) as *const i32).read_unaligned();
																	v404 = (cx.fp as u64).wrapping_add(18460);
																	v405 = (((v404 as u64)) as *const i32).read_unaligned();
																	if ((v403.wrapping_add(v405) == (0i64 as i32))) {
																		(v372, v373) = (false, v378);
																		break 'b63;
																	} else {
																		v410 = (cx.fp as u64).wrapping_add(18440);
																		v411 = (((v410 as u64)) as *const i32).read_unaligned();
																		v412 = (cx.fp as u64).wrapping_add(18452);
																		v413 = (((v412 as u64)) as *const i32).read_unaligned();
																		if ((v411.wrapping_add(v413) == (0i64 as i32))) {
																			(v372, v373) = (false, v378);
																			break 'b63;
																		} else {
																			v418 = (cx.fp as u64).wrapping_add(18444);
																			v419 = (((v418 as u64)) as *const i32).read_unaligned();
																			v420 = (cx.fp as u64).wrapping_add(18456);
																			v421 = (((v420 as u64)) as *const i32).read_unaligned();
																			if ((v419.wrapping_add(v421) == (0i64 as i32))) {
																				(v372, v373) = (false, v378);
																				break 'b63;
																			} else {
																				(v372, v373) = (true, v378);
																				break 'b63;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v372, v373) = (false, 0u32);
														break 'b63;
													}
												} else {
													(v372, v373) = (false, 0u32);
													break 'b63;
												}
											} else {
												(v372, v373) = (false, 0u32);
												break 'b63;
											}
										}
										if v372 {
											v427 = (v200 as u64);
											(((v20.wrapping_add(v427.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v373);
											v431 = v21.wrapping_add(v427);
											(((v431 as u64)) as *mut u8).write_unaligned(((v352 as u8)));
											(((v22.wrapping_add(v427) as u64)) as *mut u8).write_unaligned(0u8);
											v436 = v200.wrapping_add(1u32);
											(v239, v240, v241, v242, v243) = (v436, v201, v202, v203, v204);
											break 'b57;
										} else {
											v438 = v203.wrapping_add(1u32);
											if ((v352 > v204)) {
												(v239, v240, v241, v242, v243) = (v200, v201, v202, v438, v352);
												break 'b57;
											} else {
												(v239, v240, v241, v242, v243) = (v200, v201, v202, v438, v204);
												break 'b57;
											}
										}
									} else {
										(v239, v240, v241, v242, v243) = (v205, v201, v202, v203, v204);
										break 'b57;
									}
								}
							}
							v244 = any(&v6);
							if v244 {
								if ((v239 > 0u32)) {
									(v200, v201, v202, v203, v204) = (v239, v240, v241, v242, v243);
									continue 'l39;
								} else {
									(v218, v219, v220, v221, v222) = (true, v240, v242, v241, v243);
									break 'b52;
								}
							} else {
								(v218, v219, v220, v221, v222) = (true, v240, v242, v241, v243);
								break 'b52;
							}
						}
						v223 = any(&v6);
						if v223 {
							if v218 {
								(((v81 as u64)) as *mut u32).write_unaligned(v219);
								(((v85 as u64)) as *mut u32).write_unaligned(v220);
								(((v89 as u64)) as *mut u32).write_unaligned(v221);
								(((v93 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v222)));
								break 'b24;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
				}
			} else {
				break 'b24;
			}
		}
		v125 = any(&v6);
		if v125 {
			v458 = v13.wrapping_add(v75.wrapping_mul(32u64));
			core::ptr::copy((v78 as u64) as *const u8, (v458 as u64) as *mut u8, 32);
			return;
		} else {
			return;
		}
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn ibf405d364facf7ca(cx: Cx, st: *mut u8) -> u32 {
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

/// `clearBucketsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn ic46e0fc6891d56b5(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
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
	let mut v10: u64;
	let mut v11: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v89: u32;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: u32;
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
		v10 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v25 = (((v1 as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v29 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = (v10 != 0);
		if v32 {
			v34 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v38 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v34 >= v38)) {
				return 4294967295;
			} else {
				v43 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v48 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v43 >= v48)) {
					return 4294967295;
				} else {
					v52 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v57 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v52 >= v57)) {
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
	'b12: {
		v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v63 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v32 {
			v69 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v70 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v71 = v69.wrapping_mul(v70);
			v75 = v71;
			break 'b12;
		} else {
			v73 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v75 = v73;
			break 'b12;
		}
	}
	v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v76 >= v25)) {
		return 4294967295;
	} else {
		v80 = (v76 as u64);
		v81 = v80.wrapping_mul(28u64);
		v82 = v3.wrapping_add(v81);
		v84 = (((v82.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v84 != 0u32)) {
			return 4294967295;
		} else {
			v89 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v89 == 0u32)) {
				return 4294967295;
			} else {
				'b21: {
					v93 = (v63 == 0u32);
					if v93 {
						v95 = ceq_r(v62, splat(0u32 as u32));
						v98 = v95;
						break 'b21;
					} else {
						v98 = splat(if v93 { u32::MAX } else { 0 });
						break 'b21;
					}
				}
				'b24: {
					v99 = v98;
					v100 = and_r(v0, v99);
					v101 = any(&v100);
					if v101 {
						(((v9.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v110 = (((v5.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v110 == 0u32)) {
					return 4294967295;
				} else {
					v116 = (((v2.wrapping_add(v81).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v117 = (cx.fp as u64).wrapping_add(12032);
					core::ptr::write_bytes((v117 as u64) as *mut u8, 0, 12);
					core::ptr::write_bytes((v117 as u64) as *mut u8, 0, 8);
					(((v117 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v121 = (cx.fp as u64).wrapping_add(12036);
					(((v121 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v123 = (cx.fp as u64).wrapping_add(12040);
					(((v123 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v125 = v76.wrapping_mul(v29);
					v129 = v6.wrapping_add((((v125.wrapping_mul(v27) as u64)).wrapping_mul(12u64)));
					v130 = (v125 as u64);
					v132 = v7.wrapping_add(v130.wrapping_mul(12u64));
					v136 = v8.wrapping_add((((v125.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
					v138 = v4.wrapping_add(v130.wrapping_mul(2u64));
					v139 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v140 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v139.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v142 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v139, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
					if ((v63 < v110)) {
						v145 = v63;
						(st.add(16) as *mut R<2>).write_unaligned(v0);
						(st.add(48) as *mut u32).write_unaligned(v31);
						(st.add(64) as *mut u32).write_unaligned(v75);
						(st.add(80) as *mut u32).write_unaligned(v110);
						(st.add(96) as *mut u32).write_unaligned(v116);
						(st.add(112) as *mut u64).write_unaligned(v117);
						(st.add(128) as *mut u64).write_unaligned(v129);
						(st.add(144) as *mut u64).write_unaligned(v132);
						(st.add(160) as *mut u64).write_unaligned(v136);
						(st.add(176) as *mut u64).write_unaligned(v138);
						(st.add(192) as *mut R<2>).write_unaligned(v140);
						(st.add(224) as *mut R<2>).write_unaligned(v142);
						(st.add(256) as *mut u32).write_unaligned(v145);
						return 1;
					} else {
						return 4294967295;
					}
				}
			}
		}
	}
}

/// `clearBucketsBatchKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn ic592d5e887a442c6(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i47c0983f784e008c(cx, st),
		1 => i55022bbf96538d67(cx, st),
		2 => i5dabced0c724e3ac(cx, st),
		3 => i2681eb86964458ff(cx, st),
		_ => 4294967295,
	}
}

/// `categoricalBucketsKernel`'s chunk of some lanes.
pub(super) unsafe fn ic6cb2284e191a486(cx: Cx, k: R<2>) {
	let mut v1: R<2>;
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
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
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
		v52 = mul64(cat_w(v44, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v54 = ld_u32((0u64.wrapping_add((v3 as u64))) as *const u8, ix_on(v48, v44), 4);
		v55 = add64(splat64(v5 as u64), v52);
		v57 = clt_r(v54, splat(v13 as u32));
		v58 = bic_r(v48, v57);
		v59 = bsl_r(v58, splat(v13 as u32), v54);
		v63 = ld_u32((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v48, v59), 4);
		stj_u32(v48, v63, |j| ((0u64.wrapping_add((v5 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
		return;
	} else {
		return;
	}
}

/// `predictForestKernel`'s region 1 (Split(647, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn ic9b84c62728a2872(cx: Cx, st: *mut u8) -> u32 {
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v13: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v653: R<2>;
	let mut v654: bool;
	let mut v656: R<2>;
	let mut v661: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v670: u32;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v690: R<2>;
	let mut v695: R<2>;
	let mut v675: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v706: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 2]);
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v66 = (st.add(320) as *const u32).read_unaligned();
	v105 = (st.add(336) as *const u32).read_unaligned();
	v107 = (st.add(352) as *const R<2>).read_unaligned();
	v108 = (st.add(384) as *const R<2>).read_unaligned();
	v116 = (st.add(416) as *const R<2>).read_unaligned();
	v117 = (st.add(448) as *const R<2>).read_unaligned();
	v118 = (st.add(480) as *const R<2>).read_unaligned();
	v119 = (st.add(512) as *const bool).read_unaligned();
	v125 = (st.add(528) as *const R<2>).read_unaligned();
	v126 = (st.add(560) as *const R<2>).read_unaligned();
	if ((v66 == 1u32)) {
		if v119 {
			v656 = mul_r(splat(2u32 as u32), v116);
			{ let i = words2(v656); stj_u32(v118, v125, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v661 = add_r(v656, splat(1u32 as u32));
			{ let i = words2(v661); stj_u32(v118, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
							v679 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v653, v675), 4);
							v680 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v671.0[r], v679.0[r])));
							v681 = add_r(v675, splat(1u32 as u32));
							v685 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v653, v681), 4);
							v686 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v672.0[r], v685.0[r])));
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
			{ let i = words2(v690); stj_u32(v653, v688, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v695 = add_r(v690, splat(1u32 as u32));
			{ let i = words2(v695); stj_u32(v653, v689, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `rootWeightsBatchKernel`'s chunk of some lanes: its next region.
pub(super) unsafe fn icbaf90760b54556d(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i1301b11448e0c4ce(cx, k, st),
		1 => i5b64d11016973c19(cx, k, st),
		_ => 4294967295,
	}
}

/// `clearBucketsBatchKernel`'s region 1 (Join(27)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn icdf0de183bd7da7b(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let mut v0: R<2>;
	let mut v31: u32;
	let mut v75: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: u32;
	let mut v62: R<2>;
	let mut v149: u16;
	let mut v150: u32;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v160: u64;
	let mut v167: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v0 = (st.add(16) as *const R<2>).read_unaligned();
	v31 = (st.add(48) as *const u32).read_unaligned();
	v75 = (st.add(64) as *const u32).read_unaligned();
	v110 = (st.add(80) as *const u32).read_unaligned();
	v116 = (st.add(96) as *const u32).read_unaligned();
	v117 = (st.add(112) as *const u64).read_unaligned();
	v129 = (st.add(128) as *const u64).read_unaligned();
	v132 = (st.add(144) as *const u64).read_unaligned();
	v136 = (st.add(160) as *const u64).read_unaligned();
	v138 = (st.add(176) as *const u64).read_unaligned();
	v140 = (st.add(192) as *const R<2>).read_unaligned();
	v142 = (st.add(224) as *const R<2>).read_unaligned();
	v145 = (st.add(256) as *const u32).read_unaligned();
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
		v173 = add64(splat64(v167 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v174 = ld_u32(base_on(&v170, 0u64.wrapping_add((v167 as u64))), ix_on(v170, v140), 4);
		v177 = and_r(v168, cne_r(and_r(v174, v142), splat(0u32 as u32)));
		v178 = v177;
		v179 = and_r(v0, v178);
		v180 = any(&v179);
		if v180 {
			v183 = add_r(splat(v150.wrapping_mul(v116) as u32), v62);
			cpy(at(0u64.wrapping_add((v129 as u64)), v183, 12), [(v117 as u64); 8], &v179, 12);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	(st.add(16) as *mut R<2>).write_unaligned(v0);
	(st.add(48) as *mut u32).write_unaligned(v31);
	(st.add(64) as *mut u32).write_unaligned(v75);
	(st.add(80) as *mut u32).write_unaligned(v110);
	(st.add(96) as *mut u32).write_unaligned(v116);
	(st.add(112) as *mut u64).write_unaligned(v117);
	(st.add(128) as *mut u64).write_unaligned(v129);
	(st.add(144) as *mut u64).write_unaligned(v132);
	(st.add(160) as *mut u64).write_unaligned(v136);
	(st.add(176) as *mut u64).write_unaligned(v138);
	(st.add(192) as *mut R<2>).write_unaligned(v140);
	(st.add(224) as *mut R<2>).write_unaligned(v142);
	(st.add(256) as *mut u32).write_unaligned(v145);
	(st.add(272) as *mut R<4>).write_unaligned(v173);
	(st.add(336) as *mut R<2>).write_unaligned(v177);
	return 2;
}

/// `emitFlatTreesBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn icf0f53ae3c43fe8e(cx: Cx, k: R<2>) {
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
		v84 = (cx.fp as u64).wrapping_add(14080);
		v85 = (v80 as u64);
		v87 = v15.wrapping_add(v85.wrapping_mul(32u64));
		core::ptr::copy((v87 as u64) as *const u8, (v84 as u64) as *mut u8, 32);
		v89 = (cx.fp as u64).wrapping_add(14108);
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
			v107 = (cx.fp as u64).wrapping_add(14088);
			v108 = (((v107 as u64)) as *const u32).read_unaligned();
			v109 = v108.wrapping_sub(v102);
			v110 = (cx.fp as u64).wrapping_add(14096);
			v111 = (((v110 as u64)) as *const u32).read_unaligned();
			v112 = v111.wrapping_sub(v104);
			v113 = (cx.fp as u64).wrapping_add(14084);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			if ((v114 == 0u32)) {
				v117 = (cx.fp as u64).wrapping_add(17152);
				v119 = v10.wrapping_add(v85.wrapping_mul(12u64));
				core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 12);
				v121 = (((v117 as u64)) as *const i32).read_unaligned();
				v123 = (((v121 as f32)) * f32::from_bits(813694976u32));
				v124 = (cx.fp as u64).wrapping_add(17156);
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
				v150 = (cx.fp as u64).wrapping_add(17152);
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
								v191 = (cx.fp as u64).wrapping_add(20992);
								v192 = (v179 as u64);
								v194 = v12.wrapping_add(v192.wrapping_mul(40u64));
								core::ptr::copy((v194 as u64) as *const u8, (v191 as u64) as *mut u8, 40);
								v196 = (cx.fp as u64).wrapping_add(20996);
								v197 = (((v196 as u64)) as *const i16).read_unaligned();
								v201 = (((v8.wrapping_add((((v197 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v203 = (((v201 & 65535u32)) as u16);
								v206 = (((v201.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v209 = (((v201.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v210 = (cx.fp as u64).wrapping_add(20998);
								v211 = (((v210 as u64)) as *const i16).read_unaligned();
								v212 = (v211 as u32);
								if ((((v209 as u32)) == 2u32)) {
									'b30: {
										v225 = v112.wrapping_add(v171);
										v226 = (((v110 as u64)) as *const u32).read_unaligned();
										v228 = v226.wrapping_add(v171).wrapping_mul(16u32);
										v229 = (cx.fp as u64).wrapping_add(23808);
										v230 = (cx.fp as u64).wrapping_add(21028);
										v231 = (((v230 as u64)) as *const u32).read_unaligned();
										(((v229 as u64)) as *mut u32).write_unaligned(v231.wrapping_mul(16u32));
										v234 = (cx.fp as u64).wrapping_add(24064);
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
								v243 = (cx.fp as u64).wrapping_add(23808);
								v244 = (((v84 as u64)) as *const u32).read_unaligned();
								(((v243 as u64)) as *mut u32).write_unaligned(v244.wrapping_add(v172));
								v247 = (cx.fp as u64).wrapping_add(24064);
								(((v247 as u64)) as *mut i32).write_unaligned(((v106.wrapping_add(v172) as i32)));
								v251 = (cx.fp as u64).wrapping_add(24320);
								core::ptr::write_bytes((v251 as u64) as *mut u8, 0, 16);
								(((v251 as u64)) as *mut u16).write_unaligned(v203);
								v254 = (cx.fp as u64).wrapping_add(24322);
								(((v254 as u64)) as *mut u8).write_unaligned(v206);
								v256 = (cx.fp as u64).wrapping_add(24323);
								(((v256 as u64)) as *mut u8).write_unaligned(v209);
								v258 = (cx.fp as u64).wrapping_add(24324);
								(((v258 as u64)) as *mut u32).write_unaligned(v240);
								v260 = (cx.fp as u64).wrapping_add(24328);
								(((v260 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v262 = (cx.fp as u64).wrapping_add(24332);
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
									v306 = (cx.fp as u64).wrapping_add(24832);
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
								v320 = (cx.fp as u64).wrapping_add(24832);
								v322 = v14.wrapping_add(v192.wrapping_mul(4u64));
								core::ptr::copy((v322 as u64) as *const u8, (v320 as u64) as *mut u8, 4);
								v324 = v182.wrapping_add(1u32);
								if ((v324 < v158)) {
									v343 = (((v320 as u64)) as *const i16).read_unaligned();
									if ((((v343 as i32)) >= (0i64 as i32))) {
										v348 = (cx.fp as u64).wrapping_add(25600);
										v351 = v157.wrapping_add((((v324 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v351 as u64) as *const u8, (v348 as u64) as *mut u8, 8);
										v353 = (((v320 as u64)) as *const i16).read_unaligned();
										v354 = (v353 as u32);
										v355 = (cx.fp as u64).wrapping_add(25604);
										v356 = (((v355 as u64)) as *const u32).read_unaligned();
										if ((v354 < v356)) {
											v363 = (((v348 as u64)) as *const u32).read_unaligned();
											v364 = (((v320 as u64)) as *const i16).read_unaligned();
											v366 = v363.wrapping_add(((v364 as u32)));
											v369 = v12.wrapping_add((((v366 as u64)).wrapping_mul(40u64)));
											v370 = (cx.fp as u64).wrapping_add(27648);
											core::ptr::copy((v369 as u64) as *const u8, (v370 as u64) as *mut u8, 40);
											v372 = (cx.fp as u64).wrapping_add(27680);
											v373 = (((v372 as u64)) as *const u32).read_unaligned();
											if ((v373 == 0u32)) {
												(v360, v361) = (false, v366);
												break 'b60;
											} else {
												v378 = (cx.fp as u64).wrapping_add(27652);
												v379 = (((v378 as u64)) as *const i16).read_unaligned();
												if ((((v379 as i32)) < (0i64 as i32))) {
													(v360, v361) = (false, v366);
													break 'b60;
												} else {
													v384 = (cx.fp as u64).wrapping_add(27654);
													v385 = (((v384 as u64)) as *const i16).read_unaligned();
													if ((((v385 as i32)) < (0i64 as i32))) {
														(v360, v361) = (false, v366);
														break 'b60;
													} else {
														v390 = any(&v6);
														if v390 {
															v392 = (cx.fp as u64).wrapping_add(27664);
															v393 = (((v392 as u64)) as *const i32).read_unaligned();
															v394 = (cx.fp as u64).wrapping_add(27676);
															v395 = (((v394 as u64)) as *const i32).read_unaligned();
															if ((v393.wrapping_add(v395) == (0i64 as i32))) {
																(v360, v361) = (false, v366);
																break 'b60;
															} else {
																if v390 {
																	v402 = (cx.fp as u64).wrapping_add(27656);
																	v403 = (((v402 as u64)) as *const i32).read_unaligned();
																	v404 = (cx.fp as u64).wrapping_add(27668);
																	v405 = (((v404 as u64)) as *const i32).read_unaligned();
																	if ((v403.wrapping_add(v405) == (0i64 as i32))) {
																		(v360, v361) = (false, v366);
																		break 'b60;
																	} else {
																		v411 = (cx.fp as u64).wrapping_add(27660);
																		v412 = (((v411 as u64)) as *const i32).read_unaligned();
																		v413 = (cx.fp as u64).wrapping_add(27672);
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
								v436 = (cx.fp as u64).wrapping_add(21000);
								v437 = (((v436 as u64)) as *const i32).read_unaligned();
								v439 = (((v437 as f32)) * f32::from_bits(813694976u32));
								v440 = (cx.fp as u64).wrapping_add(21004);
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
									v468 = (cx.fp as u64).wrapping_add(20992);
									v469 = (v179 as u64);
									v471 = v12.wrapping_add(v469.wrapping_mul(40u64));
									core::ptr::copy((v471 as u64) as *const u8, (v468 as u64) as *mut u8, 40);
									v474 = (((v27.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
									(((v183 as u64)) as *mut u8).write_unaligned(2u8);
									v476 = (cx.fp as u64).wrapping_add(22528);
									v478 = v14.wrapping_add(v469.wrapping_mul(4u64));
									core::ptr::copy((v478 as u64) as *const u8, (v476 as u64) as *mut u8, 4);
									v480 = v182.wrapping_add(1u32);
									if ((v480 < v158)) {
										v484 = (cx.fp as u64).wrapping_add(22530);
										v485 = (((v484 as u64)) as *const i16).read_unaligned();
										if ((((v485 as i32)) >= (0i64 as i32))) {
											v490 = (cx.fp as u64).wrapping_add(23296);
											v493 = v157.wrapping_add((((v480 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v493 as u64) as *const u8, (v490 as u64) as *mut u8, 8);
											v495 = (((v484 as u64)) as *const i16).read_unaligned();
											v496 = (v495 as u32);
											v497 = (cx.fp as u64).wrapping_add(23300);
											v498 = (((v497 as u64)) as *const u32).read_unaligned();
											if ((v496 < v498)) {
												'b61: {
													v506 = (((v490 as u64)) as *const u32).read_unaligned();
													v507 = (((v484 as u64)) as *const i16).read_unaligned();
													v509 = v506.wrapping_add(((v507 as u32)));
													v512 = v12.wrapping_add((((v509 as u64)).wrapping_mul(40u64)));
													v513 = (cx.fp as u64).wrapping_add(27648);
													core::ptr::copy((v512 as u64) as *const u8, (v513 as u64) as *mut u8, 40);
													v515 = (cx.fp as u64).wrapping_add(27680);
													v516 = (((v515 as u64)) as *const u32).read_unaligned();
													if ((v516 == 0u32)) {
														v540 = false;
														break 'b61;
													} else {
														v521 = (cx.fp as u64).wrapping_add(27652);
														v522 = (((v521 as u64)) as *const i16).read_unaligned();
														if ((((v522 as i32)) < (0i64 as i32))) {
															v540 = false;
															break 'b61;
														} else {
															v527 = (cx.fp as u64).wrapping_add(27654);
															v528 = (((v527 as u64)) as *const i16).read_unaligned();
															if ((((v528 as i32)) < (0i64 as i32))) {
																v540 = false;
																break 'b61;
															} else {
																v533 = (cx.fp as u64).wrapping_add(27664);
																v534 = (((v533 as u64)) as *const i32).read_unaligned();
																v535 = (cx.fp as u64).wrapping_add(27676);
																v536 = (((v535 as u64)) as *const i32).read_unaligned();
																if ((v534.wrapping_add(v536) == (0i64 as i32))) {
																	v540 = false;
																	break 'b61;
																} else {
																	v544 = (cx.fp as u64).wrapping_add(27656);
																	v545 = (((v544 as u64)) as *const i32).read_unaligned();
																	v546 = (cx.fp as u64).wrapping_add(27668);
																	v547 = (((v546 as u64)) as *const i32).read_unaligned();
																	if ((v545.wrapping_add(v547) == (0i64 as i32))) {
																		v540 = false;
																		break 'b61;
																	} else {
																		v552 = (cx.fp as u64).wrapping_add(27660);
																		v553 = (((v552 as u64)) as *const i32).read_unaligned();
																		v554 = (cx.fp as u64).wrapping_add(27672);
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
									v577 = (cx.fp as u64).wrapping_add(23808);
									v578 = (cx.fp as u64).wrapping_add(21012);
									v579 = (((v578 as u64)) as *const i32).read_unaligned();
									(((v577 as u64)) as *mut f32).write_unaligned(((((v579 as f32)) * f32::from_bits(813694976u32))));
									v583 = (cx.fp as u64).wrapping_add(24064);
									v584 = (cx.fp as u64).wrapping_add(21016);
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

/// `predictForestKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn id0217e8d30d51bc9(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i23f60c1a19241d53(cx, st),
		1 => ic9b84c62728a2872(cx, st),
		_ => 4294967295,
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(529, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn idc19987e3e155f2f(cx: Cx, st: *mut u8) -> u32 {
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v19: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v538: R<2>;
	let mut v543: R<2>;
	let mut v550: R<4>;
	let mut v573: R<2>;
	let mut v554: u32;
	let mut v555: R<2>;
	let mut v574: R<2>;
	let mut v579: R<2>;
	let mut v582: R<4>;
	let mut v583: R<2>;
	let mut v558: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v591: u32;
	v19 = R([vdupq_n_u32(u32::MAX); 2]);
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v73 = (st.add(320) as *const u32).read_unaligned();
	v110 = (st.add(336) as *const u32).read_unaligned();
	v112 = (st.add(352) as *const R<2>).read_unaligned();
	v113 = (st.add(384) as *const R<2>).read_unaligned();
	v121 = (st.add(416) as *const R<2>).read_unaligned();
	v126 = (st.add(448) as *const R<2>).read_unaligned();
	v127 = (st.add(480) as *const R<2>).read_unaligned();
	v128 = (st.add(512) as *const bool).read_unaligned();
	v135 = (st.add(528) as *const R<2>).read_unaligned();
	v136 = (st.add(560) as *const R<2>).read_unaligned();
	if ((v73 == 1u32)) {
		if v128 {
			v538 = mul_r(splat(2u32 as u32), v121);
			{ let i = words2(v538); stj_u32(v127, v135, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v543 = add_r(v538, splat(1u32 as u32));
			{ let i = words2(v543); stj_u32(v127, v136, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v535 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v536 = any(&v535);
		if v536 {
			'b11: {
				v550 = fla((cx.fp as u64).wrapping_add(19200), 4);
				{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<2> = splat(f32::from_bits(0u32).to_bits()); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v535.0[r], v.0[r], o)); } }
				if v536 {
					if ((0u32 < v73)) {
						(v554, v555) = (0u32, splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v558 = mul_r(splat(2u32 as u32), add_r(splat(v554.wrapping_mul(v110) as u32), v112));
							v562 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v535, v558), 4);
							v563 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v555.0[r], v562.0[r])));
							v564 = add_r(v558, splat(1u32 as u32));
							v568 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v535, v564), 4);
							v569 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(4 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v569.0[r], v568.0[r]))); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v535.0[r], v.0[r], o)); } }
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
			{ let i = words2(v574); stj_u32(v535, v573, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v579 = add_r(v574, splat(1u32 as u32));
			v582 = add64(splat64(v32 as u64), mul64(cat_w(v579, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v583 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(4 * r))));
			{ let i = words2(v579); stj_u32(v535, v583, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `scanFlatTreesKernel`'s chunk of every lane.
pub(super) unsafe fn ie26dbbc80f610c83(cx: Cx) {
	let mut v0: R<2>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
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
		v0 = R([vdupq_n_u32(u32::MAX); 2]);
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

/// `predictForestKernel`'s chunk of some lanes: its next region.
pub(super) unsafe fn ie3a7b0fef847de2e(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i8e27df122ebbc8ed(cx, k, st),
		1 => i94f367a04b1da63d(cx, k, st),
		_ => 4294967295,
	}
}

/// `rowBucketsKernel`'s chunk of every lane.
pub(super) unsafe fn iead59f23016da283(cx: Cx) {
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
	let mut v61: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v123: u32;
	'b5: {
		v5 = R([vdupq_n_u32(u32::MAX); 2]);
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
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b16: {
			v63 = bsl_r(v60, { let w0 = words2(v56); let w1 = words2(splat(v25 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v65 = mul_r(bsl_r(v60, { let w0 = words2(v56); let w1 = words2(splat(v25 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(8u32 as u32));
			v68 = add64(splat64(v7 as u64), mul64(cat_w(v65, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v70 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v60, v65), 4);
			v72 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u8, ix_on(v60, v65), 4);
			v74 = clt_r(v63, v72);
			v75 = and_r(v60, v74);
			v76 = any(&v75);
			if v76 {
				v79 = mul_r(splat(32u32 as u32), v63);
				v80 = bsl_r(v75, { let w0 = words2(v79); let w1 = words2(v70); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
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
								v107 = i1c8324eaf245ec36(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v99, v68, v8, v9, v10, v11, v89);
								v109 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v106.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v110 = bic_r(v99, v109);
								v112 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v107.0[r], vreinterpretq_s32_u32(vandq_u32(v106.0[r], vdupq_n_u32(31))))));
								v118 = bsl_r(v99, orr_r(v88, bsl_r(v110, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v107.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 2]), v106).0[r], vdupq_n_u32(31))))))), v112)), v88);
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
			stj_u32(v60, v83, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

