//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `updatePartitionNumbersBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e4c4166110684e0(cx: Cx) {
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
	let mut v169: u32;
	let mut v178: u32;
	let mut v179: u32;
	let mut v181: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v162: u32;
	let mut v195: R<1>;
	let mut v218: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: u16;
	let mut v222: i32;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v260: R<2>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v267: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v274: R<2>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v296: R<1>;
	let mut v309: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v322: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v343: R<1>;
	let mut v344: u32;
	let mut v345: u32;
	let mut v346: R<1>;
	let mut v347: u32;
	let mut v348: u32;
	let mut v350: u32;
	let mut v336: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v405: u32;
	let mut v363: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v409: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<1>;
	let mut v388: R<1>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v421: u64;
	let mut v425: R<1>;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 1]);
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
				v149 = splat(words1(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-3)))))[0]);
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
									v189 = add64(splat64(v122 as u64), mul64(cat_w(v183, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
									v190 = ld_i16(base_on(&v185, 0u64.wrapping_add((v122 as u64))), ix_on(v185, v183), 2);
									v193 = and_r(bsl_r(v186, splat(0u32 as u32), v190), splat(0xffff));
									if v158 {
										v195 = v193;
										v218 = v195;
										break 'b32;
									} else {
										v197 = mul_r(splat(2u32 as u32), v183);
										v201 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v197.0[r], v185.0[r])));
										v203 = and_r(v184, ({ let w0 = words1(v201); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
										v204 = v203;
										v205 = add_r(v197, splat(1u32 as u32));
										v209 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v205.0[r], v204.0[r])));
										v212 = and_r(v203, ({ let w0 = words1(v209); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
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
										v230 = add64(splat64(v142 as u64), mul64(cat_w(v219, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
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
												v260 = add64(splat64(v140 as u64), mul64(cat_w(v242, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
												v262 = ld_i16((0u64.wrapping_add((v140 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v241, v242), 40);
												v264 = ld_i16((0u64.wrapping_add((v140 as u64)).wrapping_add(6u64)) as *const u8, ix_on(v241, v242), 40);
												v265 = and_r(v264, splat(0xffff));
												v267 = mul64(sx64(v262), splat64(4u64 as u64));
												v269 = lda_u32(add64(splat64(v17 as u64), v267), v241);
												v271 = lda_u32(add64(splat64(v15 as u64), v267), v241);
												v274 = add64(splat64(v14 as u64), mul64(cat_w(v271, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v276 = lda_u32(add64(splat64(v16 as u64), v267), v241);
												v278 = i7c7c91fcf00140ea(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v241, v274, and_r(v276, splat(0xffff)), v183);
												v280 = ceq_r(v269, splat(1u32 as u32));
												v281 = bic_r(v241, v280);
												v282 = v278;
												v283 = v265;
												v285 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v282.0[r]), vreinterpretq_s32_u32(v283.0[r])))), splat(1));
												v286 = any(&v281);
												if v286 {
													'b46: {
														v290 = ceq_r(v269, splat(2u32 as u32));
														v291 = and_r(v281, v290);
														v292 = bic_r(v281, v290);
														v293 = any(&v291);
														if v293 {
															v309 = ld_u32((0u64.wrapping_add((v140 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v291, v242), 40);
															v313 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v309, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v314 = v278;
															v315 = clt_r(v314, splat(512u32 as u32));
															v316 = v315;
															v317 = and_r(v291, v316);
															v322 = lda_u32(add64(v313, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v314.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v317);
															v329 = and_r(ceq_r(and_r(v315, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v322.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v314, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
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
											v299 = cne_r(and_r(v296, splat(0xffff)), R([vdupq_n_u32(0); 1]));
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
										{ let i = words1(v183); stj_u16(v255, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v246.0[r])))))), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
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
												v358 = { let b = bits(&v354); let x = (v350 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v128 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v359 = bsl_r(v354, v358, splat(0u32 as u32));
												v362 = v359;
												break 'b52;
											} else {
												v362 = splat(0u32 as u32);
												break 'b52;
											}
										}
										v363 = splat(words1(v362)[0]);
										v367 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v347 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v182.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										v368 = and_r(v367, splat(0xffff));
										v369 = any(&v346);
										if v369 {
											v373 = ld_u8((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v346, v246), 1);
											v374 = v373;
											v375 = fla((cx.fp as u64).wrapping_add(26368), 16);
											zrob((cx.fp as u64).wrapping_add(26368), &v346, 16);
											{ let i = words1(iota(0)); stj_u32(v346, v183, |j| (((cx.fp as u64).wrapping_add(26368)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v378 = fla((cx.fp as u64).wrapping_add(26372), 16);
											{ let i = words1(iota(0)); stj_u16(v346, v246, |j| (((cx.fp as u64).wrapping_add(26372)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v380 = fla((cx.fp as u64).wrapping_add(26374), 16);
											{ let i = words1(iota(0)); stj_u16(v346, v374, |j| (((cx.fp as u64).wrapping_add(26374)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v382 = fla((cx.fp as u64).wrapping_add(26376), 16);
											zro(at((cx.fp as u64).wrapping_add(26376), iota(0), 16), &v346, 8);
											v384 = mul_r(splat(2u32 as u32), v183);
											v388 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v384.0[r], v346.0[r])));
											{ let i = words1(iota(0)); stj_u32(v346, v388, |j| (((cx.fp as u64).wrapping_add(26376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v390 = fla((cx.fp as u64).wrapping_add(26380), 16);
											v391 = add_r(v384, splat(1u32 as u32));
											v395 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v391.0[r], v346.0[r])));
											{ let i = words1(iota(0)); stj_u32(v346, v395, |j| (((cx.fp as u64).wrapping_add(26380)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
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
										{ let b = bits(&v415); let xs = words1(splat(((!1u32.wrapping_shl(((v156 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v421 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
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

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74acd1ae50b915f6(cx: Cx) {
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
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v169: R<2>;
	let mut v384: R<1>;
	let mut v388: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v400: bool;
	let mut v178: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v654: u32;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v409: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v657: u32;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v434: bool;
	let mut v420: R<1>;
	let mut v659: u16;
	let mut v660: R<1>;
	let mut v661: R<2>;
	let mut v663: R<1>;
	let mut v664: R<2>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: u32;
	let mut v670: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v678: R<1>;
	let mut v680: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v685: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v708: R<1>;
	let mut v711: R<2>;
	let mut v712: R<1>;
	let mut v714: R<1>;
	let mut v717: R<2>;
	let mut v718: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: f32;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v700: u32;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v619: R<1>;
	let mut v624: R<2>;
	let mut v625: R<1>;
	let mut v627: R<1>;
	let mut v628: R<2>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v635: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v447: R<2>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v456: R<2>;
	let mut v457: u64;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v483: R<1>;
	let mut v488: R<1>;
	let mut v493: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v558: R<1>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v515: R<1>;
	let mut v520: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v536: R<1>;
	let mut v541: R<1>;
	let mut v546: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v556: R<1>;
	let mut v651: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v579: R<2>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v589: R<1>;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v231: R<2>;
	let mut v611: u32;
	let mut v236: R<1>;
	let mut v239: R<1>;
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
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	'b5: {
		v20 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v111 = { let w0 = words1(v110); let w1 = words1(splat(v109 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v112 = { let w0 = words1(v110); let w1 = words1(splat(v109 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v114 = add_r(splat(v103.wrapping_mul(v109) as u32), v111);
		v116 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v117 = v64.checked_div(v66).unwrap_or(0);
		v118 = { let w0 = words1(v114); let w1 = words1(splat(v117 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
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
	v131 = bic_r(v20, v130);
	v132 = any(&v131);
	if v132 {
		'b19: {
			v135 = add_r(mul_r(v120, splat(v66 as u32)), v118);
			v136 = (v68 <= 8u32);
			v139 = and_r(v123, ceq_r(v112, splat(0u32 as u32)));
			v140 = and_r(v131, v139);
			v141 = any(&v140);
			if v141 {
				'b20: {
					if ((0u32 < v68)) {
						v158 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(0u64), v23, v24, v25, v26, v120);
						v161 = v158;
						break 'b20;
					} else {
						v161 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v165 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(32u64), v23, v24, v25, v26, v120);
						v168 = v165;
						break 'b28;
					} else {
						v168 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					v169 = fla((cx.fp as u64).wrapping_add(20224), 4);
					if ((2u32 < v68)) {
						v173 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(64u64), v23, v24, v25, v26, v120);
						v176 = v173;
						break 'b35;
					} else {
						v176 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<1> = v176; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v140.0[r], v.0[r], o)); } }
					v178 = fla((cx.fp as u64).wrapping_add(20480), 4);
					if ((3u32 < v68)) {
						v182 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(96u64), v23, v24, v25, v26, v120);
						v185 = v182;
						break 'b46;
					} else {
						v185 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<1> = v185; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v140.0[r], v.0[r], o)); } }
					if ((4u32 < v68)) {
						v190 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(128u64), v23, v24, v25, v26, v120);
						v193 = v190;
						break 'b58;
					} else {
						v193 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v197 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(160u64), v23, v24, v25, v26, v120);
						v200 = v197;
						break 'b71;
					} else {
						v200 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v204 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(192u64), v23, v24, v25, v26, v120);
						v207 = v204;
						break 'b83;
					} else {
						v207 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v211 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(224u64), v23, v24, v25, v26, v120);
						v214 = v211;
						break 'b89;
					} else {
						v214 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v217 = bsl_r(v140, orr_r(v161, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v168.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v218 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(8 * r))));
				v219 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(8 * r))));
				v222 = bsl_r(v140, orr_r(v218, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v219.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v225 = bsl_r(v140, orr_r(v193, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v200.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v228 = bsl_r(v140, orr_r(v207, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v214.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v136)) {
					'b97: {
						v231 = fla((cx.fp as u64).wrapping_add(21760), 4);
						if ((8u32 < v68)) {
							v236 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(256u64), v23, v24, v25, v26, v120);
							v239 = v236;
							break 'b97;
						} else {
							v239 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						{ let p = ((cx.fp as u64).wrapping_add(21760)) as *mut u32; let v: R<1> = v239; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v140.0[r], v.0[r], o)); } }
						if ((9u32 < v68)) {
							v244 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(288u64), v23, v24, v25, v26, v120);
							v247 = v244;
							break 'b100;
						} else {
							v247 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v251 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(320u64), v23, v24, v25, v26, v120);
							v254 = v251;
							break 'b103;
						} else {
							v254 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v258 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(352u64), v23, v24, v25, v26, v120);
							v261 = v258;
							break 'b106;
						} else {
							v261 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v265 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(384u64), v23, v24, v25, v26, v120);
							v268 = v265;
							break 'b109;
						} else {
							v268 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v272 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(416u64), v23, v24, v25, v26, v120);
							v275 = v272;
							break 'b112;
						} else {
							v275 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v279 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(448u64), v23, v24, v25, v26, v120);
							v282 = v279;
							break 'b115;
						} else {
							v282 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v286 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v140, v22.wrapping_add(480u64), v23, v24, v25, v26, v120);
							v289 = v286;
							break 'b118;
						} else {
							v289 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v290 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(8 * r))));
					v293 = bsl_r(v140, orr_r(v290, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v247.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v296 = bsl_r(v140, orr_r(v254, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v299 = bsl_r(v140, orr_r(v268, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v275.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v302 = bsl_r(v140, orr_r(v282, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v289.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					(v147, v148, v149, v150, v151, v152, v153, v154) = (v217, v222, v225, v228, v293, v296, v299, v302);
					break 'b19;
				} else {
					(v147, v148, v149, v150, v151, v152, v153, v154) = (v217, v222, v225, v228, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b19;
				}
			} else {
				(v147, v148, v149, v150, v151, v152, v153, v154) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b27: {
			if ((v72 > 1u32)) {
				v304 = v147;
				v305 = and_r(v111, splat(0xffff));
				v306 = fla((cx.fp as u64).wrapping_add(25600), 4);
				{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v304; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
				v308 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
				v309 = v308;
				v310 = v305;
				v311 = { let v = words1(v309); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v313 = v311;
				{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v148; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
				v316 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
				v318 = { let v = words1(v316); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v320 = v318;
				{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v149; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
				v323 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
				v325 = { let v = words1(v323); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v327 = v325;
				{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v150; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
				v330 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
				v332 = { let v = words1(v330); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v334 = v332;
				if ((!v136)) {
					{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v151; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
					v356 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
					v358 = { let v = words1(v356); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v360 = v358;
					{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v152; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
					v363 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
					v365 = { let v = words1(v363); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v367 = v365;
					{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v153; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
					v370 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
					v372 = { let v = words1(v370); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v374 = v372;
					{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v154; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
					v377 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
					v379 = { let v = words1(v377); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v381 = v379;
					(v338, v339, v340, v341, v342, v343, v344, v345) = (v313, v320, v327, v334, v360, v367, v374, v381);
					break 'b27;
				} else {
					(v338, v339, v340, v341, v342, v343, v344, v345) = (v313, v320, v327, v334, v151, v152, v153, v154);
					break 'b27;
				}
			} else {
				(v338, v339, v340, v341, v342, v343, v344, v345) = (v147, v148, v149, v150, v151, v152, v153, v154);
				break 'b27;
			}
		}
		'b34: {
			v346 = fla((cx.fp as u64).wrapping_add(20224), 4);
			{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
			v348 = fla((cx.fp as u64).wrapping_add(20480), 4);
			{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
			v350 = v123;
			v351 = and_r(v131, v350);
			v352 = any(&v351);
			if v352 {
				v384 = add_r(v118, splat(1u32 as u32));
				v388 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v384.0[r], v351.0[r])));
				v392 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v118.0[r], v351.0[r])));
				v393 = add_r(v392, v112);
				(v397, v398, v399) = (v351, v393, v41);
				'l33: loop {
					v400 = any(&v397);
					if v400 {
						v403 = clt_r(v398, v388);
						v404 = and_r(v397, v403);
						v405 = any(&v404);
						if v405 {
							v409 = mul64(cat_w(v398, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v411 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v398.0[r], v404.0[r])));
							v412 = v411;
							(v415, v416, v417) = (v404, 0u32, v412);
							'l47: loop {
								'b61: {
									v418 = any(&v415);
									if v418 {
										'b66: {
											v434 = (v416 < v70);
											if v434 {
												v439 = bsl_r(v415, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v417.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v434 { u32::MAX } else { 0 }));
												v442 = v439;
												break 'b66;
											} else {
												v442 = splat(if v434 { u32::MAX } else { 0 });
												break 'b66;
											}
										}
										v443 = v442;
										v444 = and_r(v415, v443);
										v445 = any(&v444);
										if v445 {
											'b84: {
												v447 = fla((cx.fp as u64).wrapping_add(21760), 4);
												{ let p = ((cx.fp as u64).wrapping_add(21760)) as *mut u32; let v: R<1> = v417; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v444.0[r], v.0[r], o)); } }
												v451 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(8 * r))));
												v452 = mul_r(v451, splat(2u32 as u32));
												v456 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v444, v452), 8);
												v457 = v27.wrapping_add(8u64);
												v458 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(8 * r))));
												v459 = mul_r(v458, splat(2u32 as u32));
												v463 = ld_u64((0u64.wrapping_add((v457 as u64))) as *const u8, ix_on(v444, v459), 8);
												v464 = lo::<1, 2>(v456);
												v466 = lo::<1, 2>(shr64(v456, (32u64 as u32) % 64));
												v467 = lo::<1, 2>(v463);
												v469 = lo::<1, 2>(shr64(v463, (32u64 as u32) % 64));
												v470 = and_r(v464, splat(65535u32 as u32));
												v471 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v464.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v136 {
													v474 = fla((cx.fp as u64).wrapping_add(25600), 4);
													{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v470; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v444.0[r], v.0[r], o)); } }
													v476 = fla((cx.fp as u64).wrapping_add(26624), 4);
													{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<1> = v341; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v444.0[r], v.0[r], o)); } }
													v478 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
													v479 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v478.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v483 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v479, splat(0u32 as u32)), splat(1))), v338);
													v488 = orr_r(v483, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v479, splat(1u32 as u32)), splat(1))), v339));
													v493 = orr_r(v488, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v479, splat(2u32 as u32)), splat(1))), v340));
													v496 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v479, splat(3u32 as u32)), splat(1)));
													v497 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(8 * r))));
													v499 = orr_r(v493, and_r(v496, v497));
													v500 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
													v504 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v499.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v500, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v558 = v504;
													break 'b84;
												} else {
													v506 = fla((cx.fp as u64).wrapping_add(25600), 4);
													{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v470; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v444.0[r], v.0[r], o)); } }
													v508 = fla((cx.fp as u64).wrapping_add(26624), 4);
													{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<1> = v341; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v444.0[r], v.0[r], o)); } }
													v510 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
													v511 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v510.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v515 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(0u32 as u32)), splat(1))), v338);
													v520 = orr_r(v515, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(1u32 as u32)), splat(1))), v339));
													v525 = orr_r(v520, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(2u32 as u32)), splat(1))), v340));
													v528 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(3u32 as u32)), splat(1)));
													v529 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(8 * r))));
													v531 = orr_r(v525, and_r(v528, v529));
													v536 = orr_r(v531, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(4u32 as u32)), splat(1))), v342));
													v541 = orr_r(v536, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(5u32 as u32)), splat(1))), v343));
													v546 = orr_r(v541, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(6u32 as u32)), splat(1))), v344));
													v551 = orr_r(v546, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(7u32 as u32)), splat(1))), v345));
													v552 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
													v556 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v551.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v552, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v558 = v556;
													break 'b84;
												}
											}
											'b90: {
												v559 = ceq_r(v471, splat(1u32 as u32));
												v560 = clt_r(v558, v466);
												v561 = and_r(v559, splat(1));
												v563 = and_r(v561, and_r(v560, splat(1)));
												v564 = ceq_r(v471, splat(0u32 as u32));
												v565 = ceq_r(v558, v466);
												v566 = and_r(v564, splat(1));
												v570 = cne_r(orr_r(v563, and_r(v566, and_r(v565, splat(1)))), R([vdupq_n_u32(0); 1]));
												v572 = ceq_r(v471, splat(2u32 as u32));
												v573 = and_r(v444, v572);
												v574 = any(&v573);
												if v574 {
													v579 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v466, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v581 = and_r(v558, splat(0xffff));
													v582 = clt_r(v581, splat(512u32 as u32));
													v583 = v582;
													v584 = and_r(v573, v583);
													v589 = lda_u32(add64(v579, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v581.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v584);
													v595 = bsl_r(v573, and_r(v582, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v589.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v581, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v570);
													v598 = v595;
													break 'b90;
												} else {
													v598 = v570;
													break 'b90;
												}
											}
											v600 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v598, splat(1)));
											v601 = and_r(v600, v467);
											v607 = bsl_r(v444, orr_r(v601, and_r(mvn_r(v600), v469)), v417);
											v608 = bic_r(v444, v130);
											v609 = any(&v608);
											if v609 {
												v611 = v416.wrapping_add(1u32);
												(v415, v416, v417) = (v608, v611, v607);
												continue 'l47;
											} else {
												v420 = v607;
												break 'b61;
											}
										} else {
											v420 = v417;
											break 'b61;
										}
									} else {
										v420 = v417;
										break 'b61;
									}
								}
								'b74: {
									v421 = bic_r(v404, v130);
									v422 = v420;
									v424 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v422.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v425 = and_r(v421, v424);
									v426 = f32::from_bits(2143289344u32 as u32);
									{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<1> = splat(v426.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v425.0[r], v.0[r], o)); } }
									{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<1> = splat(v426.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v425.0[r], v.0[r], o)); } }
									v429 = orr_r(v399, v425);
									v430 = bic_r(v421, v429);
									v431 = bic_r(v430, v130);
									v432 = any(&v431);
									if v432 {
										v616 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v422, splat((1i64 as i32) as u32)));
										v617 = fla((cx.fp as u64).wrapping_add(21760), 4);
										v619 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v398.0[r], v431.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(21760)) as *mut u32; let v: R<1> = v619; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v431.0[r], v.0[r], o)); } }
										v624 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v431, v616), 8);
										v625 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(8 * r))));
										v627 = (lo::<1, 2>(v624));
										v628 = fla((cx.fp as u64).wrapping_add(25600), 4);
										{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v627; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v431.0[r], v.0[r], o)); } }
										v630 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
										v631 = v630;
										v632 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(8 * r))));
										v633 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v625.0[r], v631.0[r], v632.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<1> = v633; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v431.0[r], v.0[r], o)); } }
										v635 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(21760)) as *const u32).add(8 * r))));
										{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = ((lo::<1, 2>(shr64(v624, (32u64 as u32) % 64)))); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v431.0[r], v.0[r], o)); } }
										v640 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
										v641 = v640;
										v642 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(8 * r))));
										v643 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v635.0[r], v641.0[r], v642.0[r])));
										{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<1> = v643; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v431.0[r], v.0[r], o)); } }
										break 'b74;
									} else {
										break 'b74;
									}
								}
								v647 = bic_r(v404, v429);
								v648 = bic_r(v647, v130);
								v649 = any(&v648);
								if v649 {
									v651 = add_r(v398, splat(v72 as u32));
									(v397, v398, v399) = (v648, v651, v429);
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
		if v132 {
			'b50: {
				v654 = v72.wrapping_shr(1u32 as u32);
				if v132 {
					if ((v654 > 0u32)) {
						v657 = v654;
						'l55: loop {
							v659 = (v657.wrapping_mul(v109) as u16);
							v660 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(8 * r))));
							v661 = fla((cx.fp as u64).wrapping_add(25600), 4);
							{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v660; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
							v663 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
							v664 = fla((cx.fp as u64).wrapping_add(26624), 4);
							{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<1> = v663; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
							v666 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(8 * r))));
							v667 = v666;
							v668 = v667;
							v669 = (v659 as u32);
							v670 = { let v = words1(v668); let l = words1(splat(v669 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<1> = v670; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
							v673 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(8 * r))));
							v674 = v673;
							v675 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(20224)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v675.0[r], v674.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
							v678 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(25600)) as *mut u32; let v: R<1> = v678; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
							v680 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(25600)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<1> = v680; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
							v682 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(8 * r))));
							v683 = v682;
							v685 = { let v = words1(v683); let l = words1(splat(v669 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let p = ((cx.fp as u64).wrapping_add(26624)) as *mut u32; let v: R<1> = v685; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
							v688 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(26624)) as *const u32).add(8 * r))));
							v689 = v688;
							v690 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(20480)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v690.0[r], v689.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v131.0[r], v.0[r], o)); } }
							if v132 {
								v700 = v657.wrapping_shr(1u32 as u32);
								if v132 {
									if ((v700 > 0u32)) {
										v657 = v700;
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
			if v141 {
				v708 = mul_r(splat(2u32 as u32), v135);
				v711 = add64(splat64(v33 as u64), mul64(cat_w(v708, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v712 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20224)) as *const u32).add(8 * r))));
				{ let i = words1(v708); stj_u32(v140, v712, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v714 = add_r(v708, splat(1u32 as u32));
				v717 = add64(splat64(v33 as u64), mul64(cat_w(v714, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v718 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(20480)) as *const u32).add(8 * r))));
				{ let i = words1(v714); stj_u32(v140, v718, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

/// `clearBucketsBatchKernel`'s region 3 (Split(202, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7573f4e95bdcaaf0(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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
	let mut v203: bool;
	let mut v205: u32;
	v0 = (st.add(16) as *const R<1>).read_unaligned();
	v31 = (st.add(48) as *const u32).read_unaligned();
	v75 = (st.add(64) as *const u32).read_unaligned();
	v110 = (st.add(80) as *const u32).read_unaligned();
	v116 = (st.add(96) as *const u32).read_unaligned();
	v117 = (st.add(112) as *const u64).read_unaligned();
	v129 = (st.add(128) as *const u64).read_unaligned();
	v132 = (st.add(144) as *const u64).read_unaligned();
	v136 = (st.add(160) as *const u64).read_unaligned();
	v138 = (st.add(176) as *const u64).read_unaligned();
	v140 = (st.add(192) as *const R<1>).read_unaligned();
	v142 = (st.add(224) as *const R<1>).read_unaligned();
	v145 = (st.add(256) as *const u32).read_unaligned();
	v203 = any(&v0);
	if v203 {
		v205 = v145.wrapping_add(v75);
		if v203 {
			if ((v205 < v110)) {
				v145 = v205;
				(st.add(16) as *mut R<1>).write_unaligned(v0);
				(st.add(48) as *mut u32).write_unaligned(v31);
				(st.add(64) as *mut u32).write_unaligned(v75);
				(st.add(80) as *mut u32).write_unaligned(v110);
				(st.add(96) as *mut u32).write_unaligned(v116);
				(st.add(112) as *mut u64).write_unaligned(v117);
				(st.add(128) as *mut u64).write_unaligned(v129);
				(st.add(144) as *mut u64).write_unaligned(v132);
				(st.add(160) as *mut u64).write_unaligned(v136);
				(st.add(176) as *mut u64).write_unaligned(v138);
				(st.add(192) as *mut R<1>).write_unaligned(v140);
				(st.add(224) as *mut R<1>).write_unaligned(v142);
				(st.add(256) as *mut u32).write_unaligned(v145);
				return 1;
			} else {
				return 4294967295;
			}
		} else {
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `rowBucketOf`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i766b3c50382d5e17(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>) -> R<1> {
	let mut v10: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: i64;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v142: R<1>;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v139: R<1>;
	let mut v146: bool;
	let mut v140: R<1>;
	let mut v152: bool;
	let mut v148: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v150: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v181: u32;
	'b3: {
		v10 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v27 = lda_u32(add64(a0, splat64(0u64 as u64)), v10);
		v29 = ceq_r(v27, splat(2u32 as u32));
		v30 = and_r(v10, v29);
		v31 = any(&v30);
		if v31 {
			v34 = lda_u32(add64(a0, splat64(8u64 as u64)), v30);
			v35 = add_r(v34, a5);
			v39 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v35.0[r], v30.0[r])));
			v41 = lda_u32(add64(a0, splat64(12u64 as u64)), v30);
			v43 = clt_r(v39, v41);
			v44 = bic_r(v30, v43);
			v46 = lda_u32(add64(a0, splat64(24u64 as u64)), v44);
			v47 = bsl_r(v44, v46, v39);
			(v50, v51) = (v30, v47);
			break 'b3;
		} else {
			(v50, v51) = (v18, splat(v19 as u32));
			break 'b3;
		}
	}
	'b8: {
		v52 = bic_r(v10, v50);
		v53 = any(&v52);
		if v53 {
			'b9: {
				v56 = ceq_r(v27, splat(1u32 as u32));
				v57 = and_r(v52, v56);
				v58 = any(&v57);
				if v58 {
					v64 = lda_u32(add64(a0, splat64(8u64 as u64)), v57);
					v65 = add_r(v64, a5);
					v69 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v65.0[r], v57.0[r])));
					v71 = lda_u32(add64(a0, splat64(16u64 as u64)), v57);
					v72 = add64(a0, splat64(12u64 as u64));
					v73 = lda_u32(v72, v57);
					v75 = clt_r(v69, v73);
					v76 = bic_r(v57, v75);
					v77 = lda_u32(v72, v76);
					v79 = add_r(v71, bsl_r(v76, v77, v69));
					v83 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a4 as u64))) as *const u32, v79.0[r], v57.0[r])));
					v84 = bsl_r(v57, v83, v51);
					v85 = orr_r(v50, v57);
					(v88, v89) = (v85, v84);
					break 'b9;
				} else {
					(v88, v89) = (v50, v51);
					break 'b9;
				}
			}
			v90 = bic_r(v52, v88);
			v91 = any(&v90);
			if v91 {
				'b15: {
					v94 = lda_u32(add64(a0, splat64(8u64 as u64)), v90);
					v95 = add_r(v94, a5);
					v99 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v90, v95), 8);
					v102 = lt64(splat64(9218868437227405312u64 as u64), and_r(v99, splat64(9223372036854775807u64 as u64)));
					v103 = and_r(v90, v102);
					v104 = (9223372036854775808u64 as i64);
					v105 = bic_r(v90, v103);
					v107 = eq64(v99, splat64(9223372036854775808u64 as u64));
					v108 = and_r(v105, v107);
					v110 = bsl_w(v108, splat64(0u64 as u64), v99);
					v112 = lt64s(v110, splat64((0i64 as i64) as u64));
					v113 = bic_r(v105, v112);
					v116 = bsl_w(v105, bsl_w(v113, v110, eor_r(v110, splat64((9223372036854775807i64 as i64) as u64))), splat64(v104 as u64));
					v118 = eq64(v116, splat64(v104 as u64));
					v119 = and_r(v90, v118);
					v120 = bic_r(v90, v118);
					v122 = lda_u32(add64(a0, splat64(24u64 as u64)), v119);
					v123 = any(&v120);
					if v123 {
						v127 = lda_u32(add64(a0, splat64(16u64 as u64)), v120);
						v130 = add64(splat64(a3 as u64), mul64(cat_w(v127, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
						v132 = lda_u32(add64(a0, splat64(12u64 as u64)), v120);
						v134 = lda_u32(add64(a0, splat64(20u64 as u64)), v120);
						v135 = v116;
						v136 = v130;
						(v142, v143, v144, v145) = (v120, 0u32, splat(0u32 as u32), v132);
						'l14: loop {
							'b20: {
								v146 = any(&v142);
								if v146 {
									'b21: {
										v152 = (v143 < 32u32);
										if v152 {
											v156 = bsl_r(v142, clt_r(v144, v145), splat(if v152 { u32::MAX } else { 0 }));
											v159 = v156;
											break 'b21;
										} else {
											v159 = splat(if v152 { u32::MAX } else { 0 });
											break 'b21;
										}
									}
									v160 = v159;
									v161 = and_r(v142, v160);
									v162 = any(&v161);
									if v162 {
										v165 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v144, v145).0[r], vdupq_n_s32(-1))));
										v166 = v136;
										v170 = lda_u64(add64(v166, mul64(cat_w(v165, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v161);
										v173 = lt64s(v170, v135);
										v174 = and_r(v161, v173);
										v175 = bic_r(v161, v173);
										v177 = bsl_r(v174, add_r(v165, splat(1u32 as u32)), v144);
										v178 = bsl_r(v175, v165, v145);
										if v162 {
											v181 = v143.wrapping_add(1u32);
											(v142, v143, v144, v145) = (v161, v181, v177, v178);
											continue 'l14;
										} else {
											v148 = v177;
											break 'b20;
										}
									} else {
										v148 = v144;
										break 'b20;
									}
								} else {
									v148 = v144;
									break 'b20;
								}
							}
							v150 = bsl_r(v120, add_r(v134, v148), v122);
							v139 = v150;
							break 'b15;
						}
					} else {
						v139 = v122;
						break 'b15;
					}
				}
				v140 = bsl_r(v90, v139, v89);
				v61 = v140;
				break 'b8;
			} else {
				v61 = v89;
				break 'b8;
			}
		} else {
			v61 = v51;
			break 'b8;
		}
	}
	return v61;
}

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c7c91fcf00140ea(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u16;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v97: R<1>;
	'b5: {
		v1 = k;
		v11 = 0u16;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v19 = mul_r(a1, a2);
				v20 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-5))));
				v22 = and_r(and_r(v19, splat(31)), splat(0xffff));
				v23 = a1;
				v28 = { let w0 = words1(v23); let w1 = words1(and_r(sub_r(splat((32i64 as i32) as u32), v22), splat(0xffff))); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
				v29 = and_r(v28, splat(0xffff));
				v32 = and_r(sub_r(v23, v29), splat(0xffff));
				v35 = ceq_r(v32, splat((0i64 as i32) as u32));
				v36 = and_r(v1, v35);
				v37 = bic_r(v1, v35);
				v38 = any(&v36);
				if v38 {
					v47 = lda_u32(add64(a0, mul64(cat_w(v20, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v36);
					v48 = v29;
					v50 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v47.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31)))))));
					v52 = cge_r(v48, splat(32u32 as u32));
					v53 = bic_r(v36, v52);
					v58 = and_r(and_r(v50, bsl_r(v53, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v48.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
					v61 = v58;
					break 'b6;
				} else {
					v61 = splat(v11 as u32);
					break 'b6;
				}
			}
			v62 = any(&v37);
			if v62 {
				v67 = lda_u32(add64(a0, mul64(cat_w(v20, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v37);
				v68 = v29;
				v70 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v67.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31)))))));
				v72 = cge_r(v68, splat(32u32 as u32));
				v73 = bic_r(v37, v72);
				v79 = and_r(and_r(v70, bsl_r(v73, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v68.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
				v84 = lda_u32(add64(a0, mul64(cat_w(add_r(v20, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v37);
				v85 = v32;
				v86 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32)))));
				v88 = cge_r(v85, splat(32u32 as u32));
				v89 = bic_r(v37, v88);
				v97 = bsl_r(v37, and_r(orr_r(v79, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v86, bsl_r(v89, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v85.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v68.0[r], vdupq_n_u32(31))))))), splat(0xffff)), v61);
				v42 = v97;
				break 'b5;
			} else {
				v42 = v61;
				break 'b5;
			}
		} else {
			v40 = ia065aa538cd19f09(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `predictValuesForestKernel`'s region 1 (Split(529, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d1422d4169b9b1f(cx: Cx, st: *mut u8) -> u32 {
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
	v73 = (st.add(320) as *const u32).read_unaligned();
	v110 = (st.add(336) as *const u32).read_unaligned();
	v112 = (st.add(352) as *const R<1>).read_unaligned();
	v113 = (st.add(384) as *const R<1>).read_unaligned();
	v121 = (st.add(416) as *const R<1>).read_unaligned();
	v126 = (st.add(448) as *const R<1>).read_unaligned();
	v127 = (st.add(480) as *const R<1>).read_unaligned();
	v128 = (st.add(512) as *const bool).read_unaligned();
	v135 = (st.add(528) as *const R<1>).read_unaligned();
	v136 = (st.add(560) as *const R<1>).read_unaligned();
	if ((v73 == 1u32)) {
		if v128 {
			v538 = mul_r(splat(2u32 as u32), v121);
			{ let i = words1(v538); stj_u32(v127, v135, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v543 = add_r(v538, splat(1u32 as u32));
			{ let i = words1(v543); stj_u32(v127, v136, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
				{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v535.0[r], v.0[r], o)); } }
				if v536 {
					if ((0u32 < v73)) {
						(v554, v555) = (0u32, splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v558 = mul_r(splat(2u32 as u32), add_r(splat(v554.wrapping_mul(v110) as u32), v112));
							v562 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v558.0[r], v535.0[r])));
							v563 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v555.0[r], v562.0[r])));
							v564 = add_r(v558, splat(1u32 as u32));
							v568 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v564.0[r], v535.0[r])));
							v569 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v569.0[r], v568.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v535.0[r], v.0[r], o)); } }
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
			{ let i = words1(v574); stj_u32(v535, v573, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v579 = add_r(v574, splat(1u32 as u32));
			v582 = add64(splat64(v32 as u64), mul64(cat_w(v579, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v583 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(8 * r))));
			{ let i = words1(v579); stj_u32(v535, v583, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `countFlatTreesBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82e25a8fcc9bece7(cx: Cx) {
	let mut v6: R<1>;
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
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: bool;
	let mut v126: u64;
	let mut v138: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v149: bool;
	let mut v153: u64;
	let mut v154: i16;
	let mut v159: u64;
	let mut v160: i16;
	let mut v193: u64;
	let mut v195: u32;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v205: u32;
	let mut v206: u32;
	let mut v165: u64;
	let mut v166: i32;
	let mut v167: u64;
	let mut v168: i32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v213: u8;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u8;
	let mut v217: u32;
	let mut v173: u64;
	let mut v174: i32;
	let mut v175: u64;
	let mut v176: i32;
	let mut v226: u64;
	let mut v230: i16;
	let mut v234: u32;
	let mut v181: u64;
	let mut v182: i32;
	let mut v183: u64;
	let mut v184: i32;
	let mut v220: bool;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v248: u32;
	let mut v352: u64;
	let mut v353: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v244: u32;
	let mut v253: u32;
	let mut v256: u32;
	let mut v357: u64;
	let mut v358: i16;
	let mut v373: bool;
	let mut v374: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v365: u64;
	let mut v366: i16;
	let mut v367: u32;
	let mut v369: u32;
	let mut v263: i16;
	let mut v278: bool;
	let mut v279: u32;
	let mut v376: u32;
	let mut v377: i16;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v428: u64;
	let mut v432: u64;
	let mut v437: u32;
	let mut v439: u32;
	let mut v270: u64;
	let mut v271: i16;
	let mut v272: u32;
	let mut v274: u32;
	let mut v391: u64;
	let mut v392: i16;
	let mut v281: u32;
	let mut v282: i16;
	let mut v284: u32;
	let mut v287: u64;
	let mut v288: u64;
	let mut v290: u64;
	let mut v291: u32;
	let mut v333: u64;
	let mut v337: u64;
	let mut v342: u32;
	let mut v344: u32;
	let mut v397: u64;
	let mut v398: i16;
	let mut v296: u64;
	let mut v297: i16;
	let mut v403: u64;
	let mut v404: i32;
	let mut v405: u64;
	let mut v406: i32;
	let mut v302: u64;
	let mut v303: i16;
	let mut v411: u64;
	let mut v412: i32;
	let mut v413: u64;
	let mut v414: i32;
	let mut v308: u64;
	let mut v309: i32;
	let mut v310: u64;
	let mut v311: i32;
	let mut v419: u64;
	let mut v420: i32;
	let mut v421: u64;
	let mut v422: i32;
	let mut v316: u64;
	let mut v317: i32;
	let mut v318: u64;
	let mut v319: i32;
	let mut v324: u64;
	let mut v325: i32;
	let mut v326: u64;
	let mut v327: i32;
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
						v131 = (((v120.wrapping_add(0u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v132 = (v131 > 0u32);
						v135 = v132;
						break 'b25;
					} else {
						v135 = v122;
						break 'b25;
					}
				}
				'b30: {
					if v135 {
						v138 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v141 = v11.wrapping_add((((v138 as u64)).wrapping_mul(40u64)));
						v142 = (cx.fp as u64).wrapping_add(18432);
						core::ptr::copy((v141 as u64) as *const u8, (v142 as u64) as *mut u8, 40);
						v144 = (cx.fp as u64).wrapping_add(18464);
						v145 = (((v144 as u64)) as *const u32).read_unaligned();
						if ((v145 == 0u32)) {
							v149 = false;
							break 'b30;
						} else {
							v153 = (cx.fp as u64).wrapping_add(18436);
							v154 = (((v153 as u64)) as *const i16).read_unaligned();
							if ((((v154 as i32)) < (0i64 as i32))) {
								v149 = false;
								break 'b30;
							} else {
								v159 = (cx.fp as u64).wrapping_add(18438);
								v160 = (((v159 as u64)) as *const i16).read_unaligned();
								if ((((v160 as i32)) < (0i64 as i32))) {
									v149 = false;
									break 'b30;
								} else {
									v165 = (cx.fp as u64).wrapping_add(18448);
									v166 = (((v165 as u64)) as *const i32).read_unaligned();
									v167 = (cx.fp as u64).wrapping_add(18460);
									v168 = (((v167 as u64)) as *const i32).read_unaligned();
									if ((v166.wrapping_add(v168) == (0i64 as i32))) {
										v149 = false;
										break 'b30;
									} else {
										v173 = (cx.fp as u64).wrapping_add(18440);
										v174 = (((v173 as u64)) as *const i32).read_unaligned();
										v175 = (cx.fp as u64).wrapping_add(18452);
										v176 = (((v175 as u64)) as *const i32).read_unaligned();
										if ((v174.wrapping_add(v176) == (0i64 as i32))) {
											v149 = false;
											break 'b30;
										} else {
											v181 = (cx.fp as u64).wrapping_add(18444);
											v182 = (((v181 as u64)) as *const i32).read_unaligned();
											v183 = (cx.fp as u64).wrapping_add(18456);
											v184 = (((v183 as u64)) as *const i32).read_unaligned();
											if ((v182.wrapping_add(v184) == (0i64 as i32))) {
												v149 = false;
												break 'b30;
											} else {
												v149 = true;
												break 'b30;
											}
										}
									}
								}
							}
						}
					} else {
						v149 = v135;
						break 'b30;
					}
				}
				if ((!v149)) {
					(((v85 as u64)) as *mut u32).write_unaligned(1u32);
					(((v93 as u64)) as *mut u32).write_unaligned(2147483648u32);
					break 'b24;
				} else {
					v193 = v20.wrapping_add(0u64);
					v195 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					(((v193 as u64)) as *mut u32).write_unaligned(v195);
					(((v21.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(((v22.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(v202, v203, v204, v205, v206) = (1u32, 0u32, 0u32, 0u32, 0u32);
					'l37: loop {
						'b50: {
							'b55: {
								v207 = v202.wrapping_sub(1u32);
								v208 = (v207 as u64);
								v211 = (((v20.wrapping_add(v208.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
								v213 = (((v21.wrapping_add(v208) as u64)) as *const u8).read_unaligned();
								v214 = (v213 as u32);
								v215 = v22.wrapping_add(v208);
								v216 = (((v215 as u64)) as *const u8).read_unaligned();
								v217 = (v216 as u32);
								if ((v217 == 0u32)) {
									v226 = (v211 as u64);
									v230 = (((v11.wrapping_add(v226.wrapping_mul(40u64)).wrapping_add(4u64) as u64)) as *const i16).read_unaligned();
									v234 = (((v8.wrapping_add((((v230 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v234 & 65535u32)) == 65535u32)) {
										(v220, v221, v222, v223, v224) = (false, v203, v205, v204, v206);
										break 'b50;
									} else {
										'b58: {
											v248 = v203.wrapping_add(1u32);
											if ((((v234.wrapping_shr(24u32 as u32) & 255u32)) == 2u32)) {
												v253 = v204.wrapping_add(1u32);
												v256 = v253;
												break 'b58;
											} else {
												v256 = v204;
												break 'b58;
											}
										}
										'b72: {
											(((v215 as u64)) as *mut u8).write_unaligned(1u8);
											v259 = v12.wrapping_add(v226.wrapping_mul(4u64));
											v260 = v214.wrapping_add(1u32);
											if ((v260 < v121)) {
												v263 = (((v259 as u64)) as *const i16).read_unaligned();
												if ((((v263 as i32)) >= (0i64 as i32))) {
													v270 = v120.wrapping_add((((v260 as u64)).wrapping_mul(8u64)));
													v271 = (((v259 as u64)) as *const i16).read_unaligned();
													v272 = (v271 as u32);
													v274 = (((v270.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v272 < v274)) {
														v281 = (((v270 as u64)) as *const u32).read_unaligned();
														v282 = (((v259 as u64)) as *const i16).read_unaligned();
														v284 = v281.wrapping_add(((v282 as u32)));
														v287 = v11.wrapping_add((((v284 as u64)).wrapping_mul(40u64)));
														v288 = (cx.fp as u64).wrapping_add(18432);
														core::ptr::copy((v287 as u64) as *const u8, (v288 as u64) as *mut u8, 40);
														v290 = (cx.fp as u64).wrapping_add(18464);
														v291 = (((v290 as u64)) as *const u32).read_unaligned();
														if ((v291 == 0u32)) {
															(v278, v279) = (false, v284);
															break 'b72;
														} else {
															v296 = (cx.fp as u64).wrapping_add(18436);
															v297 = (((v296 as u64)) as *const i16).read_unaligned();
															if ((((v297 as i32)) < (0i64 as i32))) {
																(v278, v279) = (false, v284);
																break 'b72;
															} else {
																v302 = (cx.fp as u64).wrapping_add(18438);
																v303 = (((v302 as u64)) as *const i16).read_unaligned();
																if ((((v303 as i32)) < (0i64 as i32))) {
																	(v278, v279) = (false, v284);
																	break 'b72;
																} else {
																	v308 = (cx.fp as u64).wrapping_add(18448);
																	v309 = (((v308 as u64)) as *const i32).read_unaligned();
																	v310 = (cx.fp as u64).wrapping_add(18460);
																	v311 = (((v310 as u64)) as *const i32).read_unaligned();
																	if ((v309.wrapping_add(v311) == (0i64 as i32))) {
																		(v278, v279) = (false, v284);
																		break 'b72;
																	} else {
																		v316 = (cx.fp as u64).wrapping_add(18440);
																		v317 = (((v316 as u64)) as *const i32).read_unaligned();
																		v318 = (cx.fp as u64).wrapping_add(18452);
																		v319 = (((v318 as u64)) as *const i32).read_unaligned();
																		if ((v317.wrapping_add(v319) == (0i64 as i32))) {
																			(v278, v279) = (false, v284);
																			break 'b72;
																		} else {
																			v324 = (cx.fp as u64).wrapping_add(18444);
																			v325 = (((v324 as u64)) as *const i32).read_unaligned();
																			v326 = (cx.fp as u64).wrapping_add(18456);
																			v327 = (((v326 as u64)) as *const i32).read_unaligned();
																			if ((v325.wrapping_add(v327) == (0i64 as i32))) {
																				(v278, v279) = (false, v284);
																				break 'b72;
																			} else {
																				(v278, v279) = (true, v284);
																				break 'b72;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v278, v279) = (false, 0u32);
														break 'b72;
													}
												} else {
													(v278, v279) = (false, 0u32);
													break 'b72;
												}
											} else {
												(v278, v279) = (false, 0u32);
												break 'b72;
											}
										}
										if v278 {
											v333 = (v202 as u64);
											(((v20.wrapping_add(v333.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v279);
											v337 = v21.wrapping_add(v333);
											(((v337 as u64)) as *mut u8).write_unaligned(((v260 as u8)));
											(((v22.wrapping_add(v333) as u64)) as *mut u8).write_unaligned(0u8);
											v342 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v342, v248, v256, v205, v206);
											break 'b55;
										} else {
											v344 = v205.wrapping_add(1u32);
											if ((v260 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v260);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v206);
												break 'b55;
											}
										}
									}
								} else {
									if ((v217 == 1u32)) {
										'b61: {
											(((v215 as u64)) as *mut u8).write_unaligned(2u8);
											v352 = v12.wrapping_add((((v211 as u64)).wrapping_mul(4u64)));
											v353 = v214.wrapping_add(1u32);
											if ((v353 < v121)) {
												v357 = v352.wrapping_add(2u64);
												v358 = (((v357 as u64)) as *const i16).read_unaligned();
												if ((((v358 as i32)) >= (0i64 as i32))) {
													v365 = v120.wrapping_add((((v353 as u64)).wrapping_mul(8u64)));
													v366 = (((v357 as u64)) as *const i16).read_unaligned();
													v367 = (v366 as u32);
													v369 = (((v365.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v367 < v369)) {
														v376 = (((v365 as u64)) as *const u32).read_unaligned();
														v377 = (((v357 as u64)) as *const i16).read_unaligned();
														v379 = v376.wrapping_add(((v377 as u32)));
														v382 = v11.wrapping_add((((v379 as u64)).wrapping_mul(40u64)));
														v383 = (cx.fp as u64).wrapping_add(18432);
														core::ptr::copy((v382 as u64) as *const u8, (v383 as u64) as *mut u8, 40);
														v385 = (cx.fp as u64).wrapping_add(18464);
														v386 = (((v385 as u64)) as *const u32).read_unaligned();
														if ((v386 == 0u32)) {
															(v373, v374) = (false, v379);
															break 'b61;
														} else {
															v391 = (cx.fp as u64).wrapping_add(18436);
															v392 = (((v391 as u64)) as *const i16).read_unaligned();
															if ((((v392 as i32)) < (0i64 as i32))) {
																(v373, v374) = (false, v379);
																break 'b61;
															} else {
																v397 = (cx.fp as u64).wrapping_add(18438);
																v398 = (((v397 as u64)) as *const i16).read_unaligned();
																if ((((v398 as i32)) < (0i64 as i32))) {
																	(v373, v374) = (false, v379);
																	break 'b61;
																} else {
																	v403 = (cx.fp as u64).wrapping_add(18448);
																	v404 = (((v403 as u64)) as *const i32).read_unaligned();
																	v405 = (cx.fp as u64).wrapping_add(18460);
																	v406 = (((v405 as u64)) as *const i32).read_unaligned();
																	if ((v404.wrapping_add(v406) == (0i64 as i32))) {
																		(v373, v374) = (false, v379);
																		break 'b61;
																	} else {
																		v411 = (cx.fp as u64).wrapping_add(18440);
																		v412 = (((v411 as u64)) as *const i32).read_unaligned();
																		v413 = (cx.fp as u64).wrapping_add(18452);
																		v414 = (((v413 as u64)) as *const i32).read_unaligned();
																		if ((v412.wrapping_add(v414) == (0i64 as i32))) {
																			(v373, v374) = (false, v379);
																			break 'b61;
																		} else {
																			v419 = (cx.fp as u64).wrapping_add(18444);
																			v420 = (((v419 as u64)) as *const i32).read_unaligned();
																			v421 = (cx.fp as u64).wrapping_add(18456);
																			v422 = (((v421 as u64)) as *const i32).read_unaligned();
																			if ((v420.wrapping_add(v422) == (0i64 as i32))) {
																				(v373, v374) = (false, v379);
																				break 'b61;
																			} else {
																				(v373, v374) = (true, v379);
																				break 'b61;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v373, v374) = (false, 0u32);
														break 'b61;
													}
												} else {
													(v373, v374) = (false, 0u32);
													break 'b61;
												}
											} else {
												(v373, v374) = (false, 0u32);
												break 'b61;
											}
										}
										if v373 {
											v428 = (v202 as u64);
											(((v20.wrapping_add(v428.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v374);
											v432 = v21.wrapping_add(v428);
											(((v432 as u64)) as *mut u8).write_unaligned(((v353 as u8)));
											(((v22.wrapping_add(v428) as u64)) as *mut u8).write_unaligned(0u8);
											v437 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v437, v203, v204, v205, v206);
											break 'b55;
										} else {
											v439 = v205.wrapping_add(1u32);
											if ((v353 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v353);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v206);
												break 'b55;
											}
										}
									} else {
										(v240, v241, v242, v243, v244) = (v207, v203, v204, v205, v206);
										break 'b55;
									}
								}
							}
							if ((v240 > 0u32)) {
								(v202, v203, v204, v205, v206) = (v240, v241, v242, v243, v244);
								continue 'l37;
							} else {
								(v220, v221, v222, v223, v224) = (true, v241, v243, v242, v244);
								break 'b50;
							}
						}
						if v220 {
							(((v81 as u64)) as *mut u32).write_unaligned(v221);
							(((v85 as u64)) as *mut u32).write_unaligned(v222);
							(((v89 as u64)) as *mut u32).write_unaligned(v223);
							(((v93 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v224)));
							break 'b24;
						} else {
							break 'b24;
						}
					}
				}
			} else {
				break 'b24;
			}
		}
		v126 = v13.wrapping_add(v75.wrapping_mul(32u64));
		core::ptr::copy((v78 as u64) as *const u8, (v126 as u64) as *mut u8, 32);
		return;
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(530, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8368e608e3ad0640(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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
	v73 = (st.add(48) as *const u32).read_unaligned();
	v110 = (st.add(64) as *const u32).read_unaligned();
	v112 = (st.add(80) as *const R<1>).read_unaligned();
	v113 = (st.add(112) as *const R<1>).read_unaligned();
	v121 = (st.add(144) as *const R<1>).read_unaligned();
	v126 = (st.add(176) as *const R<1>).read_unaligned();
	v128 = (st.add(208) as *const R<1>).read_unaligned();
	v129 = (st.add(240) as *const bool).read_unaligned();
	v136 = (st.add(256) as *const R<1>).read_unaligned();
	v137 = (st.add(288) as *const R<1>).read_unaligned();
	if ((v73 == 1u32)) {
		if v129 {
			v540 = mul_r(splat(2u32 as u32), v121);
			{ let i = words1(v540); stj_u32(v128, v136, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v545 = add_r(v540, splat(1u32 as u32));
			{ let i = words1(v545); stj_u32(v128, v137, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
				{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<1> = splat(f32::from_bits(0u32).to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
				if v538 {
					if ((0u32 < v73)) {
						(v556, v557) = (0u32, splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v560 = mul_r(splat(2u32 as u32), add_r(splat(v556.wrapping_mul(v110) as u32), v112));
							v564 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v560.0[r], v537.0[r])));
							v565 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v557.0[r], v564.0[r])));
							v566 = add_r(v560, splat(1u32 as u32));
							v570 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v566.0[r], v537.0[r])));
							v571 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(8 * r))));
							{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v571.0[r], v570.0[r]))); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v537.0[r], v.0[r], o)); } }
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
			{ let i = words1(v576); stj_u32(v537, v575, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v581 = add_r(v576, splat(1u32 as u32));
			v584 = add64(splat64(v32 as u64), mul64(cat_w(v581, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(8 * r))));
			{ let i = words1(v581); stj_u32(v537, v585, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `clearBucketsBatchKernel`'s region 2 (Split(190, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84d237aede541434(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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
	let mut v173: R<2>;
	let mut v177: R<1>;
	let mut v62: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v199: R<1>;
	let mut v203: bool;
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v0 = (st.add(16) as *const R<1>).read_unaligned();
	v31 = (st.add(48) as *const u32).read_unaligned();
	v75 = (st.add(64) as *const u32).read_unaligned();
	v110 = (st.add(80) as *const u32).read_unaligned();
	v116 = (st.add(96) as *const u32).read_unaligned();
	v117 = (st.add(112) as *const u64).read_unaligned();
	v129 = (st.add(128) as *const u64).read_unaligned();
	v132 = (st.add(144) as *const u64).read_unaligned();
	v136 = (st.add(160) as *const u64).read_unaligned();
	v138 = (st.add(176) as *const u64).read_unaligned();
	v140 = (st.add(192) as *const R<1>).read_unaligned();
	v142 = (st.add(224) as *const R<1>).read_unaligned();
	v145 = (st.add(256) as *const u32).read_unaligned();
	v173 = (st.add(272) as *const R<2>).read_unaligned();
	v177 = (st.add(336) as *const R<1>).read_unaligned();
	'b3: {
		v194 = and_r(v177, ceq_r(and_r(v62, splat(31u32 as u32)), splat(0u32 as u32)));
		v195 = and_r(v0, v194);
		v196 = any(&v195);
		if v196 {
			{ let a = l64(v173); let xs = words1(mvn_r(v142)); let ys = [0; 8]; let b = bits(&v195); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_and((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	(st.add(16) as *mut R<1>).write_unaligned(v0);
	(st.add(48) as *mut u32).write_unaligned(v31);
	(st.add(64) as *mut u32).write_unaligned(v75);
	(st.add(80) as *mut u32).write_unaligned(v110);
	(st.add(96) as *mut u32).write_unaligned(v116);
	(st.add(112) as *mut u64).write_unaligned(v117);
	(st.add(128) as *mut u64).write_unaligned(v129);
	(st.add(144) as *mut u64).write_unaligned(v132);
	(st.add(160) as *mut u64).write_unaligned(v136);
	(st.add(176) as *mut u64).write_unaligned(v138);
	(st.add(192) as *mut R<1>).write_unaligned(v140);
	(st.add(224) as *mut R<1>).write_unaligned(v142);
	(st.add(256) as *mut u32).write_unaligned(v145);
	return 3;
}

/// `rootWeightsBatchKernel`'s region 1 (Split(156, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86f800a600c23d86(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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

