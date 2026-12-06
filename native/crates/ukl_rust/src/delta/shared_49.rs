//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `docs_of_docs_of_inner`, called.
pub(super) unsafe extern "C" fn i94560a71a3e6fc07(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v14: R<2>;
	let mut v59: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v77: u32;
	let mut v81: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: u64;
	let mut v108: u32;
	let mut v109: bool;
	let mut v123: R<2>;
	let mut v120: u32;
	let mut v121: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: u32;
	let mut v136: R<2>;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v140: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v137: R<2>;
	let mut v158: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v184: u64;
	let mut v185: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v407: u64;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v411: u64;
	let mut v412: u32;
	let mut v413: i64;
	let mut v417: i64;
	let mut v415: i64;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: R<4>;
	let mut v203: u64;
	let mut v207: R<2>;
	let mut v419: u64;
	let mut v421: R<2>;
	let mut v424: u64;
	let mut v427: u64;
	let mut v225: u32;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v214: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: u32;
	let mut v226: R<4>;
	let mut v228: u64;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v234: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<4>;
	let mut v302: u32;
	let mut v244: u32;
	let mut v252: u32;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v254: u64;
	let mut v255: R<4>;
	let mut v257: R<4>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: R<4>;
	let mut v306: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v270: u32;
	let mut v278: u32;
	let mut v313: u32;
	let mut v314: u32;
	let mut v280: u64;
	let mut v281: R<4>;
	let mut v283: R<4>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v323: R<4>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: R<4>;
	let mut v331: R<2>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v335: R<2>;
	let mut v340: R<2>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v344: R<2>;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v367: R<2>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v385: R<2>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v292: u32;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v399: u32;
	v14 = k;
	v59 = 0u32;
	v67 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3 as u64)) as *const u32).read_unaligned();
	v71 = (fp as u64).wrapping_add(8704);
	v72 = (fp as u64).wrapping_add(14336);
	i871f2def329154fc(cx, fp.wrapping_add(27648), v14[0], v14[1]);
	v74 = (fp as u64).wrapping_add(44544);
	core::ptr::copy((v74 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v77 = i21caf6f2fed31640(cx, fp.wrapping_add(27648), v14[0], v14[1], a29);
	if ((v77 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v81 = i7ae4700ab417ae6a(cx, fp.wrapping_add(27648), v14[0], v14[1], v77);
			v85 = a1.wrapping_add((((v77.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v88 = a2.wrapping_add(((v77.wrapping_mul(v69) as u64)));
			v94 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v95 = a4.wrapping_add(v94);
			v96 = a5.wrapping_add(v94);
			v97 = a29.wrapping_sub(v81);
			v99 = ceq_r(a30, splat(0u32 as u32));
			v100 = and_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v103 = a27.wrapping_add(0u64);
					v108 = (((v95.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = (v97 >= v108);
					if v109 {
						v123 = splat(if v109 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v120 = (((v96.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v121 = (v120 != 0u32);
							if v121 {
								v136 = splat(if v121 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v132 = (((v96.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v134 = bsl_r(v100, splat(if ((v132 != 0u32)) { u32::MAX } else { 0 }), splat(if v121 { u32::MAX } else { 0 }));
								v136 = v134;
								break 'b13;
							}
						}
						v137 = bsl_r(v100, v136, splat(if v109 { u32::MAX } else { 0 }));
						v123 = v137;
						break 'b8;
					}
				}
				v124 = v123;
				v125 = bic_r(v100, v124);
				v127 = (words2(bsl_r(v125, splat(0u32 as u32), splat(1u32 as u32)))[first(&v100) & 7] as u32);
				(((v103 as u64)) as *mut u32).write_unaligned(v127);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v114 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v115 = (v114 != 0u32);
		if v115 {
			return ;
		} else {
			'b16: {
				v140 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v88 as u64) as *const u8, (v140 as u64) as *mut u8, 24);
				v143 = (((v85.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v144 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v14[0], v14[1], v71, v143);
				v146 = (((v85.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v14[0], v14[1], v71, v146);
				v148 = (((v140 as u64)) as *const u64).read_unaligned();
				v149 = (v148 as u32);
				v151 = (((v144.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v153 = (((v144.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v151 < v153)) {
					v158 = v151;
					break 'b16;
				} else {
					v158 = v153;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v158)) {
					(v161, v162, v163, v164) = (0u32, 4294967295u32, 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v165 = add_r(splat(v161 as u32), a30);
							v166 = clt_r(v165, splat(v158 as u32));
							v167 = v166;
							v168 = and_r(v14, v167);
							v169 = any(&v168);
							if v169 {
								v184 = (((v144.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v185 = mul_r(splat(4u32 as u32), v165);
								v190 = ld_u32((0u64.wrapping_add((v184 as u64)).wrapping_add((v144 as u64))) as *const u8, ix_on(v168, v185), 1);
								v192 = bsl_r(v168, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v190.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v166);
								v195 = v192;
								break 'b25;
							} else {
								v195 = v166;
								break 'b25;
							}
						}
						'b33: {
							v196 = v195;
							v197 = and_r(v14, v196);
							v198 = any(&v197);
							if v198 {
								'b35: {
									v200 = (fp as u64).wrapping_add(21004);
									v201 = (((v200 as u64)) as *const u32).read_unaligned();
									v202 = fla((fp as u64).wrapping_add(24064), 12);
									v203 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v71 as u64) as *const u8, (v203 as u64) as *mut u8, 176);
									if v198 {
										v225 = 0u32;
										'l34: loop {
											v226 = fla((fp as u64).wrapping_add(34560), 32);
											v228 = ((v225 as u64)).wrapping_mul(8u64);
											v229 = add64(v226, splat64(v228 as u64));
											v231 = ie1691c7da75cbff1(cx, fp.wrapping_add(36352), v197[0], v197[1], v144, v165[0], v165[1], v201.wrapping_add(v225));
											stj_u64(v197, v231, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v228 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v198 {
												v244 = v225.wrapping_add(1u32);
												if v198 {
													if ((v244 < 4u32)) {
														v225 = v244;
														continue 'l34;
													} else {
														break 'b35;
													}
												} else {
													break 'b35;
												}
											} else {
												break 'b35;
											}
										}
									} else {
										break 'b35;
									}
								}
								'b46: {
									v234 = fla((fp as u64).wrapping_add(34560), 32);
									v235 = { let c0: R<4> = splat64(v203 as u64); let c1: R<2> = splat(v149 as u32); i2c0feb4df22f1b3a(cx, fp.wrapping_add(36352), v197[0], v197[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v234[0], v234[1], v234[2], v234[3], v202[0], v202[1], v202[2], v202[3]) };
									v236 = bsl_r(v197, v235, splat(if false { u32::MAX } else { 0 }));
									v237 = (fp as u64).wrapping_add(21008);
									v238 = (((v237 as u64)) as *const u32).read_unaligned();
									v239 = fla((fp as u64).wrapping_add(24576), 12);
									core::ptr::copy((v71 as u64) as *const u8, (v203 as u64) as *mut u8, 176);
									if v198 {
										v252 = 0u32;
										'l45: loop {
											v254 = ((v252 as u64)).wrapping_mul(8u64);
											v255 = add64(v234, splat64(v254 as u64));
											v257 = ie1691c7da75cbff1(cx, fp.wrapping_add(36352), v197[0], v197[1], v144, v165[0], v165[1], v238.wrapping_add(v252));
											stj_u64(v197, v257, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v254 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v198 {
												v270 = v252.wrapping_add(1u32);
												if v198 {
													if ((v270 < 4u32)) {
														v252 = v270;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v260 = { let c0: R<4> = splat64(v203 as u64); let c1: R<2> = splat(v149 as u32); i2c0feb4df22f1b3a(cx, fp.wrapping_add(36352), v197[0], v197[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v234[0], v234[1], v234[2], v234[3], v239[0], v239[1], v239[2], v239[3]) };
									v262 = bsl_r(v197, and_r(v260, v236), splat(if false { u32::MAX } else { 0 }));
									v263 = (fp as u64).wrapping_add(21012);
									v264 = (((v263 as u64)) as *const u32).read_unaligned();
									v265 = fla((fp as u64).wrapping_add(25088), 12);
									core::ptr::copy((v71 as u64) as *const u8, (v203 as u64) as *mut u8, 176);
									if v198 {
										v278 = 0u32;
										'l58: loop {
											v280 = ((v278 as u64)).wrapping_mul(8u64);
											v281 = add64(v234, splat64(v280 as u64));
											v283 = ie1691c7da75cbff1(cx, fp.wrapping_add(36352), v197[0], v197[1], v144, v165[0], v165[1], v264.wrapping_add(v278));
											stj_u64(v197, v283, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v280 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v198 {
												v292 = v278.wrapping_add(1u32);
												if v198 {
													if ((v292 < 4u32)) {
														v278 = v292;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v286 = { let c0: R<4> = splat64(v203 as u64); let c1: R<2> = splat(v149 as u32); i2c0feb4df22f1b3a(cx, fp.wrapping_add(36352), v197[0], v197[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v234[0], v234[1], v234[2], v234[3], v265[0], v265[1], v265[2], v265[3]) };
								v288 = bsl_r(v197, and_r(v286, v262), splat(if false { u32::MAX } else { 0 }));
								v207 = v288;
								break 'b33;
							} else {
								v207 = splat(if false { u32::MAX } else { 0 });
								break 'b33;
							}
						}
						'b42: {
							v208 = fla((fp as u64).wrapping_add(26112), 8);
							v209 = v207;
							v210 = bic_r(v14, v209);
							v211 = bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32));
							v212 = fla((fp as u64).wrapping_add(26368), 4);
							i3d4fd505a370fe8b(cx, fp.wrapping_add(27648), v14[0], v14[1], v211[0], v211[1], a30[0], a30[1], a31, a27);
							v214 = fla((fp as u64).wrapping_add(30720), 8);
							cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(30720), &v14, 8);
							v219 = and_r(v195, ceq_r(v207, R([vdupq_n_u32(0); 2])));
							v220 = bic_r(v14, v219);
							v222 = { let c0: R<2> = bsl_r(v220, splat(4294967295u32 as u32), v165); i1680ec648c3850be(cx, fp.wrapping_add(27648), v14[0], v14[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
							if ((v222 < v162)) {
								v302 = v222;
								break 'b42;
							} else {
								v302 = v162;
								break 'b42;
							}
						}
						'b55: {
							v303 = and_r(v14, v209);
							v304 = any(&v303);
							if v304 {
								v306 = fla((fp as u64).wrapping_add(25096), 12);
								v307 = ld_u32(((fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
								v308 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v307.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
								v311 = v308;
								break 'b55;
							} else {
								v311 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v313 = { let c0: R<2> = bsl_r(v210, splat(0u32 as u32), v311); ie37235c5b47f07a6(cx, fp.wrapping_add(27648), v14[0], v14[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
							v314 = v163.wrapping_add(v313);
							if v304 {
								v316 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v318 = mul_r(splat(8u32 as u32), add_r(v164, v316));
								v321 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(0u32 as u32))));
								v323 = add64(splat64(v147 as u64), cat_w(v321, R([vdupq_n_u32(0); 2])));
								v324 = (fp as u64).wrapping_add(21000);
								v325 = (((v324 as u64)) as *const u32).read_unaligned();
								v326 = ie1691c7da75cbff1(cx, fp.wrapping_add(27648), v303[0], v303[1], v144, v165[0], v165[1], v325);
								{ let i = words2(v321); stj_u64(v303, v326, |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v331 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(1u32 as u32))));
								v333 = add64(splat64(v147 as u64), cat_w(v331, R([vdupq_n_u32(0); 2])));
								v334 = fla((fp as u64).wrapping_add(24064), 12);
								v335 = ld_u32(((fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
								{ let i = words2(v331); stj_u64(v303, cat_w(v335, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v340 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(2u32 as u32))));
								v342 = add64(splat64(v147 as u64), cat_w(v340, R([vdupq_n_u32(0); 2])));
								v343 = fla((fp as u64).wrapping_add(24576), 12);
								v344 = ld_u32(((fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
								{ let i = words2(v340); stj_u64(v303, cat_w(v344, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(3u32 as u32))));
								v351 = add64(splat64(v147 as u64), cat_w(v349, R([vdupq_n_u32(0); 2])));
								v352 = fla((fp as u64).wrapping_add(25088), 12);
								v353 = ld_u32(((fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
								{ let i = words2(v349); stj_u64(v303, cat_w(v353, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(4u32 as u32))));
								v360 = add64(splat64(v147 as u64), cat_w(v358, R([vdupq_n_u32(0); 2])));
								v361 = fla((fp as u64).wrapping_add(24068), 12);
								v362 = ld_u32(((fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
								{ let i = words2(v358); stj_u64(v303, cat_w(v362, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(5u32 as u32))));
								v369 = add64(splat64(v147 as u64), cat_w(v367, R([vdupq_n_u32(0); 2])));
								v370 = fla((fp as u64).wrapping_add(24072), 12);
								v371 = ld_u32(((fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
								{ let i = words2(v367); stj_u64(v303, cat_w(v371, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(6u32 as u32))));
								v378 = add64(splat64(v147 as u64), cat_w(v376, R([vdupq_n_u32(0); 2])));
								v379 = fla((fp as u64).wrapping_add(24580), 12);
								v380 = ld_u32(((fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
								{ let i = words2(v376); stj_u64(v303, cat_w(v380, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(7u32 as u32))));
								v387 = add64(splat64(v147 as u64), cat_w(v385, R([vdupq_n_u32(0); 2])));
								v388 = fla((fp as u64).wrapping_add(24584), 12);
								v389 = ld_u32(((fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
								{ let i = words2(v385); stj_u64(v303, cat_w(v389, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v394 = fla((fp as u64).wrapping_add(26116), 8);
						v395 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v396 = add_r(v164, v395);
						v397 = any(&v14);
						if v397 {
							v399 = v161.wrapping_add(a31);
							if v397 {
								if ((v399 < v158)) {
									(v161, v162, v163, v164) = (v399, v302, v314, v396);
									continue 'l19;
								} else {
									(v171, v172, v173) = (v302, v396, v314);
									break 'b20;
								}
							} else {
								(v171, v172, v173) = (v302, v396, v314);
								break 'b20;
							}
						} else {
							(v171, v172, v173) = (v302, v396, v314);
							break 'b20;
						}
					}
				} else {
					(v171, v172, v173) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v176 = cne_r(a30, splat(0u32 as u32));
			v177 = and_r(v14, v176);
			v178 = bic_r(v14, v177);
			v179 = any(&v178);
			if v179 {
				'b30: {
					v407 = v147.wrapping_add(336u64);
					if ((v171 != 4294967295u32)) {
						v411 = (fp as u64).wrapping_add(21000);
						v412 = (((v411 as u64)) as *const u32).read_unaligned();
						v413 = i02046eb0ff24ad87(cx, fp.wrapping_add(27648), v178[0], v178[1], v144, v171, v412);
						v417 = v413;
						break 'b30;
					} else {
						v415 = (9223372036854775808u64 as i64);
						v417 = v415;
						break 'b30;
					}
				}
				(((v407 as u64)) as *mut i64).write_unaligned(v417);
				v419 = v147.wrapping_add(320u64);
				v421 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v172));
				(((v419 as u64)) as *mut u64).write_unaligned((l64(cat_w(v421, R([vdupq_n_u32(0); 2])))[last(&v178)] as u64));
				v424 = v147.wrapping_add(328u64);
				(((v424 as u64)) as *mut u64).write_unaligned((l64(cat_w(v172, R([vdupq_n_u32(0); 2])))[last(&v178)] as u64));
				v427 = v147.wrapping_add(344u64);
				(((v427 as u64)) as *mut u64).write_unaligned(((v173 as u64)));
				(((v96.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v178)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `k0_index_one`, called.
pub(super) unsafe extern "C" fn i9479519f78a7656a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v21: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = a0.wrapping_add(360u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = (v11 as u32);
		if ((v12 == 0u32)) {
			v21 = 0u32;
			break 'b3;
		} else {
			v19 = (((a0.wrapping_add(((v12.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = v19;
			break 'b3;
		}
	}
	v22 = (((v10 as u64)) as *const u64).read_unaligned();
	v24 = ((v22 as u32)).wrapping_add(32u32);
	v25 = (fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v25 as u64) as *mut u8, 0, 16);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v28 = (fp as u64).wrapping_add(1028);
	(((v28 as u64)) as *mut u32).write_unaligned(0u32);
	v30 = (fp as u64).wrapping_add(1032);
	(((v30 as u64)) as *mut u32).write_unaligned(0u32);
	v32 = (fp as u64).wrapping_add(1036);
	(((v32 as u64)) as *mut u32).write_unaligned(0u32);
	v36 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v37 = id8b520fa8fea28e1(cx, fp.wrapping_add(2560), v1[0], v1[1], v36[0], v36[1], 0u32, v25);
	v38 = v21.wrapping_sub(1u32);
	v39 = and_r(v37, splat(v38 as u32));
	(v41, v42, v43) = (v1, v39, v4);
	'l4: loop {
		v45 = a0.wrapping_add(((v24 as u64)));
		v46 = mul_r(splat(4u32 as u32), v42);
		v49 = { let mut b = bits(&v41); let mut o = [0; 8]; if b != 0 { let _ix = words2(v46); let _ab: u64 = 0u64.wrapping_add((v45 as u64)); let xs = words2(splat(0u32 as u32)); let ys = words2(a1); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
		v51 = ceq_r(v49, splat(0u32 as u32));
		v52 = and_r(v41, v51);
		v53 = orr_r(v43, v52);
		v54 = bic_r(v41, v53);
		v55 = any(&v54);
		if v55 {
			v58 = and_r(add_r(v42, splat(1u32 as u32)), splat(v38 as u32));
			if v55 {
				(v41, v42, v43) = (v54, v58, v53);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sw_of`, called.
pub(super) unsafe extern "C" fn i94ab59ce08ed8976(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v7: R<2>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<4>;
	let mut v63: R<4>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v90: R<2>;
	let mut v97: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v163: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v174: R<4>;
	'b3: {
		v7 = k;
		v51 = fla((fp as u64).wrapping_add(17664), 216);
		v52 = (l64(a1)[first(&v7) & 7] as u64);
		v54 = eq64(a1, splat64(v52 as u64));
		v55 = bic_r(v7, v54);
		v56 = any(&v55);
		if v56 {
			i335b8ffbb0f1ac2c(cx, fp.wrapping_add(29696), v7[0], v7[1], a1[0], a1[1], a1[2], a1[3]);
			v59 = fla((fp as u64).wrapping_add(45568), 216);
			cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(45568), &v7, 216);
			break 'b3;
		} else {
			i7e1d645dab415074(cx, fp.wrapping_add(29696), v7[0], v7[1], v52);
			v63 = fla((fp as u64).wrapping_add(45568), 216);
			cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(45568), &v7, 216);
			break 'b3;
		}
	}
	v67 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(0u64)) as *const u8, iota(0), 216);
	v69 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(8u64)) as *const u8, iota(0), 216);
	v71 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(12u64)) as *const u8, iota(0), 216);
	v73 = lda_u32(add64(a1, splat64(212u64 as u64)), v7);
	v75 = mul_r(add_r(v67, v69), a2);
	v76 = (!63u32);
	v78 = ((383u32 & v76)).wrapping_add(4194304u32);
	v81 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(v73, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
	v85 = and_r(add_r(add_r(splat(v78 as u32), mul_r(splat(8u32 as u32), v73)), splat(63u32 as u32)), splat(v76 as u32));
	v90 = and_r(add_r(add_r(v85, mul_r(splat(8u32 as u32), add_r(v81, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v76 as u32));
	v97 = and_r(add_r(add_r(v90, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v73.0[r], vdupq_n_s32(-10)); r += 1; } R(_o) }), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v76 as u32));
	v101 = and_r(add_r(add_r(v97, mul_r(splat(8u32 as u32), v75)), splat(63u32 as u32)), splat(v76 as u32));
	v102 = mul_r(splat(4u32 as u32), v75);
	v105 = and_r(add_r(add_r(v101, v102), splat(63u32 as u32)), splat(v76 as u32));
	v108 = and_r(add_r(add_r(v105, v102), splat(63u32 as u32)), splat(v76 as u32));
	v109 = add64(a1, splat64(184u64 as u64));
	v110 = lda_u64(v109, v7);
	v112 = lda_u32_o(add64(v110, splat64(0u64 as u64)), v7);
	v113 = lda_u64(v109, v7);
	v115 = lda_u32_o(add64(v113, splat64(12u64 as u64)), v7);
	v116 = add_r(a2, splat(128u32 as u32));
	v118 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v116, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)); r += 1; } R(_o) };
	v119 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v116.0[r], vdupq_n_s32(-7)); r += 1; } R(_o) };
	v121 = ceq_r(v115, splat(2u32 as u32));
	v122 = bic_r(v7, v121);
	v126 = bsl_r(v122, splat(1u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v128 = ceq_r(v115, splat(0u32 as u32));
	v129 = bic_r(v7, v128);
	v132 = bsl_r(v129, add_r(v112, mul_r(splat(2u32 as u32), v69)), splat(0u32 as u32));
	v134 = mul_r(mul_r(splat(2u32 as u32), v112), v126);
	v135 = mul_r(splat(4u32 as u32), v112);
	v138 = bsl_r(v122, add_r(v135, mul_r(splat(6u32 as u32), v71)), v134);
	v143 = and_r(add_r(add_r(v108, mul_r(mul_r(splat(384u32 as u32), v132), v118)), splat(63u32 as u32)), splat(v76 as u32));
	v148 = and_r(add_r(add_r(v143, mul_r(mul_r(splat(768u32 as u32), v132), v126)), splat(63u32 as u32)), splat(v76 as u32));
	v153 = and_r(add_r(add_r(v148, mul_r(mul_r(splat(128u32 as u32), v71), v119)), splat(63u32 as u32)), splat(v76 as u32));
	v157 = and_r(add_r(add_r(v153, mul_r(splat(256u32 as u32), v71)), splat(63u32 as u32)), splat(v76 as u32));
	v158 = mul_r(splat(4u32 as u32), v69);
	v163 = and_r(add_r(add_r(v157, mul_r(v158, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v76 as u32));
	v168 = and_r(add_r(add_r(v163, mul_r(mul_r(splat(8u32 as u32), v69), a2)), splat(63u32 as u32)), splat(v76 as u32));
	v169 = add_r(v168, splat(64u32 as u32));
	v173 = and_r(add_r(add_r(v169, mul_r(splat(32u32 as u32), v138)), splat(63u32 as u32)), splat(v76 as u32));
	v174 = fla((fp as u64).wrapping_add(26112), 104);
	stj_u64(v7, a0, |j| (((fp as u64).wrapping_add(26112).wrapping_add(0u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v78 as u32), |j| (((fp as u64).wrapping_add(26112).wrapping_add(8u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v85, |j| (((fp as u64).wrapping_add(26112).wrapping_add(12u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v90, |j| (((fp as u64).wrapping_add(26112).wrapping_add(16u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v97, |j| (((fp as u64).wrapping_add(26112).wrapping_add(20u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v101, |j| (((fp as u64).wrapping_add(26112).wrapping_add(24u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v105, |j| (((fp as u64).wrapping_add(26112).wrapping_add(28u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v173, |j| (((fp as u64).wrapping_add(26112).wrapping_add(32u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v108, |j| (((fp as u64).wrapping_add(26112).wrapping_add(36u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v143, |j| (((fp as u64).wrapping_add(26112).wrapping_add(40u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v148, |j| (((fp as u64).wrapping_add(26112).wrapping_add(44u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v153, |j| (((fp as u64).wrapping_add(26112).wrapping_add(48u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v157, |j| (((fp as u64).wrapping_add(26112).wrapping_add(52u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v163, |j| (((fp as u64).wrapping_add(26112).wrapping_add(56u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v168, |j| (((fp as u64).wrapping_add(26112).wrapping_add(60u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, a2, |j| (((fp as u64).wrapping_add(26112).wrapping_add(64u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v112, |j| (((fp as u64).wrapping_add(26112).wrapping_add(68u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v115, |j| (((fp as u64).wrapping_add(26112).wrapping_add(72u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v71, |j| (((fp as u64).wrapping_add(26112).wrapping_add(76u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v69, |j| (((fp as u64).wrapping_add(26112).wrapping_add(80u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v67, |j| (((fp as u64).wrapping_add(26112).wrapping_add(84u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v118, |j| (((fp as u64).wrapping_add(26112).wrapping_add(88u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v119, |j| (((fp as u64).wrapping_add(26112).wrapping_add(92u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v126, |j| (((fp as u64).wrapping_add(26112).wrapping_add(96u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v132, |j| (((fp as u64).wrapping_add(26112).wrapping_add(100u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	return ;
}

/// `anti_rows_clear`'s chunk of every lane.
pub(super) unsafe fn i94b333430b3a1e3e(cx: Cx) {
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
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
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
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	iebb01f359967c413(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `merge_segments_items`'s chunk of every lane.
pub(super) unsafe fn i950923c3a45c6924(cx: Cx) {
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
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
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
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i4fb42026c7b41d64(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `seq_line`, called.
pub(super) unsafe extern "C" fn i952c233b3eb04b6d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3: u32) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: R<2>;
	let mut v77: R<4>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = a3.wrapping_shl(12u32 as u32);
			v63 = v60;
			break 'b6;
		} else {
			v63 = 0u32;
			break 'b6;
		}
	}
	'b11: {
		if v58 {
			v65 = v35.wrapping_sub(v63);
			if ((4096u32 < v65)) {
				v69 = 4096u32;
				break 'b11;
			} else {
				v69 = v65;
				break 'b11;
			}
		} else {
			v69 = v35;
			break 'b11;
		}
	}
	v70 = v63.checked_div(128u32).unwrap_or(0);
	v76 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), splat(v70 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v77 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v48; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(a2 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(v63 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(v69 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v76; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `runs_set`, called.
pub(super) unsafe extern "C" fn i9561afe9d339cb2e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<4>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64_o(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
		sta_u32_o(v40, v23, (lo::<2, 4>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_cell`, called.
pub(super) unsafe extern "C" fn i958c5bda1bee2885(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32, a6: u32, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = { let c0: R<2> = add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v19)) as u32), a4); id7b3e245c1b726b4(cx, fp.wrapping_add(5120), v0[0], v0[1], a0, a3[0], a3[1], c0[0], c0[1], 1u32) };
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = ibdfec9902d14ba94(cx, fp.wrapping_add(3072), v43[0], v43[1], a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `anti_rows_header`'s chunk of every lane.
pub(super) unsafe fn i95be081f0ff929bf(cx: Cx) {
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
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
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
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i450308dde53574b4(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `k0_pass_clear`'s chunk of every lane.
pub(super) unsafe fn i95e0905c5c7ac24d(cx: Cx) {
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
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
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
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i5370eb6173272174(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `ch_next_step`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i960fc9dc9570ef6d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v73: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v74: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(180u64 as u64));
			v20 = lda_u32(v19, v2);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v2, v22);
			v24 = bic_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = fla((fp as u64).wrapping_add(8960), 368);
					v32 = lda_u32(v19, v24);
					v33 = fla((fp as u64).wrapping_add(40704), 368);
					v34 = fla((fp as u64).wrapping_add(52480), 368);
					v35 = (l64(a0)[first(&v24) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v24, v37);
					v39 = any(&v38);
					if v39 {
						i9de714c5cdc11f9d(cx, fp.wrapping_add(76288), v24[0], v24[1], a0[0], a0[1], a0[2], a0[3], v32[0], v32[1]);
						v43 = fla((fp as u64).wrapping_add(94208), 368);
						cpyb((fp as u64).wrapping_add(52480), (fp as u64).wrapping_add(94208), &v24, 368);
						break 'b8;
					} else {
						i96dfc4286e812e5a(cx, fp.wrapping_add(76288), v24[0], v24[1], v35, v32[0], v32[1]);
						v47 = fla((fp as u64).wrapping_add(94208), 368);
						cpyb((fp as u64).wrapping_add(52480), (fp as u64).wrapping_add(94208), &v24, 368);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(40704), (fp as u64).wrapping_add(52480), &v24, 368);
				v51 = fla((fp as u64).wrapping_add(41008), 368);
				stj_u32(v24, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(41008)).wrapping_add(j as u64 * 368)) as *mut u8);
				v53 = fla((fp as u64).wrapping_add(40984), 368);
				stj_u64(v24, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40984)).wrapping_add(j as u64 * 368)) as *mut u8);
				v55 = fla((fp as u64).wrapping_add(40968), 368);
				stj_u64(v24, a1, |j| (((fp as u64).wrapping_add(40968)).wrapping_add(j as u64 * 368)) as *mut u8);
				v57 = fla((fp as u64).wrapping_add(40976), 368);
				stj_u64(v24, a2, |j| (((fp as u64).wrapping_add(40976)).wrapping_add(j as u64 * 368)) as *mut u8);
				v59 = fla((fp as u64).wrapping_add(64512), 4);
				v61 = fla((fp as u64).wrapping_add(20736), 4);
				cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(40704), &v24, 368);
				v64 = i39188dd3090cae7b(cx, fp.wrapping_add(33792), v24[0], v24[1], v31[0], v31[1], v31[2], v31[3]);
				(v66, v67, v68, v69, v70) = (v24, v64, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				'l9: loop {
					'b14: {
						v71 = any(&v66);
						if v71 {
							v77 = cne_r(v67, splat(4294967295u32 as u32));
							v78 = and_r(v66, v77);
							v79 = any(&v78);
							if v79 {
								'b17: {
									v82 = lda_u32(v19, v78);
									v83 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(33792), v78[0], v78[1], a0[0], a0[1], a0[2], a0[3], v82[0], v82[1], v67[0], v67[1], c0[0], c0[1]) };
									v84 = lda_u32(v19, v78);
									v85 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(33792), v78[0], v78[1], a0[0], a0[1], a0[2], a0[3], v84[0], v84[1], v67[0], v67[1], c0[0], c0[1]) };
									v86 = ceq_r(a3, R([vdupq_n_u32(0); 2]));
									v87 = v86;
									v88 = and_r(v78, v87);
									v89 = any(&v88);
									if v89 {
										v92 = lt64s(a4, v83);
										v93 = eq64(a4, v83);
										v98 = bsl_r(v88, ceq_r(orr_r(v92, and_r(v93, lt64s(a5, v85))), R([vdupq_n_u32(0); 2])), v86);
										v101 = v98;
										break 'b17;
									} else {
										v101 = v86;
										break 'b17;
									}
								}
								'b22: {
									v102 = v101;
									v103 = and_r(v78, v102);
									v104 = bic_r(v78, v103);
									v105 = bic_r(v104, v23);
									v106 = any(&v105);
									if v106 {
										'b23: {
											v108 = ceq_r(v68, splat(4294967295u32 as u32));
											v109 = v108;
											v110 = bic_r(v105, v109);
											v111 = any(&v110);
											if v111 {
												v120 = lt64s(v83, v69);
												v121 = eq64(v83, v69);
												v125 = bsl_r(v110, orr_r(v120, and_r(v121, lt64s(v85, v70))), v108);
												v128 = v125;
												break 'b23;
											} else {
												v128 = v108;
												break 'b23;
											}
										}
										v129 = v128;
										v130 = and_r(v105, v129);
										v131 = bsl_r(v130, v67, v68);
										v132 = bsl_w(v130, v83, v69);
										v133 = bsl_w(v130, v85, v70);
										(v114, v115, v116) = (v131, v132, v133);
										break 'b22;
									} else {
										(v114, v115, v116) = (v68, v69, v70);
										break 'b22;
									}
								}
								v117 = bic_r(v78, v23);
								v118 = any(&v117);
								if v118 {
									v135 = i39188dd3090cae7b(cx, fp.wrapping_add(33792), v117[0], v117[1], v31[0], v31[1], v31[2], v31[3]);
									(v66, v67, v68, v69, v70) = (v117, v135, v114, v115, v116);
									continue 'l9;
								} else {
									v73 = v114;
									break 'b14;
								}
							} else {
								v73 = v68;
								break 'b14;
							}
						} else {
							v73 = v68;
							break 'b14;
						}
					}
					v74 = bsl_r(v24, v73, splat(4294967295u32 as u32));
					v29 = v74;
					break 'b5;
				}
			} else {
				v29 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v27 = ia1ef26fced4c280c(cx, fp.wrapping_add(0), v2[0], v2[1], v13, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `ch_arity`, called.
pub(super) unsafe extern "C" fn i96146eb9ba1e05f6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8192), 368);
			v19 = fla((fp as u64).wrapping_add(39680), 368);
			v20 = (fp as u64).wrapping_add(51456);
			i297acb71bf87cbcb(cx, fp.wrapping_add(75264), v1[0], v1[1], a0, v14);
			v22 = (fp as u64).wrapping_add(93184);
			cpy(at((fp as u64).wrapping_add(39680), iota(0), 368), [(v22 as u64); 8], &v1, 368);
			v25 = fla((fp as u64).wrapping_add(39984), 368);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(39984)).wrapping_add(j as u64 * 368)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(39960), 368);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(39960)).wrapping_add(j as u64 * 368)) as *mut u8);
			v29 = fla((fp as u64).wrapping_add(39944), 368);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(39944)).wrapping_add(j as u64 * 368)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(39952), 368);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(39952)).wrapping_add(j as u64 * 368)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(63488), 4);
			v35 = fla((fp as u64).wrapping_add(19968), 4);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(39680), &v1, 368);
			v38 = i39188dd3090cae7b(cx, fp.wrapping_add(32768), v1[0], v1[1], v18[0], v18[1], v18[2], v18[3]);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = { let c0: R<2> = splat(v14 as u32); let c1: R<2> = splat(2u32 as u32); icbbcf51a01f2d7f4(cx, fp.wrapping_add(32768), v49[0], v49[1], a0, c0[0], c0[1], v43[0], v43[1], c1[0], c1[1]) };
							v54 = eq64(v53, a3);
							v55 = v54;
							v56 = and_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v60 = { let c0: R<2> = splat(v14 as u32); let c1: R<2> = splat(3u32 as u32); icbbcf51a01f2d7f4(cx, fp.wrapping_add(32768), v56[0], v56[1], a0, c0[0], c0[1], v43[0], v43[1], c1[0], c1[1]) };
								v62 = bsl_r(v56, eq64(v60, a4), v54);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v54;
								break 'b11;
							}
						}
						v66 = v65;
						v67 = and_r(v49, v66);
						v69 = bsl_r(v67, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v71 = i39188dd3090cae7b(cx, fp.wrapping_add(32768), v49[0], v49[1], v18[0], v18[1], v18[2], v18[3]);
							(v42, v43, v44) = (v49, v71, v69);
							continue 'l4;
						} else {
							v40 = v69;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `bloom_word_at`, called.
pub(super) unsafe extern "C" fn i962e28225fb6cab0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v10 = { let c0: R<2> = bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])); i63afc867738b5961(cx, fp.wrapping_add(2048), v2[0], v2[1], a1, c0[0], c0[1]) };
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<2, 4>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<2, 4>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]))));
}

/// `consolidate_xpasses_more`, called.
pub(super) unsafe extern "C" fn i96499415d59dba2e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v54: bool;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v65: bool;
	let mut v57: u32;
	let mut v59: u64;
	let mut v60: u32;
	let mut v63: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u32;
	let mut v71: u64;
	let mut v75: u32;
	let mut v76: u32;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v95: bool;
	let mut v87: u32;
	let mut v89: u64;
	let mut v90: u32;
	let mut v93: bool;
	'b3: {
		v6 = k;
		v17 = (fp as u64).wrapping_add(7424);
		v18 = (fp as u64).wrapping_add(14336);
		i5aa7c7ab235f9096(cx, fp.wrapping_add(40448), v6[0], v6[1], a0, a1, a2, true);
		v20 = (fp as u64).wrapping_add(60416);
		core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 216);
		core::ptr::copy((v20 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		v24 = (((v18.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v25 = (fp as u64).wrapping_add(21248);
		v26 = a1.wrapping_add(4u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		v28 = ifb64803d849ff25c(cx, fp.wrapping_add(40448), v6[0], v6[1], a0, v27);
		v29 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(40448), v6[0], v6[1], v28, v24);
		v31 = (fp as u64).wrapping_add(43520);
		core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		core::ptr::copy((v31 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v35 = (((v29.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v36 = (((v26 as u64)) as *const u32).read_unaligned();
		v37 = ifb64803d849ff25c(cx, fp.wrapping_add(40448), v6[0], v6[1], a0, v36);
		v38 = (fp as u64).wrapping_add(40448);
		core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
		v40 = (((v38 as u64)) as *const u64).read_unaligned();
		v42 = (((v40.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v42 != 0u32)) {
			v54 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
				v47 = (((v38 as u64)) as *const u64).read_unaligned();
				v49 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v50 = v35.wrapping_add(24u64);
				v51 = (((v50 as u64)) as *const u32).read_unaligned();
				if ((v51 >= v49)) {
					v65 = false;
					break 'b6;
				} else {
					v57 = 16u32.wrapping_mul(v51);
					(((v50 as u64)) as *mut u32).write_unaligned(v57);
					v59 = v35.wrapping_add(28u64);
					v60 = (((v59 as u64)) as *const u32).read_unaligned();
					(((v59 as u64)) as *mut u32).write_unaligned(((v60 ^ 1u32)));
					v63 = (v57 < v49);
					v65 = v63;
					break 'b6;
				}
			}
			'b9: {
				v66 = (fp as u64).wrapping_add(26112);
				i5d5a4d28e9d42f8a(cx, fp.wrapping_add(40448), v6[0], v6[1], v17);
				v68 = (fp as u64).wrapping_add(56320);
				core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 216);
				v70 = (((v66 as u64)) as *const u32).read_unaligned();
				v71 = (fp as u64).wrapping_add(33024);
				i5d5a4d28e9d42f8a(cx, fp.wrapping_add(40448), v6[0], v6[1], v17);
				core::ptr::copy((v68 as u64) as *const u8, (v71 as u64) as *mut u8, 216);
				v75 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v76 = v70.wrapping_add(v75);
				core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
				v78 = (((v38 as u64)) as *const u64).read_unaligned();
				v80 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v81 = v76.wrapping_mul(v80);
				v82 = v35.wrapping_add(32u64);
				v83 = (((v82 as u64)) as *const u32).read_unaligned();
				if ((v83 >= v81)) {
					v95 = false;
					break 'b9;
				} else {
					v87 = 16u32.wrapping_mul(v83);
					(((v82 as u64)) as *mut u32).write_unaligned(v87);
					v89 = v35.wrapping_add(36u64);
					v90 = (((v89 as u64)) as *const u32).read_unaligned();
					(((v89 as u64)) as *mut u32).write_unaligned(((v90 ^ 1u32)));
					v93 = (v87 < v81);
					v95 = v93;
					break 'b9;
				}
			}
			if v65 {
				v54 = v65;
				break 'b3;
			} else {
				v54 = v95;
				break 'b3;
			}
		}
	}
	return v54;
}

/// `wave_semi_scan_items`'s chunk of every lane.
pub(super) unsafe fn i96bffb77423c53e5(cx: Cx) {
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
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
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
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ic6e0742a7fbe93d1(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_counts`, called.
pub(super) unsafe extern "C" fn i96c64b0b4e668ba2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v46: u32;
	let mut v20: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v44: u32;
	'b3: {
		v1 = k;
		v15 = iacc08a00868f630e(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, a3, a4);
		if ((v15 == 4294967295u32)) {
			v46 = 4294967295u32;
			break 'b3;
		} else {
			v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = i5a7dd0a10ca1badc(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, v27, a4);
			v32 = (((a0.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((!((((v32 & 16777216u32)) != 0u32)))) {
				v46 = 4294967295u32;
				break 'b3;
			} else {
				v44 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v15).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v46 = v44;
				break 'b3;
			}
		}
	}
	return v46;
}

/// `consolidate_passes_items`'s chunk of every lane.
pub(super) unsafe fn i96dadd7459a50d34(cx: Cx) {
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
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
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
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i5a86bc2428d273f4(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `probe_none`, called.
pub(super) unsafe extern "C" fn i96dfc4286e812e5a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v29: u64;
	let mut v31: R<4>;
	let mut v32: R<4>;
	v2 = k;
	v29 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v31 = fla((fp as u64).wrapping_add(17920), 368);
	v32 = add64(v31, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add(0u64), iota(0), 368), [(v29.wrapping_add(0u64) as u64); 8], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(176u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(264u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(272u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(280u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(288u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(296u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(300u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(304u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(308u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(312u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(316u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(320u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(324u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(328u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(332u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(336u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(340u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(344u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(352u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(360u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	return ;
}

/// `sk_group_add_own`, called.
pub(super) unsafe extern "C" fn i96ff4c3ba9008019(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v7: R<2>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v76: u64;
	let mut v77: i64;
	let mut v78: R<4>;
	let mut v79: i64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v74: R<2>;
	let mut v102: u32;
	let mut v94: R<2>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v114: R<4>;
	let mut v117: u32;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: u32;
	let mut v164: bool;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v179: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v172: R<4>;
	let mut v176: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = i4816197d30279b4d(cx, fp.wrapping_add(12800), v7[0], v7[1], a1[0], a1[1], a1[2], a1[3]);
	(v26, v27) = (v7, 0u32);
	'l1: loop {
		v28 = any(&v26);
		if v28 {
			v31 = clt_r(splat(v27 as u32), v24);
			v32 = and_r(v26, v31);
			v33 = any(&v32);
			if v33 {
				'b8: {
					v36 = add_r(splat(v27 as u32), a3);
					v38 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v39 = (v38 as u32);
					v41 = clt_r(v36, v24);
					v42 = and_r(v32, v41);
					v43 = bic_r(v32, v41);
					v44 = any(&v42);
					if v44 {
						v47 = { let c0: R<2> = splat(a2 as u32); i3f4f8988b42066d0(cx, fp.wrapping_add(12800), v42[0], v42[1], a1[0], a1[1], a1[2], a1[3], v36[0], v36[1], c0[0], c0[1]) };
						v50 = v47;
						break 'b8;
					} else {
						v50 = splat64(v16 as u64);
						break 'b8;
					}
				}
				'b11: {
					v51 = bsl_w(v43, splat64((0i64 as i64) as u64), v50);
					v52 = (v39 == 3u32);
					if v52 {
						v57 = splat(if v52 { u32::MAX } else { 0 });
						break 'b11;
					} else {
						'b18: {
							v55 = (v39 == 1u32);
							if v55 {
								'b20: {
									v67 = cge_r(v36, v24);
									v68 = v67;
									v69 = bic_r(v32, v68);
									v70 = any(&v69);
									if v70 {
										v76 = a0.wrapping_add(24u64);
										v77 = (((v76 as u64)) as *const i64).read_unaligned();
										v78 = sub64(v51, splat64(v77 as u64));
										v79 = (((v76 as u64)) as *const i64).read_unaligned();
										v80 = ge64s(v51, splat64(v79 as u64));
										v82 = and_r(v80, ge64s(v78, splat64((0i64 as i64) as u64)));
										v85 = and_r(v82, lt64s(v78, splat64((4096i64 as i64) as u64)));
										v86 = bic_r(v69, v85);
										v90 = bsl_r(v69, cne_r(bsl_r(v86, splat(4294967295u32 as u32), (lo::<2, 4>(v78))), splat(4294967295u32 as u32)), v67);
										v93 = v90;
										break 'b20;
									} else {
										v93 = v67;
										break 'b20;
									}
								}
								v94 = bsl_r(v32, v93, splat(if v55 { u32::MAX } else { 0 }));
								v73 = v94;
								break 'b18;
							} else {
								v73 = splat(if v55 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						v74 = bsl_r(v32, v73, splat(if v52 { u32::MAX } else { 0 }));
						v57 = v74;
						break 'b11;
					}
				}
				'b19: {
					v58 = v57;
					v59 = bic_r(v32, v58);
					v61 = { let c0: R<2> = bsl_r(v59, splat(0u32 as u32), splat(1u32 as u32)); i1680ec648c3850be(cx, fp.wrapping_add(12800), v32[0], v32[1], c0[0], c0[1], a3[0], a3[1], a4, a5) };
					v63 = ceq_r(a3, splat(0u32 as u32));
					v64 = and_r(v32, v63);
					v65 = any(&v64);
					if v65 {
						(((a5.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v61);
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b29: {
					v102 = (((a5.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v102 != 0u32)) {
						'b27: {
							if v44 {
								v110 = i8f7b3293516a75f1(cx, fp.wrapping_add(12800), v42[0], v42[1], a0, v51[0], v51[1], v51[2], v51[3]);
								v113 = v110;
								break 'b27;
							} else {
								v113 = splat64(v21 as u64);
								break 'b27;
							}
						}
						v114 = bsl_w(v43, splat64(0u64 as u64), v113);
						v117 = { let c0: R<2> = (lo::<2, 4>(and_r(v114, splat64(65535u64 as u64)))); ie37235c5b47f07a6(cx, fp.wrapping_add(12800), v32[0], v32[1], c0[0], c0[1], a3[0], a3[1], a4, a5) };
						v120 = { let c0: R<2> = (lo::<2, 4>(shr64(v114, (16u64 as u32) % 64))); ie37235c5b47f07a6(cx, fp.wrapping_add(12800), v32[0], v32[1], c0[0], c0[1], a3[0], a3[1], a4, a5) };
						v122 = eq64(v114, splat64(1u64 as u64));
						v123 = bic_r(v32, v122);
						v125 = { let c0: R<2> = bsl_r(v123, splat(0u32 as u32), splat(1u32 as u32)); ie37235c5b47f07a6(cx, fp.wrapping_add(12800), v32[0], v32[1], c0[0], c0[1], a3[0], a3[1], a4, a5) };
						if v65 {
							v127 = sub_r(v24, splat(v27 as u32));
							v129 = clt_r(v127, splat(a4 as u32));
							v130 = bic_r(v64, v129);
							v132 = cat_w(bsl_r(v130, splat(a4 as u32), v127), R([vdupq_n_u32(0); 2]));
							v133 = (((a0 as u64)) as *const u64).read_unaligned();
							(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v133 as u64), v132))[last(&v64)] as u64));
							if ((v39 == 1u32)) {
								v139 = a0.wrapping_add(40u64);
								v140 = (v117 as u64);
								v143 = v140.wrapping_add((((v120 as u64)).wrapping_shl(16u64 as u32)));
								v144 = (((v139 as u64)) as *const u64).read_unaligned();
								(((v139 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
								v147 = a0.wrapping_add(32u64);
								v148 = (v125 as u64);
								v149 = (((v147 as u64)) as *const u64).read_unaligned();
								(((v147 as u64)) as *mut u64).write_unaligned(v149.wrapping_add(v148));
								break 'b29;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					} else {
						if v65 {
							v156 = clt_r(sub_r(v24, splat(v27 as u32)), splat(a4 as u32));
							v157 = bic_r(v64, v156);
							v159 = bsl_r(v157, splat(v27.wrapping_add(a4) as u32), v24);
							(v162, v163) = (v64, v27);
							'l28: loop {
								v164 = any(&v162);
								if v164 {
									v167 = clt_r(splat(v163 as u32), v159);
									v168 = and_r(v162, v167);
									v169 = any(&v168);
									if v169 {
										v172 = { let c0: R<2> = splat(v163 as u32); let c1: R<2> = splat(a2 as u32); i3f4f8988b42066d0(cx, fp.wrapping_add(22528), v168[0], v168[1], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], c1[0], c1[1]) };
										i3e601d77ca624045(cx, fp.wrapping_add(22528), v168[0], v168[1], a0, v172[0], v172[1], v172[2], v172[3], 1u64);
										if v169 {
											v176 = v163.wrapping_add(1u32);
											(v162, v163) = (v168, v176);
											continue 'l28;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					}
				}
				if v33 {
					v179 = v27.wrapping_add(a4);
					(v26, v27) = (v32, v179);
					continue 'l1;
				} else {
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `named_row`, called.
pub(super) unsafe extern "C" fn i971935485a6710f7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v87: R<4>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: R<4>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: u32;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v92: u64;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: u32;
	let mut v69: R<2>;
	let mut v71: u64;
	let mut v94: u64;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v79: u32;
	v0 = k;
	v87 = fla((fp as u64).wrapping_add(0), 4);
	v88 = (fp as u64).wrapping_add(0);
	v89 = a3.wrapping_sub(v88);
	v90 = add64(v87, splat64(v89 as u64));
	v14 = fla((fp as u64).wrapping_add(7424), 4);
	zrow((fp as u64).wrapping_add(7424), &v0, 12);
	v17 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
	{ let v = v17; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	v19 = fla((fp as u64).wrapping_add(7552), 4);
	v21 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
	{ let v = v21; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7552)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	v23 = fla((fp as u64).wrapping_add(7680), 4);
	v25 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
	{ let v = v25; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	(v28, v29) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v30 = any(&v0);
			if v30 {
				v32 = 0u32;
				'l4: loop {
					v33 = fla((fp as u64).wrapping_add(8448), 32);
					v35 = ((v32 as u64)).wrapping_mul(8u64);
					v36 = add64(v33, splat64(v35 as u64));
					v37 = lda_u64(a1, v0);
					v38 = lo::<2, 4>(v37);
					v40 = ((v28 as u64)).wrapping_mul(4u64);
					v92 = v40.wrapping_shl(5u64 as u32);
					v42 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424).wrapping_add((v92 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v44 = { let c0: R<2> = add_r(v42, splat(v32 as u32)); i6fda181baa576b4a(cx, fp.wrapping_add(10752), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], v38[0], v38[1], a2[0], a2[1], c0[0], c0[1]) };
					stj_u64(v0, v44, |j| (((fp as u64).wrapping_add(8448).wrapping_add((v35 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
					if v30 {
						v59 = v32.wrapping_add(1u32);
						if v30 {
							if ((v59 < 4u32)) {
								v32 = v59;
								continue 'l4;
							} else {
								break 'b5;
							}
						} else {
							break 'b5;
						}
					} else {
						break 'b5;
					}
				}
			} else {
				break 'b5;
			}
		}
		'b12: {
			v48 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
			v49 = lo::<2, 4>(v48);
			v50 = fla((fp as u64).wrapping_add(8448), 32);
			v51 = fla((fp as u64).wrapping_add(9472), 12);
			v52 = i2c0feb4df22f1b3a(cx, fp.wrapping_add(10752), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], v49[0], v49[1], v50[0], v50[1], v50[2], v50[3], v51[0], v51[1], v51[2], v51[3]);
			v53 = v52;
			v54 = and_r(v0, v53);
			v55 = any(&v54);
			if v55 {
				v69 = bsl_r(v54, orr_r(v29, splat(1u32.wrapping_shl(v28 as u32) as u32)), v29);
				v71 = ((v28 as u64)).wrapping_mul(4u64);
				v94 = v71.wrapping_shl(5u64 as u32);
				v72 = add64(v90, splat64(v94 as u64));
				v73 = ld_u32(((fp as u64).wrapping_add(9472)) as *const u8, iota(0), 12);
				{ let v = v73; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v89 as u64)).wrapping_add((v94 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v54, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v89 as u64)).wrapping_add((v94 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v77 = v69;
				break 'b12;
			} else {
				v77 = v29;
				break 'b12;
			}
		}
		if v30 {
			v79 = v28.wrapping_add(1u32);
			if v30 {
				if ((v79 < 3u32)) {
					(v28, v29) = (v79, v77);
					continue 'l1;
				} else {
					return v77;
				}
			} else {
				return v77;
			}
		} else {
			return v77;
		}
	}
}

/// `merge_rowsout_inner`, called.
pub(super) unsafe extern "C" fn i973f61647ce41c36(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v221: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v144: u64;
	let mut v146: u32;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: u64;
	let mut v171: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v185: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v192: u32;
	let mut v197: u32;
	let mut v194: u32;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v195: u32;
	let mut v214: R<4>;
	let mut v216: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(90112), v6[0], v6[1]);
	v59 = (fp as u64).wrapping_add(107008);
	core::ptr::copy((v59 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(90112), v6[0], v6[1], a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(90112), v6[0], v6[1], v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = (fp as u64).wrapping_add(19968);
					v109 = (fp as u64).wrapping_add(26880);
					i5aa7c7ab235f9096(cx, fp.wrapping_add(90112), v105[0], v105[1], v56, v70, v73, false);
					v111 = (fp as u64).wrapping_add(110080);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					core::ptr::copy((v111 as u64) as *const u8, (v108 as u64) as *mut u8, 216);
					v115 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v117 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v118 = (fp as u64).wrapping_add(33792);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = ifb64803d849ff25c(cx, fp.wrapping_add(90112), v105[0], v105[1], v56, v120);
					v122 = (fp as u64).wrapping_add(35840);
					i9bfe04c43c9cc5c3(cx, fp.wrapping_add(90112), v105[0], v105[1], v121, v117);
					v124 = (fp as u64).wrapping_add(93184);
					core::ptr::copy((v124 as u64) as *const u8, (v118 as u64) as *mut u8, 64);
					v127 = (((v119 as u64)) as *const u32).read_unaligned();
					v128 = ifb64803d849ff25c(cx, fp.wrapping_add(90112), v105[0], v105[1], v56, v127);
					v129 = fla((fp as u64).wrapping_add(38144), 4);
					v221 = (fp as u64).wrapping_add(38144);
					v131 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v132 = ifb64803d849ff25c(cx, fp.wrapping_add(90112), v105[0], v105[1], v56, v131);
					v133 = (fp as u64).wrapping_add(90112);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v135 = (((v133 as u64)) as *const u64).read_unaligned();
					v137 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v138 = fla((fp as u64).wrapping_add(41472), 4);
					i2e038bfb5133e769(cx, fp.wrapping_add(90112), v105[0], v105[1], v132, v108, v137);
					v140 = fla((fp as u64).wrapping_add(116224), 4);
					cpyw((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(116224), &v105, 104);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v144 = (((v133 as u64)) as *const u64).read_unaligned();
					v146 = (((v144.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v148 = clt_r(v96, splat(v146 as u32));
					v149 = and_r(v105, v148);
					v150 = any(&v149);
					if v150 {
						i061133360e507ac1(cx, fp.wrapping_add(90112), v149[0], v149[1], v108, v118, v96[0], v96[1]);
						i98d5eb004ecccc17(cx, fp.wrapping_add(90112), v149[0], v149[1], v108, v118, v96[0], v96[1]);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v157 = fla((fp as u64).wrapping_add(44800), 216);
					i7e1d645dab415074(cx, fp.wrapping_add(90112), v105[0], v105[1], v108);
					v159 = fla((fp as u64).wrapping_add(105984), 216);
					cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(105984), &v105, 216);
					v161 = ld_u32(((fp as u64).wrapping_add(44800)) as *const u8, iota(0), 216);
					v162 = fla((fp as u64).wrapping_add(51712), 216);
					i7e1d645dab415074(cx, fp.wrapping_add(90112), v105[0], v105[1], v108);
					cpyb((fp as u64).wrapping_add(51712), (fp as u64).wrapping_add(105984), &v105, 216);
					v166 = ld_u32(((fp as u64).wrapping_add(51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v167 = add_r(v161, v166);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v169 = (((v133 as u64)) as *const u64).read_unaligned();
					v171 = (((v169.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v174 = clt_r(v96, mul_r(v167, splat(v171 as u32)));
					v175 = and_r(v105, v174);
					v176 = any(&v175);
					if v176 {
						v178 = fla((fp as u64).wrapping_add(58624), 480);
						i1fc4368787d14913(cx, fp.wrapping_add(90112), v175[0], v175[1], v108, v128);
						v180 = fla((fp as u64).wrapping_add(127488), 480);
						cpyb((fp as u64).wrapping_add(58624), (fp as u64).wrapping_add(127488), &v175, 480);
						{ let c0: R<4> = splat64(v128 as u64); id4d78e8f482cd2f8(cx, fp.wrapping_add(90112), v175[0], v175[1], c0[0], c0[1], c0[2], c0[3], v221, v178[0], v178[1], v178[2], v178[3], v96[0], v96[1]) };
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b20: {
					v185 = i6f31f8844f536495(cx, fp.wrapping_add(90112), v105[0], v105[1], v115);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v187 = (((v133 as u64)) as *const u64).read_unaligned();
					v189 = (((v187.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v192 = v189.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v106 {
						if ((1u32 < v192)) {
							v194 = 1u32;
							'l21: loop {
								v195 = v194.wrapping_mul(2u32);
								if v106 {
									if ((v195 < v192)) {
										v194 = v195;
										continue 'l21;
									} else {
										v197 = v195;
										break 'b20;
									}
								} else {
									v197 = v195;
									break 'b20;
								}
							}
						} else {
							v197 = 1u32;
							break 'b20;
						}
					} else {
						v197 = 1u32;
						break 'b20;
					}
				}
				v200 = clt_r(v96, splat(v185.wrapping_mul(v197) as u32));
				v201 = and_r(v105, v200);
				v202 = any(&v201);
				if v202 {
					v214 = fla((fp as u64).wrapping_add(73984), 480);
					i1fc4368787d14913(cx, fp.wrapping_add(90112), v201[0], v201[1], v108, v128);
					v216 = fla((fp as u64).wrapping_add(127488), 480);
					cpyb((fp as u64).wrapping_add(73984), (fp as u64).wrapping_add(127488), &v201, 480);
					{ let c0: R<4> = splat64(v108 as u64); let c1: R<4> = splat64(v128 as u64); ie48bc7c52203f77f(cx, fp.wrapping_add(90112), v201[0], v201[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v214[0], v214[1], v214[2], v214[3], v96[0], v96[1]) };
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `clif_rel_group`, called.
pub(super) unsafe extern "C" fn i9759f9eff2683c6d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<4>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	'b3: {
		v3 = k;
		v18 = lo::<2, 4>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v60 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

