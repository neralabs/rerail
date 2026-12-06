//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `docs_of_docs_of_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic6c47568d77bf7c7(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v436: u64;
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
	let mut v434: u64;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v234: R<4>;
	let mut v435: u64;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<4>;
	let mut v439: u64;
	let mut v302: u32;
	let mut v244: u32;
	let mut v252: u32;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v254: u64;
	let mut v438: u64;
	let mut v255: R<4>;
	let mut v257: R<4>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: R<4>;
	let mut v442: u64;
	let mut v306: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v270: u32;
	let mut v278: u32;
	let mut v313: u32;
	let mut v314: u32;
	let mut v280: u64;
	let mut v441: u64;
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
	i10479d4debb85a5b(cx, fp.wrapping_add(27648), v14);
	v74 = (fp as u64).wrapping_add(44544);
	core::ptr::copy((v74 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	core::ptr::copy((v72 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v77 = ia215259217eebe44(cx, fp.wrapping_add(27648), v14, a29);
	if ((v77 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v81 = i6506bd37c82c5674(cx, fp.wrapping_add(27648), v14, v77);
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
				v144 = ic615d51c72033cfa(cx, fp.wrapping_add(27648), v14, v71, v143);
				v146 = (((v85.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = ic615d51c72033cfa(cx, fp.wrapping_add(27648), v14, v71, v146);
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
									v202 = fla((fp as u64).wrapping_add(24064), 4);
									v436 = (fp as u64).wrapping_add(24064);
									v203 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v71 as u64) as *const u8, (v203 as u64) as *mut u8, 176);
									if v198 {
										v225 = 0u32;
										'l34: loop {
											v226 = fla((fp as u64).wrapping_add(34560), 4);
											v228 = ((v225 as u64)).wrapping_mul(8u64);
											v434 = v228.wrapping_shl(5u64 as u32);
											v229 = add64(v226, splat64(v434 as u64));
											v231 = i16ac204cdd657e7e(cx, fp.wrapping_add(36352), v197, v144, v165, v201.wrapping_add(v225));
											{ let v: R<4> = v231; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v434 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v197, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v434 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v434 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v197, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v434 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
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
									v234 = fla((fp as u64).wrapping_add(34560), 4);
									v435 = (fp as u64).wrapping_add(34560);
									v235 = iee767b3710886d8a(cx, fp.wrapping_add(36352), v197, splat64(v203 as u64), splat(v149 as u32), v435, v436);
									v236 = bsl_r(v197, v235, splat(if false { u32::MAX } else { 0 }));
									v237 = (fp as u64).wrapping_add(21008);
									v238 = (((v237 as u64)) as *const u32).read_unaligned();
									v239 = fla((fp as u64).wrapping_add(24576), 4);
									v439 = (fp as u64).wrapping_add(24576);
									core::ptr::copy((v71 as u64) as *const u8, (v203 as u64) as *mut u8, 176);
									if v198 {
										v252 = 0u32;
										'l45: loop {
											v254 = ((v252 as u64)).wrapping_mul(8u64);
											v438 = v254.wrapping_shl(5u64 as u32);
											v255 = add64(v234, splat64(v438 as u64));
											v257 = i16ac204cdd657e7e(cx, fp.wrapping_add(36352), v197, v144, v165, v238.wrapping_add(v252));
											{ let v: R<4> = v257; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v438 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v197, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v438 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v438 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v197, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v438 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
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
									v260 = iee767b3710886d8a(cx, fp.wrapping_add(36352), v197, splat64(v203 as u64), splat(v149 as u32), v435, v439);
									v262 = bsl_r(v197, and_r(v260, v236), splat(if false { u32::MAX } else { 0 }));
									v263 = (fp as u64).wrapping_add(21012);
									v264 = (((v263 as u64)) as *const u32).read_unaligned();
									v265 = fla((fp as u64).wrapping_add(25088), 4);
									v442 = (fp as u64).wrapping_add(25088);
									core::ptr::copy((v71 as u64) as *const u8, (v203 as u64) as *mut u8, 176);
									if v198 {
										v278 = 0u32;
										'l58: loop {
											v280 = ((v278 as u64)).wrapping_mul(8u64);
											v441 = v280.wrapping_shl(5u64 as u32);
											v281 = add64(v234, splat64(v441 as u64));
											v283 = i16ac204cdd657e7e(cx, fp.wrapping_add(36352), v197, v144, v165, v264.wrapping_add(v278));
											{ let v: R<4> = v283; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v441 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v197, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v441 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v441 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v197, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v441 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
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
								v286 = iee767b3710886d8a(cx, fp.wrapping_add(36352), v197, splat64(v203 as u64), splat(v149 as u32), v435, v442);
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
							v212 = fla((fp as u64).wrapping_add(26368), 8);
							if24a9ae422b448ba(cx, fp.wrapping_add(27648), v14, v211, a30, a31, a27);
							v214 = fla((fp as u64).wrapping_add(30720), 8);
							cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(30720), &v14, 8);
							cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(26368), &v14, 8);
							v219 = and_r(v195, ceq_r(v207, R([vdupq_n_u32(0); 2])));
							v220 = bic_r(v14, v219);
							v222 = ib34fede5257da79d(cx, fp.wrapping_add(27648), v14, bsl_r(v220, splat(4294967295u32 as u32), v165), a30, a31, a27);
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
								v306 = fla((fp as u64).wrapping_add(25344), 4);
								v307 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(25344)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v308 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v307.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
								v311 = v308;
								break 'b55;
							} else {
								v311 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v313 = i461b9ce87551112e(cx, fp.wrapping_add(27648), v14, bsl_r(v210, splat(0u32 as u32), v311), a30, a31, a27);
							v314 = v163.wrapping_add(v313);
							if v304 {
								v316 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v318 = mul_r(splat(8u32 as u32), add_r(v164, v316));
								v321 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(0u32 as u32))));
								v323 = add64(splat64(v147 as u64), cat_w(v321, R([vdupq_n_u32(0); 2])));
								v324 = (fp as u64).wrapping_add(21000);
								v325 = (((v324 as u64)) as *const u32).read_unaligned();
								v326 = i16ac204cdd657e7e(cx, fp.wrapping_add(27648), v303, v144, v165, v325);
								{ let i = words2(v321); stj_u64(v303, v326, |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v331 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(1u32 as u32))));
								v333 = add64(splat64(v147 as u64), cat_w(v331, R([vdupq_n_u32(0); 2])));
								v334 = fla((fp as u64).wrapping_add(24064), 4);
								v335 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24064)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let i = words2(v331); stj_u64(v303, cat_w(v335, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v340 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(2u32 as u32))));
								v342 = add64(splat64(v147 as u64), cat_w(v340, R([vdupq_n_u32(0); 2])));
								v343 = fla((fp as u64).wrapping_add(24576), 4);
								v344 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let i = words2(v340); stj_u64(v303, cat_w(v344, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(3u32 as u32))));
								v351 = add64(splat64(v147 as u64), cat_w(v349, R([vdupq_n_u32(0); 2])));
								v352 = fla((fp as u64).wrapping_add(25088), 4);
								v353 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(25088)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let i = words2(v349); stj_u64(v303, cat_w(v353, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(4u32 as u32))));
								v360 = add64(splat64(v147 as u64), cat_w(v358, R([vdupq_n_u32(0); 2])));
								v361 = fla((fp as u64).wrapping_add(24192), 4);
								v362 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let i = words2(v358); stj_u64(v303, cat_w(v362, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(5u32 as u32))));
								v369 = add64(splat64(v147 as u64), cat_w(v367, R([vdupq_n_u32(0); 2])));
								v370 = fla((fp as u64).wrapping_add(24320), 4);
								v371 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let i = words2(v367); stj_u64(v303, cat_w(v371, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(6u32 as u32))));
								v378 = add64(splat64(v147 as u64), cat_w(v376, R([vdupq_n_u32(0); 2])));
								v379 = fla((fp as u64).wrapping_add(24704), 4);
								v380 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24704)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let i = words2(v376); stj_u64(v303, cat_w(v380, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(7u32 as u32))));
								v387 = add64(splat64(v147 as u64), cat_w(v385, R([vdupq_n_u32(0); 2])));
								v388 = fla((fp as u64).wrapping_add(24832), 4);
								v389 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24832)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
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
						v413 = i2b0e86c58884f0fd(cx, fp.wrapping_add(27648), v178, v144, v171, v412);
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

