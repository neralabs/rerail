//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `updatePartitionNumbersBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fa24b98e00f216c(cx: Cx, k: R<1>) {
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
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v81: R<1>;
	let mut v71: u32;
	let mut v76: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v90: u32;
	let mut v93: R<1>;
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
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v157: u32;
	let mut v159: bool;
	let mut v169: u32;
	let mut v178: bool;
	let mut v163: bool;
	let mut v467: u32;
	let mut v182: u32;
	let mut v183: u32;
	let mut v199: u32;
	let mut v185: u32;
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
	let mut v209: R<1>;
	let mut v207: bool;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: u16;
	let mut v213: i32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v262: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v460: u64;
	let mut v464: R<1>;
	let mut v277: R<2>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v283: R<2>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v290: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v309: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: R<1>;
	let mut v341: R<1>;
	let mut v345: R<2>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v355: R<1>;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: u32;
	let mut v379: u32;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: u32;
	let mut v384: u32;
	let mut v385: u32;
	let mut v387: u32;
	let mut v369: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v396: R<1>;
	let mut v397: u32;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v441: u32;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v418: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<1>;
	let mut v430: R<1>;
	let mut v432: R<2>;
	let mut v433: R<1>;
	let mut v437: R<1>;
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
				v150 = { let v = words1(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v81.0[r], vdupq_n_s32(-4))))); let l = words1(splat(0u32 as u32)); let b = bits(&v2); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v151 = v92.checked_div(16u32).unwrap_or(0);
				v153 = v46.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v154 = (words1(v150)[first(&v2) & 15] as u32);
				if ((v154 < v153)) {
					v157 = v154;
					'l21: loop {
						'b27: {
							'b26: {
								v159 = (((v114 as u32)) != 0u32);
								if v159 {
									v169 = (((v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v169.wrapping_shr(((v157 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										break 'b26;
									}
								} else {
									break 'b26;
								}
							}
							v178 = any(&v2);
							if v178 {
								'b37: {
									if v178 {
										(v182, v183) = (0u32, 0u32);
										'l36: loop {
											'b44: {
												v185 = v157.wrapping_mul(32u32).wrapping_add(v182);
												v186 = add_r(splat(v185 as u32), v93);
												v187 = clt_r(v186, splat(v46 as u32));
												v188 = v187;
												v189 = and_r(v2, v188);
												v190 = bic_r(v2, v188);
												v193 = add64(splat64(v123 as u64), mul64(cat_w(v186, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
												v194 = ld_i16(base_on(&v189, 0u64.wrapping_add((v123 as u64))), ix_on(v189, v186), 2);
												v197 = and_r(bsl_r(v190, splat(0u32 as u32), v194), splat(0xffff));
												if v159 {
													v205 = v197;
													v209 = v205;
													break 'b44;
												} else {
													'b50: {
														v207 = any(&v189);
														if v207 {
															v220 = mul_r(splat(2u32 as u32), v186);
															v224 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v220.0[r], v189.0[r])));
															v225 = v224;
															v226 = and_r(v225, splat((2147483647i64 as i32) as u32));
															v227 = add_r(v220, splat(1u32 as u32));
															v231 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v227.0[r], v189.0[r])));
															v232 = v231;
															v236 = bsl_r(v189, ceq_r(orr_r(v226, and_r(v232, splat((2147483647i64 as i32) as u32))), splat((0i64 as i32) as u32)), v187);
															v239 = v236;
															break 'b50;
														} else {
															v239 = v187;
															break 'b50;
														}
													}
													v240 = v239;
													v241 = bic_r(v2, v240);
													v244 = bsl_r(v241, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
													v209 = v244;
													break 'b44;
												}
											}
											'b55: {
												v210 = and_r(v209, splat(0xffff));
												v211 = v210;
												v212 = ((-1i64 as i32) as u16);
												v213 = (v212 as i32);
												v216 = and_r(v187, cne_r(v211, splat(v213 as u32)));
												v217 = and_r(v2, v216);
												v218 = any(&v217);
												if v218 {
													v248 = add64(splat64(v143 as u64), mul64(cat_w(v210, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
													v249 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v217, v210), 8);
													v251 = ld_u32((0u64.wrapping_add((v143 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v217, v210), 8);
													v252 = ceq_r(v249, splat((-1i64 as i32) as u32));
													v255 = orr_r(v252, ceq_r(v251, splat((-1i64 as i32) as u32)));
													v256 = and_r(v217, v255);
													v257 = bic_r(v217, v255);
													v258 = bsl_r(v256, splat(v212 as u32), v210);
													v259 = any(&v257);
													if v259 {
														'b62: {
															v277 = add64(splat64(v141 as u64), mul64(cat_w(v258, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
															v279 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v257, v258), 40);
															v280 = and_r(v279, splat(65535u32 as u32));
															v281 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v279.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))));
															v283 = mul64(cat_w(v280, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
															v285 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v280.0[r], v257.0[r])));
															v287 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v15 as u64))) as *const u32, v280.0[r], v257.0[r])));
															v290 = add64(splat64(v14 as u64), mul64(cat_w(v287, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v292 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v16 as u64))) as *const u32, v280.0[r], v257.0[r])));
															v293 = mul_r(v292, v186);
															v294 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v293.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
															v295 = and_r(v293, splat(31u32 as u32));
															v299 = lda_u32(add64(v290, mul64(cat_w(v294, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v257);
															v300 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v299.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v295.0[r], vdupq_n_u32(31)))))));
															v303 = cgt_r(add_r(v295, v292), splat(32u32 as u32));
															v304 = and_r(v257, v303);
															v309 = lda_u32(add64(v290, mul64(cat_w(add_r(v294, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v304);
															v313 = bsl_r(v304, orr_r(v300, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v309.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v295).0[r], vdupq_n_u32(31))))))), v300);
															v316 = and_r(v313, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v292.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)));
															v318 = ceq_r(v285, splat(1u32 as u32));
															v319 = bic_r(v257, v318);
															v321 = and_r(cge_r(v316, v281), splat(1));
															v322 = any(&v319);
															if v322 {
																'b64: {
																	v326 = ceq_r(v285, splat(2u32 as u32));
																	v327 = and_r(v319, v326);
																	v328 = bic_r(v319, v326);
																	v329 = any(&v327);
																	if v329 {
																		v341 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v327, v258), 40);
																		v345 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v341, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v347 = and_r(v316, splat(0xffff));
																		v348 = clt_r(v347, splat(512u32 as u32));
																		v349 = v348;
																		v350 = and_r(v327, v349);
																		v355 = lda_u32(add64(v345, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v347.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v350);
																		v362 = and_r(ceq_r(and_r(v348, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v355.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v347, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
																		v365 = v362;
																		break 'b64;
																	} else {
																		v365 = splat(v38 as u32);
																		break 'b64;
																	}
																}
																v369 = bsl_r(v319, bsl_r(v328, and_r(cne_r(v316, v281), splat(1)), v365), v321);
																v332 = v369;
																break 'b62;
															} else {
																v332 = v321;
																break 'b62;
															}
														}
														v334 = cne_r(v332, R([vdupq_n_u32(0); 1]));
														v335 = bic_r(v257, v334);
														v338 = bsl_r(v257, and_r(bsl_r(v335, v249, v251), splat(0xffff)), v258);
														v262 = v338;
														break 'b55;
													} else {
														v262 = v258;
														break 'b55;
													}
												} else {
													v262 = v210;
													break 'b55;
												}
											}
											'b63: {
												v263 = v262;
												v265 = and_r(v187, cne_r(v263, v211));
												v266 = cne_r(v263, splat(v213 as u32));
												v267 = and_r(v265, v266);
												v271 = and_r(v187, cne_r(v263, v197));
												v272 = and_r(v2, v271);
												v273 = any(&v272);
												if v273 {
													stj_u16(v272, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v262.0[r])))))), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(((((v185 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											'b69: {
												v376 = and_r(v187, v266);
												v377 = and_r(v2, v376);
												v378 = bits(&v377) as u32;
												v379 = (v183 | v378);
												v380 = v267;
												v381 = and_r(v2, v380);
												v382 = bits(&v381) as u32;
												v384 = (((v382 as i32)) as u32);
												v385 = (v384.count_ones() as u32);
												v387 = (((v385 as u16)) as u32);
												if ((v387 != 0u32)) {
													'b70: {
														v391 = ceq_r(v93, splat(0u32 as u32));
														v392 = and_r(v2, v391);
														v393 = any(&v392);
														if v393 {
															v396 = { let b = bits(&v392); let x = (v387 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v129 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															v397 = (words1(v396)[first(&v392) & 15] as u32);
															v398 = bsl_r(v392, splat(v397 as u32), splat(0u32 as u32));
															v401 = v398;
															break 'b70;
														} else {
															v401 = splat(0u32 as u32);
															break 'b70;
														}
													}
													v402 = { let v = words1(v401); let l = words1(splat(0u32 as u32)); let b = bits(&v2); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v408 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v384 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v93, splat(0xffff)).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
													v409 = any(&v381);
													if v409 {
														v413 = ld_u8((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v381, v262), 1);
														v414 = v413;
														v415 = add_r(v402, v408);
														v418 = add64(splat64(v133 as u64), mul64(cat_w(v415, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
														{ let i = words1(v415); stj_u32(v381, v186, |j| ((0u64.wrapping_add((v133 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														{ let i = words1(v415); stj_u16(v381, v262, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														{ let i = words1(v415); stj_u16(v381, v414, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v424 = add64(v418, splat64(8u64 as u64));
														v425 = add64(v424, splat64(0u64 as u64));
														v426 = mul_r(splat(2u32 as u32), v186);
														v430 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v426.0[r], v381.0[r])));
														{ let i = words1(v415); stj_u32(v381, v430, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														v432 = add64(v424, splat64(4u64 as u64));
														v433 = add_r(v426, splat(1u32 as u32));
														v437 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v433.0[r], v381.0[r])));
														{ let i = words1(v415); stj_u32(v381, v437, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
														break 'b69;
													} else {
														break 'b69;
													}
												} else {
													break 'b69;
												}
											}
											if v178 {
												v441 = v182.wrapping_add(16u32);
												if v178 {
													if ((v441 < 32u32)) {
														(v182, v183) = (v441, v379);
														continue 'l36;
													} else {
														v199 = v379;
														break 'b37;
													}
												} else {
													v199 = v379;
													break 'b37;
												}
											} else {
												v199 = v379;
												break 'b37;
											}
										}
									} else {
										v199 = 0u32;
										break 'b37;
									}
								}
								'b47: {
									v200 = (v199 == 0u32);
									if v200 {
										v449 = ceq_r(v93, splat(0u32 as u32));
										v452 = v449;
										break 'b47;
									} else {
										v452 = splat(if v200 { u32::MAX } else { 0 });
										break 'b47;
									}
								}
								v453 = v452;
								v454 = and_r(v2, v453);
								v455 = any(&v454);
								if v455 {
									v460 = v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
									{ let b = bits(&v454); let xs = words1(splat(((!1u32.wrapping_shl(((v157 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v460 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
									break 'b27;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v163 = any(&v2);
						if v163 {
							v467 = v157.wrapping_add(v151);
							if v163 {
								if ((v467 < v153)) {
									v157 = v467;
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i856b535819da5635(cx: Cx, st: *mut u8) -> u32 {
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
					v139 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(0u64), v119);
					v142 = v139;
					break 'b15;
				} else {
					v142 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				if ((1u32 < v69)) {
					v146 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(32u64), v119);
					v149 = v146;
					break 'b21;
				} else {
					v149 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v153 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(64u64), v119);
					v156 = v153;
					break 'b24;
				} else {
					v156 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v160 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(96u64), v119);
					v163 = v160;
					break 'b27;
				} else {
					v163 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v167 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(128u64), v119);
					v170 = v167;
					break 'b30;
				} else {
					v170 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v174 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(160u64), v119);
					v177 = v174;
					break 'b33;
				} else {
					v177 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v181 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(192u64), v119);
					v184 = v181;
					break 'b36;
				} else {
					v184 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v188 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(224u64), v119);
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
							v221 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(256u64), v119);
							v224 = v221;
							break 'b45;
						} else {
							v224 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v228 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(288u64), v119);
							v231 = v228;
							break 'b51;
						} else {
							v231 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v235 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(320u64), v119);
							v238 = v235;
							break 'b57;
						} else {
							v238 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v242 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(352u64), v119);
							v245 = v242;
							break 'b65;
						} else {
							v245 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						if ((12u32 < v69)) {
							v249 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(384u64), v119);
							v252 = v249;
							break 'b74;
						} else {
							v252 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						if ((13u32 < v69)) {
							v256 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(416u64), v119);
							v259 = v256;
							break 'b82;
						} else {
							v259 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v263 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(448u64), v119);
							v266 = v263;
							break 'b88;
						} else {
							v266 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v270 = i73bb1f064b91ec6f(cx, fp.wrapping_add(27648), v127, v21.wrapping_add(480u64), v119);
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
	(st.add(576) as *mut u32).write_unaligned(v73);
	(st.add(592) as *mut u32).write_unaligned(v110);
	(st.add(608) as *mut R<1>).write_unaligned(v112);
	(st.add(672) as *mut R<1>).write_unaligned(v113);
	(st.add(736) as *mut R<1>).write_unaligned(v121);
	(st.add(800) as *mut R<1>).write_unaligned(v126);
	(st.add(864) as *mut R<1>).write_unaligned(v127);
	(st.add(928) as *mut bool).write_unaligned(v128);
	(st.add(944) as *mut R<1>).write_unaligned(v134);
	(st.add(1008) as *mut R<1>).write_unaligned(v135);
	return 1;
}

/// `clearBucketsBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e45130bb51adb92(cx: Cx, k: R<1>) {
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
	let mut v10: u64;
	let mut v11: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v91: u32;
	let mut v98: bool;
	let mut v100: bool;
	let mut v103: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v151: u32;
	let mut v155: u16;
	let mut v156: u32;
	let mut v157: bool;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v173: u64;
	let mut v180: u64;
	let mut v183: u64;
	let mut v184: u32;
	let mut v188: bool;
	let mut v161: bool;
	let mut v193: u64;
	let mut v251: u32;
	let mut v196: u32;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: u32;
	let mut v205: u32;
	let mut v218: u32;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v235: u32;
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
		v26 = (((v1 as u64)) as *const u32).read_unaligned();
		v28 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v10 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
		v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v64 = iota(cx.lid0);
		v65 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v71 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v72 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v73 = v71.wrapping_mul(v72);
			v77 = v73;
			break 'b12;
		} else {
			v75 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v77 = v75;
			break 'b12;
		}
	}
	v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v78 >= v26)) {
		return;
	} else {
		v82 = (v78 as u64);
		v83 = v82.wrapping_mul(28u64);
		v84 = v3.wrapping_add(v83);
		v86 = (((v84.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v86 != 0u32)) {
			return;
		} else {
			v91 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v91 == 0u32)) {
				return;
			} else {
				if ((v63 >= v32)) {
					return;
				} else {
					'b23: {
						v98 = (v65 == 0u32);
						if v98 {
							v100 = (v63 == 0u32);
							v103 = v100;
							break 'b23;
						} else {
							v103 = v98;
							break 'b23;
						}
					}
					'b26: {
						if v103 {
							v105 = ceq_r(v64, splat(0u32 as u32));
							v108 = v105;
							break 'b26;
						} else {
							v108 = splat(if v103 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					'b29: {
						v109 = v108;
						v110 = and_r(v0, v109);
						v111 = any(&v110);
						if v111 {
							(((v9.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v120 = (((v5.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
					if ((v120 == 0u32)) {
						return;
					} else {
						v126 = (((v2.wrapping_add(v83).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v127 = (fp as u64).wrapping_add(13312);
						core::ptr::write_bytes((v127 as u64) as *mut u8, 0, 12);
						core::ptr::write_bytes((v127 as u64) as *mut u8, 0, 8);
						(((v127 as u64)) as *mut i32).write_unaligned((0i64 as i32));
						v131 = (fp as u64).wrapping_add(13316);
						(((v131 as u64)) as *mut i32).write_unaligned((0i64 as i32));
						v133 = (fp as u64).wrapping_add(13320);
						(((v133 as u64)) as *mut i32).write_unaligned((0i64 as i32));
						v135 = v78.wrapping_mul(v30);
						v139 = v6.wrapping_add((((v135.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v140 = (v135 as u64);
						v142 = v7.wrapping_add(v140.wrapping_mul(12u64));
						v146 = v8.wrapping_add((((v135.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v148 = v4.wrapping_add(v140.wrapping_mul(2u64));
						if ((v65 < v120)) {
							v151 = v65;
							'l34: loop {
								'b37: {
									v155 = (((v148.wrapping_add((((v151 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
									v156 = (v155 as u32);
									v157 = (v63 == 0u32);
									if v157 {
										v163 = ceq_r(v64, splat(0u32 as u32));
										v166 = v163;
										break 'b37;
									} else {
										v166 = splat(if v157 { u32::MAX } else { 0 });
										break 'b37;
									}
								}
								'b40: {
									v167 = v166;
									v168 = and_r(v0, v167);
									v169 = any(&v168);
									if v169 {
										v173 = v142.wrapping_add((((v155 as u64)).wrapping_mul(12u64)));
										core::ptr::copy((v127 as u64) as *const u8, (v173 as u64) as *mut u8, 12);
										break 'b40;
									} else {
										break 'b40;
									}
								}
								'b43: {
									v180 = v146.wrapping_add((((v156.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
									v183 = v180.wrapping_add((((v63 as u64)).wrapping_mul(4u64)));
									v184 = (((v183 as u64)) as *const u32).read_unaligned();
									if ((v184 == 0u32)) {
										break 'b43;
									} else {
										v188 = any(&v0);
										if v188 {
											'b54: {
												v193 = v139.wrapping_add((((v156.wrapping_mul(v126) as u64)).wrapping_mul(12u64)));
												if v188 {
													if ((v184 != 0u32)) {
														v196 = v184;
														'l57: loop {
															'b63: {
																v199 = (((v196 & 0u32.wrapping_sub(v196))).leading_zeros() as u32);
																v200 = 31u32.wrapping_sub(v199);
																v202 = (v196 & v196.wrapping_sub(1u32));
																v205 = v63.wrapping_mul(32u32).wrapping_add(v200).wrapping_mul(32u32);
																if v188 {
																	v218 = 0u32;
																	'l62: loop {
																		'b68: {
																			v220 = add_r(splat(v205.wrapping_add(v218) as u32), v64);
																			v222 = clt_r(v220, splat(v126 as u32));
																			v223 = and_r(v0, v222);
																			v224 = any(&v223);
																			if v224 {
																				cpy(at(0u64.wrapping_add((v193 as u64)), v220, 12), [(v127 as u64); 16], &v223, 12);
																				break 'b68;
																			} else {
																				break 'b68;
																			}
																		}
																		if v188 {
																			v235 = v218.wrapping_add(16u32);
																			if v188 {
																				if ((v235 < 32u32)) {
																					v218 = v235;
																					continue 'l62;
																				} else {
																					break 'b63;
																				}
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																} else {
																	break 'b63;
																}
															}
															if v188 {
																if ((v202 != 0u32)) {
																	v196 = v202;
																	continue 'l57;
																} else {
																	break 'b54;
																}
															} else {
																break 'b54;
															}
														}
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											}
											v208 = ceq_r(v64, splat(0u32 as u32));
											v209 = and_r(v0, v208);
											v210 = any(&v209);
											if v210 {
												(((v183 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b43;
											} else {
												break 'b43;
											}
										} else {
											break 'b43;
										}
									}
								}
								v161 = any(&v0);
								if v161 {
									v251 = v151.wrapping_add(v77);
									if v161 {
										if ((v251 < v120)) {
											v151 = v251;
											continue 'l34;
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
	}
}

/// `predictForestKernel`'s region 1 (Split(635, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i948962ddf43dca8b(cx: Cx, st: *mut u8) -> u32 {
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
			v644 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v125, v644, v118); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v649 = add_r(v644, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v126, v649, v118); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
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
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v676, v678, v641); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v683 = add_r(v678, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v677, v683, v641); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `markCodesKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95f0aef673703b02(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v33: u32;
	let mut v38: u32;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v52 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v46.0[r])));
		v54 = clt_r(v52, splat(v12 as u32));
		v55 = bic_r(v46, v54);
		v56 = bsl_r(v55, splat(v12 as u32), v52);
		{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(1u32 as u32), v56, v46); for r in 0..1 { scatter_u32((0u64.wrapping_add((v4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `numericBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia001cc1bb06c6626(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v71: R<1>;
	let mut v78: bool;
	let mut v84: bool;
	let mut v80: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v82: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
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
			v56 = cat_w(v49, R([vdupq_n_u32(0); 1]));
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
								v97 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v76, v77).0[r], vdupq_n_s32(-1))));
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
		{ let v: R<1> = v71; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v53.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(515, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia029d14bafc6ace9(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<1>;
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v525: R<1>;
	let mut v530: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v539: u32;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v559: R<1>;
	let mut v564: R<1>;
	let mut v544: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v575: u32;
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
	v135 = (st.add(448) as *const R<1>).read_unaligned();
	v136 = (st.add(512) as *const R<1>).read_unaligned();
	if ((v73 == 1u32)) {
		if v129 {
			v525 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v135, v525, v128); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v530 = add_r(v525, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v136, v530, v128); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v521 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v522 = and_r(v19, v521);
		v523 = any(&v522);
		if v523 {
			'b11: {
				if v523 {
					if ((0u32 < v73)) {
						(v539, v540, v541) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v544 = mul_r(splat(2u32 as u32), add_r(splat(v539.wrapping_mul(v110) as u32), v112));
							v548 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v544.0[r], v522.0[r])));
							v549 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v540.0[r], v548.0[r])));
							v550 = add_r(v544, splat(1u32 as u32));
							v554 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v550.0[r], v522.0[r])));
							v555 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v541.0[r], v554.0[r])));
							if v523 {
								v575 = v539.wrapping_add(1u32);
								if v523 {
									if ((v575 < v73)) {
										(v539, v540, v541) = (v575, v549, v555);
										continue 'l12;
									} else {
										(v557, v558) = (v549, v555);
										break 'b11;
									}
								} else {
									(v557, v558) = (v549, v555);
									break 'b11;
								}
							} else {
								(v557, v558) = (v549, v555);
								break 'b11;
							}
						}
					} else {
						(v557, v558) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v557, v558) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v559 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v557, v559, v522); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v564 = add_r(v559, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v558, v564, v522); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `predictForestKernel`'s region 1 (Split(636, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0ed7936ba552bca(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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
	v66 = (st.add(80) as *const u32).read_unaligned();
	v105 = (st.add(96) as *const u32).read_unaligned();
	v107 = (st.add(112) as *const R<1>).read_unaligned();
	v108 = (st.add(176) as *const R<1>).read_unaligned();
	v116 = (st.add(240) as *const R<1>).read_unaligned();
	v117 = (st.add(304) as *const R<1>).read_unaligned();
	v119 = (st.add(368) as *const R<1>).read_unaligned();
	v120 = (st.add(432) as *const bool).read_unaligned();
	v126 = (st.add(448) as *const R<1>).read_unaligned();
	v127 = (st.add(512) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v120 {
			v646 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v126, v646, v119); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v651 = add_r(v646, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v127, v651, v119); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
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
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v678, v680, v643); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v685 = add_r(v680, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v679, v685, v643); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `rowBucketOf`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7ac179bd401241e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a5: R<1>) -> R<1> {
	let a1: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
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
	let mut v140: R<1>;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v137: R<1>;
	let mut v144: bool;
	let mut v138: R<1>;
	let mut v150: bool;
	let mut v146: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v148: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: u32;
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
						(v140, v141, v142, v143) = (v120, 0u32, splat(0u32 as u32), v132);
						'l14: loop {
							'b20: {
								v144 = any(&v140);
								if v144 {
									'b21: {
										v150 = (v141 < 32u32);
										if v150 {
											v154 = bsl_r(v140, clt_r(v142, v143), splat(if v150 { u32::MAX } else { 0 }));
											v157 = v154;
											break 'b21;
										} else {
											v157 = splat(if v150 { u32::MAX } else { 0 });
											break 'b21;
										}
									}
									v158 = v157;
									v159 = and_r(v140, v158);
									v160 = any(&v159);
									if v160 {
										v163 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v142, v143).0[r], vdupq_n_s32(-1))));
										v167 = lda_u64(add64(v130, mul64(cat_w(v163, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v159);
										v169 = lt64s(v167, v116);
										v170 = and_r(v159, v169);
										v171 = bic_r(v159, v169);
										v173 = bsl_r(v170, add_r(v163, splat(1u32 as u32)), v142);
										v174 = bsl_r(v171, v163, v143);
										if v160 {
											v177 = v141.wrapping_add(1u32);
											(v140, v141, v142, v143) = (v159, v177, v173, v174);
											continue 'l14;
										} else {
											v146 = v173;
											break 'b20;
										}
									} else {
										v146 = v142;
										break 'b20;
									}
								} else {
									v146 = v142;
									break 'b20;
								}
							}
							v148 = bsl_r(v120, add_r(v134, v146), v122);
							v137 = v148;
							break 'b15;
						}
					} else {
						v137 = v122;
						break 'b15;
					}
				}
				v138 = bsl_r(v90, v137, v89);
				v61 = v138;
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

/// `rowBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae7bb48de328a01d(cx: Cx) {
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
								v107 = ia7ac179bd401241e(cx, fp.wrapping_add(11264), v99, v68, v89);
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

/// `predictValuesForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib590eec2bfce9331(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => icf97011b9bf78cf9(cx, k, st),
		1 => ia029d14bafc6ace9(cx, k, st),
		_ => 4294967295,
	}
}

/// `updatePartitionNumbersBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic56ab0217e35b2ff(cx: Cx) {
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
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v81: R<1>;
	let mut v71: u32;
	let mut v76: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v90: u32;
	let mut v93: R<1>;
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
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v157: u32;
	let mut v159: bool;
	let mut v170: u32;
	let mut v179: u32;
	let mut v180: u32;
	let mut v182: u32;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v163: u32;
	let mut v195: R<1>;
	let mut v199: R<1>;
	let mut v197: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: u16;
	let mut v203: i32;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v265: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<2>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v278: R<2>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v297: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v320: R<1>;
	let mut v329: R<1>;
	let mut v333: R<2>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v343: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v364: R<1>;
	let mut v365: u32;
	let mut v366: u32;
	let mut v367: R<1>;
	let mut v368: u32;
	let mut v370: u32;
	let mut v371: u32;
	let mut v373: u32;
	let mut v357: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v381: R<1>;
	let mut v382: u32;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v426: u32;
	let mut v387: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v430: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v403: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<1>;
	let mut v415: R<1>;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v422: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v442: u64;
	let mut v446: R<1>;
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
				v150 = { let mut _a = [0u32; 16]; vst1q_u32(_a.as_mut_ptr(), R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v81.0[r], vdupq_n_s32(-4)))).0[0]); splat(_a[0]) };
				v151 = v92.checked_div(16u32).unwrap_or(0);
				v153 = v46.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v154 = (words1(v150)[first(&v2) & 15] as u32);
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
									v189 = add64(splat64(v123 as u64), mul64(cat_w(v183, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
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
												v213 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v209.0[r], v185.0[r])));
												v214 = v213;
												v215 = and_r(v214, splat((2147483647i64 as i32) as u32));
												v216 = add_r(v209, splat(1u32 as u32));
												v220 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v216.0[r], v185.0[r])));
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
										v237 = add64(splat64(v143 as u64), mul64(cat_w(v200, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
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
												v265 = add64(splat64(v141 as u64), mul64(cat_w(v247, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
												v267 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v246, v247), 40);
												v268 = and_r(v267, splat(65535u32 as u32));
												v269 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v267.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))));
												v271 = mul64(cat_w(v268, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
												v273 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v268.0[r], v246.0[r])));
												v275 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v15 as u64))) as *const u32, v268.0[r], v246.0[r])));
												v278 = add64(splat64(v14 as u64), mul64(cat_w(v275, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v280 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v16 as u64))) as *const u32, v268.0[r], v246.0[r])));
												v281 = mul_r(v280, v183);
												v282 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v281.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
												v283 = and_r(v281, splat(31u32 as u32));
												v287 = lda_u32(add64(v278, mul64(cat_w(v282, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v246);
												v288 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v287.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v283.0[r], vdupq_n_u32(31)))))));
												v291 = cgt_r(add_r(v283, v280), splat(32u32 as u32));
												v292 = and_r(v246, v291);
												v297 = lda_u32(add64(v278, mul64(cat_w(add_r(v282, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v292);
												v301 = bsl_r(v292, orr_r(v288, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v297.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v283).0[r], vdupq_n_u32(31))))))), v288);
												v304 = and_r(v301, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v280.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)));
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
															v333 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v329, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v335 = and_r(v304, splat(0xffff));
															v336 = clt_r(v335, splat(512u32 as u32));
															v337 = v336;
															v338 = and_r(v315, v337);
															v343 = lda_u32(add64(v333, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v335.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v338);
															v350 = and_r(ceq_r(and_r(v336, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v343.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v335, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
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
											v322 = cne_r(v320, R([vdupq_n_u32(0); 1]));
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
										stj_u16(v260, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v251.0[r])))))), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(((((v182 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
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
												v381 = { let b = bits(&v377); let x = (v373 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v129 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v382 = (words1(v381)[first(&v377) & 15] as u32);
												v383 = bsl_r(v377, splat(v382 as u32), splat(0u32 as u32));
												v386 = v383;
												break 'b55;
											} else {
												v386 = splat(0u32 as u32);
												break 'b55;
											}
										}
										v387 = { let mut _a = [0u32; 16]; vst1q_u32(_a.as_mut_ptr(), v386.0[0]); splat(_a[0]) };
										v393 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v370 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v93, splat(0xffff)).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										v394 = any(&v367);
										if v394 {
											v398 = ld_u8((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v367, v251), 1);
											v399 = v398;
											v400 = add_r(v387, v393);
											v403 = add64(splat64(v133 as u64), mul64(cat_w(v400, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
											{ let i = words1(v400); stj_u32(v367, v183, |j| ((0u64.wrapping_add((v133 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											{ let i = words1(v400); stj_u16(v367, v251, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											{ let i = words1(v400); stj_u16(v367, v399, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v409 = add64(v403, splat64(8u64 as u64));
											v410 = add64(v409, splat64(0u64 as u64));
											v411 = mul_r(splat(2u32 as u32), v183);
											v415 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v411.0[r], v367.0[r])));
											{ let i = words1(v400); stj_u32(v367, v415, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v417 = add64(v409, splat64(4u64 as u64));
											v418 = add_r(v411, splat(1u32 as u32));
											v422 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v418.0[r], v367.0[r])));
											{ let i = words1(v400); stj_u32(v367, v422, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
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
										{ let b = bits(&v436); let xs = words1(splat(((!1u32.wrapping_shl(((v157 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v442 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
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

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic75d6536962950c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u16;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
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
		v13 = mul_r(a1, a2);
		v14 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-5))));
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = a1;
		v22 = { let w0 = words1(v17); let w1 = words1(and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(v17, v23), splat(0xffff));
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