/// `own_len`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic6d553f23443df54(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v16 = v15;
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v16);
			v20 = lda_u64(add64(a0, splat64(8u64 as u64)), v17);
			v22 = lda_u32_o(add64(v20, splat64(4u64 as u64)), v17);
			v23 = any(&v18);
			if v23 {
				v29 = lda_u64(a0, v18);
				v31 = lda_u32(add64(a0, splat64(16u64 as u64)), v18);
				v36 = lda_u32_o(add64(v29, cat_w(add_r(add_r(v31, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
				v37 = bsl_r(v18, v36, v22);
				v27 = v37;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = i26138d0e7ea47327(cx, fp.wrapping_add(0), v1, v8);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `k0_regex`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic6dc4f16e1735b60(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v17: u32;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v88: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v113: R<2>;
	let mut v114: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v206: R<2>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: u64;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v237: R<4>;
	let mut v241: R<4>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v307: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v260: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v299: R<4>;
	let mut v300: i64;
	let mut v302: R<4>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v293: R<2>;
	'b5: {
		v2 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v30 = (l64(a0)[first(&v2) & 7] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = (l64(a1)[first(&v2) & 7] as u64);
		v36 = eq64(a1, splat64(v34 as u64));
		v37 = bic_r(v2, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a7)[first(&v2) & 7] as u64);
		v41 = eq64(a7, splat64(v39 as u64));
		v42 = bic_r(v2, v41);
		v43 = orr_r(v38, v42);
		v44 = any(&v43);
		if v44 {
			'b7: {
				v46 = i04a43c4a627ffec8(cx, fp.wrapping_add(6656), v2, a0, a4, 30u32);
				v48 = cne_r(v46, splat(4294967295u32 as u32));
				v49 = and_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					v56 = add64(a0, splat64(8u64 as u64));
					v57 = lda_u64(v56, v49);
					v58 = add64(a0, splat64(40u64 as u64));
					v59 = lda_u64(v56, v49);
					v60 = if759477829c8a117(cx, fp.wrapping_add(7680), v49, v57, v58, v59, v46);
					(v84, v85, v86, v87) = (v49, v60, splat(0u32 as u32), splat(4294967295u32 as u32));
					'l6: loop {
						v88 = any(&v84);
						if v88 {
							v91 = cne_r(v85, splat(4294967295u32 as u32));
							v92 = and_r(v84, v91);
							v93 = any(&v92);
							if v93 {
								v96 = i94c0c8dc63663a8c(cx, fp.wrapping_add(6656), v92, a0, v85);
								v97 = v96;
								v98 = and_r(v92, v97);
								v100 = ceq_r(v86, splat(0u32 as u32));
								v101 = and_r(v98, v100);
								v102 = bsl_r(v101, v85, v87);
								v104 = bsl_r(v98, add_r(v86, splat(1u32 as u32)), v86);
								if v93 {
									v107 = i676d9edddcccd1d6(cx, fp.wrapping_add(6656), v92, a0, v46, v85);
									(v84, v85, v86, v87) = (v92, v107, v104, v102);
									continue 'l6;
								} else {
									(v63, v64) = (v104, v102);
									break 'b7;
								}
							} else {
								(v63, v64) = (v86, v87);
								break 'b7;
							}
						} else {
							(v63, v64) = (v86, v87);
							break 'b7;
						}
					}
				} else {
					(v63, v64) = (splat(0u32 as u32), splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			'b14: {
				v65 = ne64(a5, splat64((0i64 as i64) as u64));
				v66 = v65;
				v67 = and_r(v2, v66);
				v69 = lda_u64(add64(a0, splat64(264u64 as u64)), v67);
				v70 = eq64(a5, v69);
				v71 = v70;
				v72 = bic_r(v67, v71);
				v73 = add64(a0, splat64(256u64 as u64));
				v74 = lda_u64(v73, v72);
				v75 = eq64(a5, v74);
				v80 = and_r(v65, orr_r(v70, and_r(v75, ceq_r(v63, splat(3u32 as u32)))));
				v81 = and_r(v2, v80);
				v82 = any(&v81);
				if v82 {
					sta_u32(a7, v81, a4);
					(v113, v114) = (v81, 19u32);
					break 'b14;
				} else {
					(v113, v114) = (v11, v17);
					break 'b14;
				}
			}
			v115 = bic_r(v2, v113);
			v116 = any(&v115);
			if v116 {
				'b21: {
					v118 = ceq_r(v64, splat(4294967295u32 as u32));
					v119 = v118;
					v120 = bic_r(v115, v119);
					v121 = any(&v120);
					if v121 {
						v124 = fla((fp as u64).wrapping_add(3072), 24);
						v125 = i1ba788ee8f9fed77(cx, fp.wrapping_add(6656), v120, a0, v64, v124);
						v127 = bsl_r(v120, ceq_r(v125, R([vdupq_n_u32(0); 2])), v118);
						v130 = v127;
						break 'b21;
					} else {
						v130 = v118;
						break 'b21;
					}
				}
				v131 = v130;
				v132 = and_r(v115, v131);
				v133 = bsl_r(v132, splat(4294967295u32 as u32), splat(v114 as u32));
				v134 = orr_r(v113, v132);
				v135 = bic_r(v115, v134);
				v136 = any(&v135);
				if v136 {
					'b26: {
						v138 = and_r(v135, v66);
						v139 = add64(a0, splat64(248u64 as u64));
						v140 = lda_u64(v139, v138);
						v141 = eq64(a5, v140);
						v142 = v141;
						v143 = bic_r(v138, v142);
						v144 = lda_u64(v73, v143);
						v147 = and_r(v65, orr_r(v141, eq64(a5, v144)));
						v148 = v147;
						v149 = and_r(v135, v148);
						v150 = any(&v149);
						if v150 {
							v153 = fla((fp as u64).wrapping_add(3072), 24);
							v154 = i4725f045f889c9e6(cx, fp.wrapping_add(6656), v149, v153);
							v155 = bsl_r(v149, v154, v147);
							v158 = v155;
							break 'b26;
						} else {
							v158 = v147;
							break 'b26;
						}
					}
					'b29: {
						v159 = v158;
						v160 = and_r(v135, v159);
						v161 = any(&v160);
						if v161 {
							sta_u32(a7, v160, a4);
							v164 = bsl_r(v160, splat(20u32 as u32), v133);
							v165 = orr_r(v134, v160);
							(v168, v169) = (v165, v164);
							break 'b29;
						} else {
							(v168, v169) = (v134, v133);
							break 'b29;
						}
					}
					v170 = bic_r(v135, v168);
					v171 = any(&v170);
					if v171 {
						v173 = ceq_r(a6, R([vdupq_n_u32(0); 2]));
						v175 = orr_r(v173, eq64(a5, splat64((0i64 as i64) as u64)));
						v176 = v175;
						v177 = bic_r(v170, v176);
						v178 = lda_u64(v139, v177);
						v179 = ne64(a5, v178);
						v180 = v179;
						v181 = and_r(v177, v180);
						v182 = lda_u64(v73, v181);
						v186 = orr_r(v175, and_r(v179, ne64(a5, v182)));
						v187 = and_r(v170, v186);
						v188 = bsl_r(v187, splat(4294967295u32 as u32), v169);
						v189 = orr_r(v168, v187);
						v190 = bic_r(v170, v189);
						v191 = any(&v190);
						if v191 {
							v194 = add64(a0, splat64(8u64 as u64));
							v195 = lda_u64(v194, v190);
							v196 = add64(a0, splat64(40u64 as u64));
							v197 = lda_u64(v194, v190);
							v198 = i1e0543aad411c097(cx, fp.wrapping_add(6656), v190, v195, v196, v197, a2);
							v199 = add_r(a2, splat(1u32 as u32));
							(v202, v203) = (v190, v199);
							'l34: loop {
								'b39: {
									v204 = any(&v202);
									if v204 {
										v209 = clt_r(v203, v198);
										v210 = and_r(v202, v209);
										v211 = any(&v210);
										if v211 {
											'b44: {
												v214 = i37095b1c0b0ad295(cx, fp.wrapping_add(7680), v210, a0, v203);
												v217 = cne_r(and_r(v214, splat(65535u32 as u32)), splat(42u32 as u32));
												v218 = and_r(v210, v217);
												v219 = bic_r(v210, v218);
												v220 = bic_r(v219, v189);
												v221 = any(&v220);
												if v221 {
													'b45: {
														v224 = fla((fp as u64).wrapping_add(3072), 24);
														v225 = fla((fp as u64).wrapping_add(4608), 24);
														v226 = (l64(a0)[first(&v220) & 7] as u64);
														v228 = eq64(a0, splat64(v226 as u64));
														v229 = bic_r(v220, v228);
														v230 = any(&v229);
														if v230 {
															ibf4319a268c397e9(cx, fp.wrapping_add(6656), v220, a0, v203);
															v237 = fla((fp as u64).wrapping_add(8192), 24);
															cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(8192), &v220, 24);
															break 'b45;
														} else {
															i4b8f68475741e724(cx, fp.wrapping_add(6656), v220, v226, v203);
															v241 = fla((fp as u64).wrapping_add(8192), 24);
															cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(8192), &v220, 24);
															break 'b45;
														}
													}
													v244 = i85bbbca1290f8e2f(cx, fp.wrapping_add(6656), v220, v224, v225);
													v246 = ceq_r(v244, splat(4294967295u32 as u32));
													v247 = and_r(v220, v246);
													v248 = orr_r(v218, v247);
													v249 = bic_r(v220, v248);
													v250 = bic_r(v249, v189);
													v251 = any(&v250);
													if v251 {
														(v255, v256, v257) = (v250, v199, splat(if false { u32::MAX } else { 0 }));
														'l50: loop {
															'b55: {
																v258 = any(&v255);
																if v258 {
																	v266 = clt_r(v256, v203);
																	v269 = and_r(v266, ceq_r(v257, R([vdupq_n_u32(0); 2])));
																	v270 = and_r(v255, v269);
																	v271 = any(&v270);
																	if v271 {
																		'b60: {
																			v274 = i37095b1c0b0ad295(cx, fp.wrapping_add(7680), v270, a0, v256);
																			v276 = ceq_r(and_r(v274, splat(65535u32 as u32)), splat(42u32 as u32));
																			v277 = v276;
																			v278 = and_r(v270, v277);
																			v279 = any(&v278);
																			if v279 {
																				v282 = idec09aa70d097b86(cx, fp.wrapping_add(6656), v278, a0, v256);
																				v283 = idec09aa70d097b86(cx, fp.wrapping_add(6656), v278, a0, v203);
																				v285 = bsl_r(v278, eq64(v282, v283), v276);
																				v288 = v285;
																				break 'b60;
																			} else {
																				v288 = v276;
																				break 'b60;
																			}
																		}
																		v289 = bsl_r(v270, v288, v257);
																		v290 = bic_r(v270, v189);
																		v291 = any(&v290);
																		if v291 {
																			v293 = add_r(v256, splat(1u32 as u32));
																			(v255, v256, v257) = (v290, v293, v289);
																			continue 'l50;
																		} else {
																			v260 = v289;
																			break 'b55;
																		}
																	} else {
																		v260 = v257;
																		break 'b55;
																	}
																} else {
																	v260 = v257;
																	break 'b55;
																}
															}
															v262 = ceq_r(v260, R([vdupq_n_u32(0); 2]));
															v263 = and_r(v250, v262);
															v264 = any(&v263);
															if v264 {
																v297 = lda_u64(add64(a0, splat64(176u64 as u64)), v263);
																v298 = cat_w(a2, R([vdupq_n_u32(0); 2]));
																v299 = sx64(a3);
																v300 = ((-1i64 as i32) as i64);
																v302 = cat_w(add_r(v63, v244), R([vdupq_n_u32(0); 2]));
																i46a6b5ba30b63c9a(cx, fp.wrapping_add(6656), v263, a1, 2u32, v297, v298, v299, splat64(v300 as u64), v302, cat_w(v203, R([vdupq_n_u32(0); 2])));
																break 'b44;
															} else {
																break 'b44;
															}
														}
													} else {
														break 'b44;
													}
												} else {
													break 'b44;
												}
											}
											v233 = bic_r(v210, v189);
											v234 = any(&v233);
											if v234 {
												v307 = add_r(v203, splat(1u32 as u32));
												(v202, v203) = (v233, v307);
												continue 'l34;
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								}
								v206 = bsl_r(v190, splat(4294967295u32 as u32), v188);
								v54 = v206;
								break 'b5;
							}
						} else {
							v54 = v188;
							break 'b5;
						}
					} else {
						v54 = v169;
						break 'b5;
					}
				} else {
					v54 = v133;
					break 'b5;
				}
			} else {
				v54 = splat(v114 as u32);
				break 'b5;
			}
		} else {
			v52 = icc408e01fc85ba84(cx, fp.wrapping_add(0), v2, v30, v34, a2, a3, a4, a5, a6, v39);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `wv_run_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic6e548353502016a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v11: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v9 = lda_u64(a1, v0);
	v11 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
	v16 = lda_u32_o(add64(v9, mul64(cat_w(add_r(v11, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v0);
	v17 = i9331cb108c359e68(cx, fp.wrapping_add(16896), v0, a0, v16);
	v19 = i76a67fe81132699f(cx, fp.wrapping_add(8704), v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic6f18e38dbea1e39(cx: Cx) {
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
	ib028f6e2f95eee1a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic705b8c4f61e75d2(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `wv_end_rel`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic705dfdcf67fdde9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v2);
			v37 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v39 = lda_u32_o(add64(a0, splat64(488u64 as u64)), v2);
			v44 = lda_u32_o(add64(a0, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v37)), R([vdupq_n_u32(0); 2]))), v2);
			v48 = lda_u32_o(add64(a0, cat_w(add_r(v44, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v50 = ceq_r(v48, splat(0u32 as u32));
			v51 = bic_r(v2, v50);
			v52 = any(&v51);
			if v52 {
				v58 = i15af50fa3127a620(cx, fp.wrapping_add(2048), v51, a0, v37, splat(a4 as u32));
				v62 = lda_u32_o(add64(a0, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v51);
				v63 = i7baeab61bf5819cd(cx, fp.wrapping_add(2048), v51, a1, v62);
				v64 = bsl_r(v51, v63, splat(4294967295u32 as u32));
				v56 = v64;
				break 'b5;
			} else {
				v56 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v54 = i077aac97d3d8967b(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3, a4);
			v56 = v54;
			break 'b5;
		}
	}
	return v56;
}

/// `ord_a1`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic732a8dda22599ab(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `merge_digests_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic74bcec4659d1d6a(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i0c242984da4a4389(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic7605b13d9bd3c8f(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i80daf6e6408cee00(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `state_reading`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic770cb58cb7cd4a3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v12: bool;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v96: u64;
	let mut v65: R<4>;
	let mut v97: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v94: R<2>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v13 = 0u32;
	sta_u64(a3, v1, splat64(0u64 as u64));
	v15 = add64(a3, splat64(8u64 as u64));
	sta_u64(v15, v1, splat64(0u64 as u64));
	v17 = add64(a3, splat64(16u64 as u64));
	sta_u64(v17, v1, splat64(0u64 as u64));
	(v20, v21, v22, v23, v24) = (v1, a1, splat(v13 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		v25 = any(&v20);
		if v25 {
			v28 = cne_r(v21, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = any(&v29);
			if v30 {
				'b8: {
					v33 = fla((fp as u64).wrapping_add(6656), 80);
					v34 = fla((fp as u64).wrapping_add(9216), 80);
					v35 = (l64(a0)[first(&v29) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						ide1a6f8a5c2fea25(cx, fp.wrapping_add(12288), v29, a0, v21);
						v43 = fla((fp as u64).wrapping_add(20992), 80);
						cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					} else {
						ib8f1e233fd8b0629(cx, fp.wrapping_add(12288), v29, v35, v21);
						v47 = fla((fp as u64).wrapping_add(20992), 80);
						cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					}
				}
				'b13: {
					cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(9216), &v29, 80);
					v52 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v54 = cne_r(ld_u8(((fp as u64).wrapping_add(9216).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v55 = bsl_r(v29, v52, v22);
					v56 = bsl_r(v29, v54, v23);
					v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
					v59 = and_r(v29, v58);
					v60 = any(&v59);
					if v60 {
						'b14: {
							v62 = fla((fp as u64).wrapping_add(12288), 80);
							cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(6656), &v59, 80);
							v64 = fla((fp as u64).wrapping_add(15360), 4);
							v96 = (fp as u64).wrapping_add(15360);
							v65 = fla((fp as u64).wrapping_add(15616), 4);
							v97 = (fp as u64).wrapping_add(15616);
							v66 = i510d70acf9e24d98(cx, fp.wrapping_add(16384), v59, v62, a2, v96, v97);
							v67 = v66;
							v68 = and_r(v59, v67);
							v69 = any(&v68);
							if v69 {
								v76 = ld_u64(((fp as u64).wrapping_add(12288)) as *const u8, iota(0), 80);
								v77 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v78 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v79 = ia9a0cf47a4384590(cx, fp.wrapping_add(16384), v68, v76, v77, v78, a3);
								v80 = bsl_r(v68, v79, v66);
								v83 = v80;
								break 'b14;
							} else {
								v83 = v66;
								break 'b14;
							}
						}
						'b17: {
							v85 = ceq_r(v83, R([vdupq_n_u32(0); 2]));
							v86 = and_r(v59, v85);
							v87 = any(&v86);
							if v87 {
								sta_u64(a3, v86, splat64(0u64 as u64));
								sta_u64(v15, v86, splat64(0u64 as u64));
								sta_u64(v17, v86, splat64(0u64 as u64));
								break 'b17;
							} else {
								break 'b17;
							}
						}
						v94 = orr_r(v24, v59);
						v72 = v94;
						break 'b13;
					} else {
						v72 = v24;
						break 'b13;
					}
				}
				v73 = bic_r(v29, v72);
				v74 = bsl_r(v73, v55, v21);
				(v20, v21, v22, v23, v24) = (v73, v74, v55, v56, v72);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_add_shared`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic7848659d84d533a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v11: R<2>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v56: u64;
	let mut v72: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v107: R<4>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: i64;
	let mut v88: R<4>;
	let mut v89: i64;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v105: R<4>;
	v11 = k;
	v28 = iab5a03801773a859(cx, fp.wrapping_add(3072), v11, 0u64, 0u32, a1);
	v30 = lo::<2, 4>(shr64(v28, (56u64 as u32) % 64));
	v32 = orr_r(shl64(v28, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v34, v35, v36) = (v11, v32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v37 = any(&v34);
			if v37 {
				v61 = eq64(and_r(v35, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v62 = and_r(v34, v61);
				v63 = any(&v62);
				if v63 {
					v67 = bsl_w(v62, shl64(v35, (1u64 as u32) % 64), v35);
					v69 = bsl_r(v62, add_r(v36, splat(1u32 as u32)), v36);
					(v34, v35, v36) = (v62, v67, v69);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v39 = add_r(v36, splat(1u32 as u32));
			i7a7000004b7d723e(cx, fp.wrapping_add(2048), v11, a0, v30, v39);
			v41 = a0.wrapping_add(336u64);
			v44 = lo::<2, 4>(and_r(shr64(v28, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v47 = add64(splat64(v41 as u64), mul64(cat_w(v44, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v50 = eq64(and_r(v28, splat64(1u64 as u64)), splat64(0u64 as u64));
			v51 = bic_r(v11, v50);
			{ let mut b = bits(&v11); if b != 0 { let _ix = words2(v44); let _ab: u64 = 0u64.wrapping_add((v41 as u64)); let xs = words2(bsl_r(v51, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			v56 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v56 == 3u64)) {
				v72 = a0.wrapping_add(51536u64);
				v73 = mul_r(v30, splat(32u32 as u32));
				v75 = clt_r(v39, splat(32u32 as u32));
				v76 = bic_r(v11, v75);
				v79 = sub_r(add_r(v73, bsl_r(v76, splat(32u32 as u32), v39)), splat(1u32 as u32));
				{ let mut b = bits(&v11); if b != 0 { let _ix = words2(v79); let _ab: u64 = 0u64.wrapping_add((v72 as u64)); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
				v107 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v85 = a0.wrapping_add(2384u64);
				v86 = a0.wrapping_add(24u64);
				v87 = (((v86 as u64)) as *const i64).read_unaligned();
				v88 = sub64(a1, splat64(v87 as u64));
				v89 = (((v86 as u64)) as *const i64).read_unaligned();
				v90 = ge64s(a1, splat64(v89 as u64));
				v92 = and_r(v90, ge64s(v88, splat64((0i64 as i64) as u64)));
				v95 = and_r(v92, lt64s(v88, splat64((4096i64 as i64) as u64)));
				v96 = bic_r(v11, v95);
				v98 = bsl_r(v96, splat(4294967295u32 as u32), (lo::<2, 4>(v88)));
				v102 = { let mut b = bits(&v11); let mut o = [0; 8]; if b != 0 { let _ix = words2(v98); let _ab: u64 = 0u64.wrapping_add((v85 as u64)); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v105 = add64(mul64(splat64(2u64 as u64), cat_w(v102, R([vdupq_n_u32(0); 2]))), splat64(1u64 as u64));
				v107 = v105;
				break 'b9;
			}
		}
		return v107;
	}
}

/// `own_bloom_hash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic7ccad6711619e2b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v34: R<4>;
	let mut v41: bool;
	let mut v36: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v43: R<4>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v65: u32;
	'b4: {
		v2 = k;
		v15 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
		v19 = lda_u32_o(add64(a1, cat_w(add_r(v15, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v20 = add_r(v15, splat(8u32 as u32));
		v24 = lda_u8_o(add64(a1, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v26 = i627f9085c153e22d(cx, fp.wrapping_add(10240), v2, a0, a3, v24);
		v28 = cgt_r(v19, splat(1u32 as u32));
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			(v38, v39, v40) = (v29, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v41 = any(&v38);
					if v41 {
						v49 = clt_r(splat(v39 as u32), v19);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							v57 = lda_u8(add64(a1, cat_w(add_r(v20, splat(v39 as u32)), R([vdupq_n_u32(0); 2]))), v50);
							v59 = i627f9085c153e22d(cx, fp.wrapping_add(10240), v50, a0, a3, v57);
							v61 = if3a19ac111e31064(cx, fp.wrapping_add(10240), v50, 0u64, 0u32, v40, v59);
							v62 = bsl_w(v50, v61, v40);
							if v51 {
								v65 = v39.wrapping_add(1u32);
								(v38, v39, v40) = (v50, v65, v62);
								continue 'l3;
							} else {
								v43 = v62;
								break 'b9;
							}
						} else {
							v43 = v40;
							break 'b9;
						}
					} else {
						v43 = v40;
						break 'b9;
					}
				}
				v44 = icb712607ec6cc54d(cx, fp.wrapping_add(10240), v29, 0u64, 0u32, v43, 24301u64);
				v46 = bsl_w(v29, v44, v26);
				v34 = v46;
				break 'b4;
			}
		} else {
			v34 = v26;
			break 'b4;
		}
	}
	v36 = iab5a03801773a859(cx, fp.wrapping_add(10240), v2, 0u64, 0u32, v34);
	return v36;
}

/// `plan_order_patterns`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic7db6be01a1db126(cx: Cx) {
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
	i1fdc3decebf40a65(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `probe_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic7f3661074ef2cf6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v25: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v50: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v60: i32;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v83: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v89: u32;
	let mut v90: i64;
	let mut v92: i64;
	let mut v93: bool;
	let mut v96: bool;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v127: u32;
	let mut v129: bool;
	let mut v132: bool;
	let mut v100: u32;
	let mut v102: u32;
	let mut v103: bool;
	let mut v146: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v106: u64;
	let mut v110: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v173: u32;
	let mut v178: u32;
	let mut v175: u32;
	let mut v313: u32;
	let mut v314: R<2>;
	let mut v114: R<2>;
	let mut v120: R<2>;
	let mut v179: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v187: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v196: u32;
	let mut v198: u32;
	let mut v317: u32;
	let mut v117: R<2>;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v219: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: i64;
	let mut v213: u32;
	let mut v215: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v223: bool;
	let mut v301: u32;
	let mut v302: u32;
	let mut v225: u32;
	let mut v230: u32;
	let mut v231: i32;
	let mut v235: u32;
	let mut v241: u32;
	let mut v242: i32;
	let mut v251: u64;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: bool;
	let mut v247: u64;
	let mut v257: u32;
	let mut v258: i64;
	let mut v260: i64;
	let mut v262: bool;
	let mut v265: bool;
	let mut v270: R<2>;
	let mut v274: u32;
	let mut v276: u32;
	let mut v277: bool;
	let mut v281: u64;
	let mut v286: R<2>;
	let mut v293: u64;
	let mut v289: u32;
	let mut v290: R<2>;
	let mut v298: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v25 = 0u32;
	(v33, v34) = (v4, v25);
	'l1: loop {
		'b4: {
			v35 = a0.wrapping_add(320u64);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v37 = (v36 == 3u32);
			if v37 {
				v69 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
				v70 = (v69 != 0u32);
				v73 = v70;
				break 'b4;
			} else {
				v73 = v37;
				break 'b4;
			}
		}
		'b8: {
			if v73 {
				(v39, v40) = (v33, v34);
				'l7: loop {
					'b13: {
						v41 = a0.wrapping_add(328u64);
						v42 = (((v41 as u64)) as *const u32).read_unaligned();
						v43 = v42.wrapping_sub(1u32);
						v44 = a0.wrapping_add(184u64);
						v46 = (((v44.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v47 = v46.wrapping_add(v43);
						v48 = (((v44 as u64)) as *const u64).read_unaligned();
						v50 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
						v56 = (((v48.wrapping_add(((v50.wrapping_add(((4u32.wrapping_mul(v43) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
						(((v41 as u64)) as *mut u32).write_unaligned(v56);
						v59 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v60 = i8bcda8908b98cf61(cx, fp.wrapping_add(1536), v2, a0, v44, v47, v59);
						if ((v60 != (0i64 as i32))) {
							(v77, v78) = (v39, v40);
							break 'b13;
						} else {
							'b21: {
								v83 = (fp as u64).wrapping_add(1792);
								core::ptr::copy((v44 as u64) as *const u8, (v83 as u64) as *mut u8, 80);
								v85 = a0.wrapping_add(352u64);
								v86 = (((v85 as u64)) as *const u32).read_unaligned();
								v87 = (v86 != 4294967295u32);
								if v87 {
									v89 = (((v85 as u64)) as *const u32).read_unaligned();
									v90 = i42c09bdb7f0b0600(cx, fp.wrapping_add(5120), v2, v83, v47, v89);
									v92 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
									v93 = (v90 >= v92);
									v96 = v93;
									break 'b21;
								} else {
									v96 = v87;
									break 'b21;
								}
							}
							if v96 {
								(v77, v78) = (v39, v40);
								break 'b13;
							} else {
								v100 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
								v102 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
								v103 = ie02e429598245820(cx, fp.wrapping_add(1536), v2, a0, v100, v102, v44, v47);
								if v103 {
									'b52: {
										v106 = (((v44.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
										if ((v106 != 0u64)) {
											{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v106.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v117 = orr_r(v39, v2);
									(v77, v78) = (v117, v47);
									break 'b13;
								} else {
									v110 = (((v44.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v110 != 0u64)) {
										{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v110.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										(v77, v78) = (v39, v40);
										break 'b13;
									} else {
										(v77, v78) = (v39, v40);
										break 'b13;
									}
								}
							}
						}
					}
					v79 = bic_r(v2, v77);
					v80 = any(&v79);
					if v80 {
						'b34: {
							v123 = (((v35 as u64)) as *const u32).read_unaligned();
							v124 = (v123 == 3u32);
							if v124 {
								v127 = (((v41 as u64)) as *const u32).read_unaligned();
								v129 = if any(&v79) { ((v127 != 0u32)) } else { v124 };
								v132 = v129;
								break 'b34;
							} else {
								v132 = v124;
								break 'b34;
							}
						}
						if v132 {
							(v39, v40) = (v77, v78);
							continue 'l7;
						} else {
							(v63, v64) = (v77, v78);
							break 'b8;
						}
					} else {
						(v63, v64) = (v77, v78);
						break 'b8;
					}
				}
			} else {
				(v63, v64) = (v33, v34);
				break 'b8;
			}
		}
		'b18: {
			v65 = bic_r(v2, v63);
			v66 = any(&v65);
			if v66 {
				'b24: {
					if v66 {
						v154 = a0.wrapping_add(328u64);
						v155 = (((v154 as u64)) as *const u32).read_unaligned();
						v156 = a0.wrapping_add(332u64);
						v157 = (((v156 as u64)) as *const u32).read_unaligned();
						if ((v155 < v157)) {
							(v143, v144, v145) = (v65, v64, v63);
							'l31: loop {
								'b47: {
									v146 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
									if ((v146 == 1u32)) {
										v169 = (((base_on(&v143, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
										v171 = (((base_on(&v143, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
										v172 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
										v173 = i184abddaef3631ac(cx, fp.wrapping_add(1536), v143, v169, 0u32, v171, v172);
										v178 = v173;
										break 'b47;
									} else {
										v175 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v175 == 4u32)) {
											v187 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
											v189 = (((base_on(&v143, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v191 = (((base_on(&v143, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
											v196 = (((base_on(&v143, (v189.wrapping_add(((v191.wrapping_add(4u32.wrapping_mul(v187)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v178 = v196;
											break 'b47;
										} else {
											v198 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v198 == 5u32)) {
												v201 = a0.wrapping_add(184u64);
												v203 = (((base_on(&v143, (v201.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
												v205 = (((base_on(&v143, (v201.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
												v207 = (((base_on(&v143, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v209 = v205.wrapping_add(((v207 as u64)));
												v210 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
												v211 = i11d6295dc5d77c10(cx, fp.wrapping_add(1536), v143, v209, v210);
												v213 = v203.wrapping_add(((v211 as u32)));
												v178 = v213;
												break 'b47;
											} else {
												v215 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
												v178 = v215;
												break 'b47;
											}
										}
									}
								}
								'b57: {
									v179 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
									if any(&v143) { (((v154 as u64)) as *mut u32).write_unaligned(v179.wrapping_add(1u32)); }
									v182 = a0.wrapping_add(184u64);
									v184 = (((base_on(&v143, (v182.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v178 < v184)) {
										(v163, v164) = (v145, v144);
										break 'b57;
									} else {
										v219 = (((base_on(&v143, (v182.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v178 >= v219)) {
											(v163, v164) = (v145, v144);
											break 'b57;
										} else {
											v223 = any(&v143);
											if v223 {
												'b70: {
													v225 = (((v35 as u64)) as *const u32).read_unaligned();
													if ((v225 == 0u32)) {
														v230 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
														v231 = i8bcda8908b98cf61(cx, fp.wrapping_add(1536), v143, a0, v182, v178, v230);
														if ((v231 != (0i64 as i32))) {
															v235 = (((v156 as u64)) as *const u32).read_unaligned();
															(((v154 as u64)) as *mut u32).write_unaligned(v235);
															(v163, v164) = (v145, v144);
															break 'b57;
														} else {
															break 'b70;
														}
													} else {
														break 'b70;
													}
												}
												if v223 {
													'b75: {
														v241 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
														v242 = i8bcda8908b98cf61(cx, fp.wrapping_add(1536), v143, a0, v182, v178, v241);
														if ((v242 != (0i64 as i32))) {
															break 'b75;
														} else {
															'b80: {
																v251 = (fp as u64).wrapping_add(1792);
																core::ptr::copy((v182 as u64) as *const u8, (v251 as u64) as *mut u8, 80);
																v253 = a0.wrapping_add(352u64);
																v254 = (((v253 as u64)) as *const u32).read_unaligned();
																v255 = (v254 != 4294967295u32);
																if v255 {
																	v257 = (((v253 as u64)) as *const u32).read_unaligned();
																	v258 = i42c09bdb7f0b0600(cx, fp.wrapping_add(5120), v143, v251, v178, v257);
																	v260 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																	v262 = if any(&v143) { ((v258 >= v260)) } else { v255 };
																	v265 = v262;
																	break 'b80;
																} else {
																	v265 = v255;
																	break 'b80;
																}
															}
															if v265 {
																break 'b75;
															} else {
																if v223 {
																	v274 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
																	v276 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
																	v277 = ie02e429598245820(cx, fp.wrapping_add(1536), v143, a0, v274, v276, v182, v178);
																	if v277 {
																		'b91: {
																			v281 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																			if ((v281 != 0u64)) {
																				{ let b = bits(&v143); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v281.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																				break 'b91;
																			} else {
																				break 'b91;
																			}
																		}
																		v289 = if any(&v143) { v178 } else { v144 };
																		v290 = orr_r(v145, v143);
																		(v163, v164) = (v290, v289);
																		break 'b57;
																	} else {
																		if v223 {
																			v293 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																			if ((v293 != 0u64)) {
																				{ let b = bits(&v143); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v293.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																				(v163, v164) = (v145, v144);
																				break 'b57;
																			} else {
																				(v163, v164) = (v145, v144);
																				break 'b57;
																			}
																		} else {
																			(v163, v164) = (v145, v144);
																			break 'b57;
																		}
																	}
																} else {
																	(v163, v164) = (v145, v144);
																	break 'b57;
																}
															}
														}
													}
													v247 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
													if ((v247 != 0u64)) {
														{ let b = bits(&v143); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v247.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
														(v163, v164) = (v145, v144);
														break 'b57;
													} else {
														(v163, v164) = (v145, v144);
														break 'b57;
													}
												} else {
													(v163, v164) = (v145, v144);
													break 'b57;
												}
											} else {
												(v163, v164) = (v145, v144);
												break 'b57;
											}
										}
									}
								}
								v165 = bic_r(v143, v163);
								v166 = any(&v165);
								if v166 {
									v301 = (((v154 as u64)) as *const u32).read_unaligned();
									v302 = (((v156 as u64)) as *const u32).read_unaligned();
									if ((v301 < v302)) {
										(v143, v144, v145) = (v165, v164, v163);
										continue 'l31;
									} else {
										(v149, v150) = (v163, v164);
										break 'b24;
									}
								} else {
									(v149, v150) = (v163, v164);
									break 'b24;
								}
							}
						} else {
							(v149, v150) = (v63, v64);
							break 'b24;
						}
					} else {
						(v149, v150) = (v63, v64);
						break 'b24;
					}
				}
				v151 = bic_r(v65, v149);
				v152 = any(&v151);
				if v152 {
					v308 = a0.wrapping_add(316u64);
					v309 = (((v308 as u64)) as *const u32).read_unaligned();
					if ((v309 == 4294967295u32)) {
						v313 = if any(&v151) { 4294967295u32 } else { v150 };
						v314 = orr_r(v149, v151);
						(v138, v139) = (v314, v313);
						break 'b18;
					} else {
						if v152 {
							v317 = (((v308 as u64)) as *const u32).read_unaligned();
							iecbddf1f4e8b9e16(cx, fp.wrapping_add(1536), v151, a0, v317);
							(v138, v139) = (v149, v150);
							break 'b18;
						} else {
							(v138, v139) = (v149, v150);
							break 'b18;
						}
					}
				} else {
					(v138, v139) = (v149, v150);
					break 'b18;
				}
			} else {
				(v138, v139) = (v63, v64);
				break 'b18;
			}
		}
		v140 = bic_r(v2, v138);
		v141 = any(&v140);
		if v141 {
			(v33, v34) = (v138, v139);
			continue 'l1;
		} else {
			return v139;
		}
	}
}

/// `px_insert`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic803fc7e1af622a2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v78: R<2>;
	let mut v87: u32;
	v0 = k;
	v15 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = lda_u32_o(add64(a0, cat_w(v15, R([vdupq_n_u32(0); 2]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v30 = add_r(v15, splat(4u32 as u32));
					v31 = 5u32.wrapping_mul(v21);
					v37 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 2]))), v26);
					v39 = cne_r(v37, a2);
					v40 = and_r(v26, v39);
					v41 = bic_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v56 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v62 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v63 = ic235ca359eeab388(cx, fp.wrapping_add(3584), v41, a3, a4, a2, v50);
						v70 = add64(a0, cat_w(add_r(v62, mul_r(splat(4u32 as u32), and_r(and_r(v63, sub_r(v56, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 2])));
						v72 = { let mut b = bits(&v41); let mut o = [0; 8]; if b != 0 { let a = l64(v70); let xs = words2(add_r(a4, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						v78 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(4u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						sta_u32(add64(a0, cat_w(add_r(v78, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v41, v72);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				if v27 {
					v87 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v87);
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

/// `wave_gate_pick_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic837c5b07cd92445(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v29: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v40: bool;
	let mut v43: u32;
	let mut v46: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = ic615d51c72033cfa(cx, fp.wrapping_add(9216), v4, a0, v13);
		v15 = (((a2 as u64)) as *const u32).read_unaligned();
		v17 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 0u32);
		if v18 {
			v21 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v22 = (v21 == 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v18;
			break 'b3;
		}
	}
	'b6: {
		v26 = (v15 == 3u32);
		if v26 {
			v31 = v26;
			break 'b6;
		} else {
			v29 = (v15 == 4u32);
			if v29 {
				v34 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v35 = (v34 != 0u32);
				v31 = v35;
				break 'b6;
			} else {
				v31 = v29;
				break 'b6;
			}
		}
	}
	'b11: {
		if v25 {
			v40 = v31;
			break 'b11;
		} else {
			v40 = v25;
			break 'b11;
		}
	}
	'b14: {
		if v40 {
			v43 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v46 = v43;
			break 'b14;
		} else {
			v46 = 0u32;
			break 'b14;
		}
	}
	return v46;
}

/// `plan_order_order_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic8c276d57c7b5301(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v11: R<2>;
	let mut v49: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v72: u64;
	let mut v74: u64;
	let mut v87: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v126: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v128: R<2>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v139: R<2>;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v151: u64;
	let mut v155: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v157: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v174: u32;
	v11 = k;
	v49 = 0u32;
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7680);
	v58 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v11);
	v60 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = cne_r(a27, splat(0u32 as u32));
	v65 = and_r(v11, v64);
	v66 = bic_r(v11, v65);
	v67 = any(&v66);
	if v67 {
		'b7: {
			if ((v50 == 0u32)) {
				v72 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v57 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
				v74 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v66, v72);
				if ((v74 != 0u64)) {
					(((v74.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v74.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v74.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v67 {
				if ((0u32 < v52)) {
					v87 = 0u32;
					'l13: loop {
						'b18: {
							v93 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v126 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v122 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v124 = bsl_r(v66, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v126 = v124;
										break 'b19;
									}
								}
								v128 = bsl_r(v66, ceq_r(v126, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								v115 = v128;
								break 'b18;
							} else {
								v115 = splat(if v101 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v116 = v115;
							v117 = and_r(v66, v116);
							v118 = any(&v117);
							if v118 {
								v133 = v94.wrapping_add((((160u32.wrapping_add(v50) as u64)).wrapping_mul(4u64)));
								v134 = (((v133 as u64)) as *const u32).read_unaligned();
								(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v139 = bic_r(v66, v116);
							if v118 {
								v144 = a1.wrapping_add((((v87.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
								v147 = a2.wrapping_add(((v87.wrapping_mul(v56) as u64)));
								v148 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v57 as u64) as *const u8, (v148 as u64) as *mut u8, 176);
								v151 = (((v147.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
								if ((v151 != 0u64)) {
									v161 = (((v144.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v162 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v117, v148, v161);
									v164 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v155 = v164;
									break 'b27;
								} else {
									if v118 {
										v168 = (((v144.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
										v169 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v117, v148, v168);
										v171 = (((v169.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
										v155 = v171;
										break 'b27;
									} else {
										v155 = v49;
										break 'b27;
									}
								}
							} else {
								v155 = v49;
								break 'b27;
							}
						}
						v157 = (words2(bsl_r(v139, splat(0u32 as u32), splat(v155 as u32)))[first(&v66) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v66, v94, v157);
						if v67 {
							v174 = v87.wrapping_add(1u32);
							if v67 {
								if ((v174 < v52)) {
									v87 = v174;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v66);
		return ;
	} else {
		return ;
	}
}

/// `delta_first`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic93f8619d93b61f5(cx: &Cx, fp: *mut u8, k: R<2>, a1: R<4>, a2: u32) -> R<2> {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v37: u32;
	'b3: {
		v4 = k;
		v11 = (l64(a1)[first(&v4) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a1, splat64(8u64 as u64)), v4);
			v25 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v18, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v26 = lda_u32(a1, v4);
			v31 = add64(add64(v25, mul64(cat_w(mul_r(v26, splat(36u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32_o(add64(v31, splat64((((a2 as u64)).wrapping_mul(4u64)) as u64)), v4);
			v39 = v35;
			break 'b3;
		} else {
			v37 = i925585ac77126ba2(cx, fp.wrapping_add(0), v4, v11, a2);
			v39 = splat(v37 as u32);
			break 'b3;
		}
	}
	return v39;
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic96877f44d42f268(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = ib09bc35810773ef4(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i113d0707e7209926(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `perm_span`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic974e9e0a825c518(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) {
	let mut v2: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = i0dbd514d420220c9(cx, fp.wrapping_add(2048), v2, v7, a1);
		v10 = fla((fp as u64).wrapping_add(1280), 4);
		zrow((fp as u64).wrapping_add(1280), &v2, 8);
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v13 = fla((fp as u64).wrapping_add(1408), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i0cb481c452b3aae3(cx, fp.wrapping_add(2048), v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i0cb481c452b3aae3(cx, fp.wrapping_add(2048), v29, v8, v9);
			{ let v = (lo::<2, 4>(v32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v29, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v36 = i0cb481c452b3aae3(cx, fp.wrapping_add(2048), v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let v = (lo::<2, 4>(v36)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v29, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((fp as u64).wrapping_add(1536), 4);
	cpyw((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

