//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `docs_of_docs_of_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fe3fa87bf8ae04b(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v14: R<1>;
	let mut v59: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v79: u32;
	let mut v83: u32;
	let mut v87: u64;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v125: R<1>;
	let mut v122: u32;
	let mut v123: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: u32;
	let mut v138: R<1>;
	let mut v134: u32;
	let mut v136: R<1>;
	let mut v142: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v139: R<1>;
	let mut v160: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: u32;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v186: u64;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v408: u64;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v412: u64;
	let mut v413: u32;
	let mut v414: i64;
	let mut v418: i64;
	let mut v416: i64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v437: u64;
	let mut v205: u64;
	let mut v209: R<1>;
	let mut v420: u64;
	let mut v422: R<1>;
	let mut v425: u64;
	let mut v428: u64;
	let mut v225: u32;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: u64;
	let mut v214: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v222: u32;
	let mut v226: R<2>;
	let mut v228: u64;
	let mut v435: u64;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v436: u64;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v440: u64;
	let mut v302: u32;
	let mut v244: u32;
	let mut v252: u32;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v254: u64;
	let mut v439: u64;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: R<2>;
	let mut v443: u64;
	let mut v306: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v270: u32;
	let mut v278: u32;
	let mut v313: u32;
	let mut v314: u32;
	let mut v280: u64;
	let mut v442: u64;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v316: R<2>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v324: R<2>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v332: R<1>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v341: R<1>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v350: R<1>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v359: R<1>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<1>;
	let mut v368: R<1>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v377: R<1>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v386: R<1>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<1>;
	let mut v292: u32;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v400: u32;
	v14 = k;
	v59 = 0u32;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3 as u64)) as *const u32).read_unaligned();
	v72 = (fp as u64).wrapping_add(8704);
	v73 = (fp as u64).wrapping_add(44544);
	i9698089b3dd3cd53(cx, fp.wrapping_add(27648), v14, v72.wrapping_sub(v73));
	v76 = fla((fp as u64).wrapping_add(8704), 176);
	v77 = (l64(v76)[first(&v14) & 15] as u64);
	core::ptr::copy((v77 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	v79 = iaa5f307f01ec3341(cx, fp.wrapping_add(27648), v14, a29);
	if ((v79 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v83 = id1ba8af78dbc54b1(cx, fp.wrapping_add(27648), v14, v79);
			v87 = a1.wrapping_add((((v79.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v90 = a2.wrapping_add(((v79.wrapping_mul(v70) as u64)));
			v96 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v99 = a29.wrapping_sub(v83);
			v101 = ceq_r(a30, splat(0u32 as u32));
			v102 = and_r(v14, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v105 = a27.wrapping_add(0u64);
					v110 = (((v97.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v111 = (v99 >= v110);
					if v111 {
						v125 = splat(if v111 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v122 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v123 = (v122 != 0u32);
							if v123 {
								v138 = splat(if v123 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v134 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v136 = bsl_r(v102, splat(if ((v134 != 0u32)) { u32::MAX } else { 0 }), splat(if v123 { u32::MAX } else { 0 }));
								v138 = v136;
								break 'b13;
							}
						}
						v139 = bsl_r(v102, v138, splat(if v111 { u32::MAX } else { 0 }));
						v125 = v139;
						break 'b8;
					}
				}
				v126 = v125;
				v127 = bic_r(v102, v126);
				v129 = (words1(bsl_r(v127, splat(0u32 as u32), splat(1u32 as u32)))[first(&v102) & 15] as u32);
				(((v105 as u64)) as *mut u32).write_unaligned(v129);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v116 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v117 = (v116 != 0u32);
		if v117 {
			return ;
		} else {
			'b16: {
				v142 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v90 as u64) as *const u8, (v142 as u64) as *mut u8, 24);
				v145 = (((v87.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v146 = i69bb0c54529c180e(cx, fp.wrapping_add(27648), v14, v72, v145);
				v148 = (((v87.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v149 = i69bb0c54529c180e(cx, fp.wrapping_add(27648), v14, v72, v148);
				v150 = (((v142 as u64)) as *const u64).read_unaligned();
				v151 = (v150 as u32);
				v153 = (((v146.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v155 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v153 < v155)) {
					v160 = v153;
					break 'b16;
				} else {
					v160 = v155;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v160)) {
					(v163, v164, v165, v166) = (0u32, 4294967295u32, 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v167 = add_r(splat(v163 as u32), a30);
							v168 = clt_r(v167, splat(v160 as u32));
							v169 = v168;
							v170 = and_r(v14, v169);
							v171 = any(&v170);
							if v171 {
								v186 = (((v146.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v192 = lda_u32(add64(splat64(v146 as u64), add64(splat64(v186 as u64), mul64(splat64(4u64 as u64), cat_w(v167, R([vdupq_n_u32(0); 1]))))), v170);
								v194 = bsl_r(v170, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v192.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v168);
								v197 = v194;
								break 'b25;
							} else {
								v197 = v168;
								break 'b25;
							}
						}
						'b33: {
							v198 = v197;
							v199 = and_r(v14, v198);
							v200 = any(&v199);
							if v200 {
								'b35: {
									v202 = (fp as u64).wrapping_add(21004);
									v203 = (((v202 as u64)) as *const u32).read_unaligned();
									v204 = fla((fp as u64).wrapping_add(24064), 4);
									v437 = (fp as u64).wrapping_add(24064);
									v205 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v72 as u64) as *const u8, (v205 as u64) as *mut u8, 176);
									if v200 {
										v225 = 0u32;
										'l34: loop {
											v226 = fla((fp as u64).wrapping_add(34560), 4);
											v228 = ((v225 as u64)).wrapping_mul(8u64);
											v435 = v228.wrapping_shl(5u64 as u32);
											v229 = add64(v226, splat64(v435 as u64));
											v231 = i8826a290274a605c(cx, fp.wrapping_add(36352), v199, v146, v167, v203.wrapping_add(v225));
											{ let v: R<2> = v231; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v435 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v199, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v435 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v435 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v199, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v435 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											if v200 {
												v244 = v225.wrapping_add(1u32);
												if v200 {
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
									v436 = (fp as u64).wrapping_add(34560);
									v235 = i5910586145b22127(cx, fp.wrapping_add(36352), v199, splat64(v205 as u64), splat(v151 as u32), v436, v437);
									v236 = bsl_r(v199, v235, splat(if false { u32::MAX } else { 0 }));
									v237 = (fp as u64).wrapping_add(21008);
									v238 = (((v237 as u64)) as *const u32).read_unaligned();
									v239 = fla((fp as u64).wrapping_add(24576), 4);
									v440 = (fp as u64).wrapping_add(24576);
									core::ptr::copy((v72 as u64) as *const u8, (v205 as u64) as *mut u8, 176);
									if v200 {
										v252 = 0u32;
										'l45: loop {
											v254 = ((v252 as u64)).wrapping_mul(8u64);
											v439 = v254.wrapping_shl(5u64 as u32);
											v255 = add64(v234, splat64(v439 as u64));
											v257 = i8826a290274a605c(cx, fp.wrapping_add(36352), v199, v146, v167, v238.wrapping_add(v252));
											{ let v: R<2> = v257; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v439 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v199, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v439 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v439 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v199, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v439 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											if v200 {
												v270 = v252.wrapping_add(1u32);
												if v200 {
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
									v260 = i5910586145b22127(cx, fp.wrapping_add(36352), v199, splat64(v205 as u64), splat(v151 as u32), v436, v440);
									v262 = bsl_r(v199, and_r(v260, v236), splat(if false { u32::MAX } else { 0 }));
									v263 = (fp as u64).wrapping_add(21012);
									v264 = (((v263 as u64)) as *const u32).read_unaligned();
									v265 = fla((fp as u64).wrapping_add(25088), 4);
									v443 = (fp as u64).wrapping_add(25088);
									core::ptr::copy((v72 as u64) as *const u8, (v205 as u64) as *mut u8, 176);
									if v200 {
										v278 = 0u32;
										'l58: loop {
											v280 = ((v278 as u64)).wrapping_mul(8u64);
											v442 = v280.wrapping_shl(5u64 as u32);
											v281 = add64(v234, splat64(v442 as u64));
											v283 = i8826a290274a605c(cx, fp.wrapping_add(36352), v199, v146, v167, v264.wrapping_add(v278));
											{ let v: R<2> = v283; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v442 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v199, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v442 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v442 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v199, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v442 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											if v200 {
												v292 = v278.wrapping_add(1u32);
												if v200 {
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
								v286 = i5910586145b22127(cx, fp.wrapping_add(36352), v199, splat64(v205 as u64), splat(v151 as u32), v436, v443);
								v288 = bsl_r(v199, and_r(v286, v262), splat(if false { u32::MAX } else { 0 }));
								v209 = v288;
								break 'b33;
							} else {
								v209 = splat(if false { u32::MAX } else { 0 });
								break 'b33;
							}
						}
						'b42: {
							v210 = v209;
							v211 = bic_r(v14, v210);
							v212 = bsl_r(v211, splat(0u32 as u32), splat(1u32 as u32));
							v213 = (fp as u64).wrapping_add(26112);
							v214 = (fp as u64).wrapping_add(30720);
							i2b706c2eb3b712eb(cx, fp.wrapping_add(27648), v14, v212, a30, a31, a27, v213.wrapping_sub(v214));
							v219 = and_r(v197, ceq_r(v209, R([vdupq_n_u32(0); 1])));
							v220 = bic_r(v14, v219);
							v222 = i8121e14c9dd2c269(cx, fp.wrapping_add(27648), v14, bsl_r(v220, splat(4294967295u32 as u32), v167), a30, a31, a27);
							if ((v222 < v164)) {
								v302 = v222;
								break 'b42;
							} else {
								v302 = v164;
								break 'b42;
							}
						}
						'b55: {
							v303 = and_r(v14, v210);
							v304 = any(&v303);
							if v304 {
								v306 = fla((fp as u64).wrapping_add(25344), 4);
								v307 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(25344)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v308 = R([{ let r = 0usize; vshlq_u32(v307.0[r], vdupq_n_s32(-3)) }]);
								v311 = v308;
								break 'b55;
							} else {
								v311 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v313 = i5c351b337da47a6e(cx, fp.wrapping_add(27648), v14, bsl_r(v211, splat(0u32 as u32), v311), a30, a31, a27);
							v314 = v165.wrapping_add(v313);
							if v304 {
								v316 = fla((fp as u64).wrapping_add(26112), 8);
								v317 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v319 = mul_r(splat(8u32 as u32), add_r(v166, v317));
								v322 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(0u32 as u32))));
								v324 = add64(splat64(v149 as u64), cat_w(v322, R([vdupq_n_u32(0); 1])));
								v325 = (fp as u64).wrapping_add(21000);
								v326 = (((v325 as u64)) as *const u32).read_unaligned();
								v327 = i8826a290274a605c(cx, fp.wrapping_add(27648), v303, v146, v167, v326);
								{ let i = words1(v322); stj_u64(v303, v327, |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v332 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(1u32 as u32))));
								v334 = add64(splat64(v149 as u64), cat_w(v332, R([vdupq_n_u32(0); 1])));
								v335 = fla((fp as u64).wrapping_add(24064), 4);
								v336 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24064)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								{ let i = words1(v332); stj_u64(v303, cat_w(v336, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v341 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(2u32 as u32))));
								v343 = add64(splat64(v149 as u64), cat_w(v341, R([vdupq_n_u32(0); 1])));
								v344 = fla((fp as u64).wrapping_add(24576), 4);
								v345 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								{ let i = words1(v341); stj_u64(v303, cat_w(v345, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v350 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(3u32 as u32))));
								v352 = add64(splat64(v149 as u64), cat_w(v350, R([vdupq_n_u32(0); 1])));
								v353 = fla((fp as u64).wrapping_add(25088), 4);
								v354 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(25088)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								{ let i = words1(v350); stj_u64(v303, cat_w(v354, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v359 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(4u32 as u32))));
								v361 = add64(splat64(v149 as u64), cat_w(v359, R([vdupq_n_u32(0); 1])));
								v362 = fla((fp as u64).wrapping_add(24192), 4);
								v363 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24192)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								{ let i = words1(v359); stj_u64(v303, cat_w(v363, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v368 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(5u32 as u32))));
								v370 = add64(splat64(v149 as u64), cat_w(v368, R([vdupq_n_u32(0); 1])));
								v371 = fla((fp as u64).wrapping_add(24320), 4);
								v372 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								{ let i = words1(v368); stj_u64(v303, cat_w(v372, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v377 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(6u32 as u32))));
								v379 = add64(splat64(v149 as u64), cat_w(v377, R([vdupq_n_u32(0); 1])));
								v380 = fla((fp as u64).wrapping_add(24704), 4);
								v381 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24704)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								{ let i = words1(v377); stj_u64(v303, cat_w(v381, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v386 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(7u32 as u32))));
								v388 = add64(splat64(v149 as u64), cat_w(v386, R([vdupq_n_u32(0); 1])));
								v389 = fla((fp as u64).wrapping_add(24832), 4);
								v390 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24832)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								{ let i = words1(v386); stj_u64(v303, cat_w(v390, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v395 = fla((fp as u64).wrapping_add(26116), 8);
						v396 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v397 = add_r(v166, v396);
						v398 = any(&v14);
						if v398 {
							v400 = v163.wrapping_add(a31);
							if v398 {
								if ((v400 < v160)) {
									(v163, v164, v165, v166) = (v400, v302, v314, v397);
									continue 'l19;
								} else {
									(v173, v174, v175) = (v302, v397, v314);
									break 'b20;
								}
							} else {
								(v173, v174, v175) = (v302, v397, v314);
								break 'b20;
							}
						} else {
							(v173, v174, v175) = (v302, v397, v314);
							break 'b20;
						}
					}
				} else {
					(v173, v174, v175) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v178 = cne_r(a30, splat(0u32 as u32));
			v179 = and_r(v14, v178);
			v180 = bic_r(v14, v179);
			v181 = any(&v180);
			if v181 {
				'b30: {
					v408 = v149.wrapping_add(336u64);
					if ((v173 != 4294967295u32)) {
						v412 = (fp as u64).wrapping_add(21000);
						v413 = (((v412 as u64)) as *const u32).read_unaligned();
						v414 = i268fd943359c15b0(cx, fp.wrapping_add(27648), v180, v146, v173, v413);
						v418 = v414;
						break 'b30;
					} else {
						v416 = (9223372036854775808u64 as i64);
						v418 = v416;
						break 'b30;
					}
				}
				(((v408 as u64)) as *mut i64).write_unaligned(v418);
				v420 = v149.wrapping_add(320u64);
				v422 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v174));
				(((v420 as u64)) as *mut u64).write_unaligned((l64(cat_w(v422, R([vdupq_n_u32(0); 1])))[last(&v180)] as u64));
				v425 = v149.wrapping_add(328u64);
				(((v425 as u64)) as *mut u64).write_unaligned((l64(cat_w(v174, R([vdupq_n_u32(0); 1])))[last(&v180)] as u64));
				v428 = v149.wrapping_add(344u64);
				(((v428 as u64)) as *mut u64).write_unaligned(((v175 as u64)));
				(((v98.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words1(v422)[last(&v180)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802c26e3360b0289(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v5 = i684690e5b60414c5(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			v9 = (fp as u64).wrapping_add(18432);
			ia4a1aba8766a849a(cx, fp.wrapping_add(9728), v0, a0, v5, v8.wrapping_sub(v9));
			v12 = fla((fp as u64).wrapping_add(6400), 80);
			v13 = (l64(v12)[first(&v0) & 15] as u64);
			core::ptr::copy((v13 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v15 = if23dcdd5c0e76014(cx, fp.wrapping_add(9728), v0, a0, a1, v5, v8, a2);
			v18 = v15;
			break 'b3;
		} else {
			v18 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v18;
}

/// `wv_key_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i804296ec793ea88e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v19: R<1>;
	let mut v32: i64;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v45: u32;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, 0u32, v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(splat(v15 as u32), a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = (((a1.wrapping_add((((v15 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
					v33 = (v32 as u64);
					v37 = bsl_r(v25, mul_r(eor_r(v16, splat(((v33 as u32)) as u32)), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, splat(((v33.wrapping_shr(32u64 as u32) as u32)) as u32)), splat(3266489917u32 as u32)), v16);
					if v26 {
						v45 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v25, v45, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R([{ let r = 0usize; vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
	}
}

/// `ch_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80568872cb93b3b2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v22: R<1>;
	let mut v43: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v14 = 0u32;
	(v16, v17, v18, v19) = (v1, splat(12u32 as u32), splat(v14 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v26 = clt_r(v17, a2);
				v27 = and_r(v16, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32))));
					v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v27, v33), 1);
					(v39, v40, v41, v42) = (v27, 0u32, v18, v19);
					'l7: loop {
						'b12: {
							v43 = any(&v39);
							if v43 {
								v54 = clt_r(splat(v40 as u32), v36);
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									'b17: {
										v59 = add_r(v17, splat(8u32 as u32));
										v61 = add_r(v59, splat(4u32.wrapping_mul(v40) as u32));
										v63 = cge_r(v61, a2);
										v64 = and_r(v55, v63);
										v65 = bsl_r(v64, splat(4294967295u32 as u32), v41);
										v66 = orr_r(v42, v64);
										v67 = bic_r(v55, v66);
										v68 = any(&v67);
										if v68 {
											'b18: {
												v72 = add_r(a1, mul_r(splat(4u32 as u32), v61));
												v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v72), 1);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v89), 1);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 1]));
													v94 = add_r(v89, splat(4u32 as u32));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v94), 1);
													v103 = bsl_r(v78, eq64(orr_r(v93, shl64(cat_w(v97, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), a3), v76);
													v106 = v103;
													break 'b18;
												} else {
													v106 = v76;
													break 'b18;
												}
											}
											v107 = v106;
											v108 = and_r(v67, v107);
											v109 = bsl_r(v108, v61, v65);
											v110 = orr_r(v66, v108);
											(v82, v83) = (v110, v109);
											break 'b17;
										} else {
											(v82, v83) = (v66, v65);
											break 'b17;
										}
									}
									v84 = bic_r(v55, v82);
									v85 = any(&v84);
									if v85 {
										v112 = v40.wrapping_add(1u32);
										(v39, v40, v41, v42) = (v84, v112, v83, v82);
										continue 'l7;
									} else {
										(v45, v46) = (v82, v83);
										break 'b12;
									}
								} else {
									(v45, v46) = (v42, v41);
									break 'b12;
								}
							} else {
								(v45, v46) = (v42, v41);
								break 'b12;
							}
						}
						v47 = bic_r(v27, v45);
						v51 = bsl_r(v47, add_r(v17, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))), v17);
						(v16, v17, v18, v19) = (v47, v51, v46, v45);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = bic_r(v1, v19);
		return bsl_r(v22, splat(4294967295u32 as u32), v18);
	}
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80816d4a2262e308(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v17 = (l64(a0)[first(&v0) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = add64(a0, splat64(184u64 as u64));
				v24 = lda_u64(v23, v0);
				v25 = mul_r(splat(8u32 as u32), a2);
				v31 = lda_u32_o(add64(v24, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v25, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u64(v23, v34);
					v47 = lda_u32_o(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v25, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v34);
					(v50, v51) = (v34, v47);
					break 'b6;
				} else {
					(v50, v51) = (v6, splat(v13 as u32));
					break 'b6;
				}
			}
			v52 = bic_r(v0, v50);
			v53 = any(&v52);
			if v53 {
				'b11: {
					v55 = add64(a0, splat64(200u64 as u64));
					v56 = fla((fp as u64).wrapping_add(11264), 56);
					cpy(at((fp as u64).wrapping_add(11264), iota(0), 56), l64(v55), &v52, 56);
					v58 = fla((fp as u64).wrapping_add(11304), 56);
					v59 = ld_u32(((fp as u64).wrapping_add(11304)) as *const u8, iota(0), 56);
					v60 = cle_r(v59, splat(1u32 as u32));
					v61 = v60;
					v62 = bic_r(v52, v61);
					v63 = fla((fp as u64).wrapping_add(11308), 56);
					v64 = ld_u32(((fp as u64).wrapping_add(11308)) as *const u8, iota(0), 56);
					v68 = ceq_r(orr_r(v60, ceq_r(v64, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v69 = and_r(v52, v68);
					v70 = any(&v69);
					if v70 {
						v73 = lda_u64(v23, v69);
						v79 = lda_u32_o(add64(v73, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v25, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v69);
						v80 = bsl_r(v69, v79, v51);
						v81 = orr_r(v50, v69);
						(v84, v85) = (v81, v80);
						break 'b11;
					} else {
						(v84, v85) = (v50, v51);
						break 'b11;
					}
				}
				v86 = bic_r(v52, v84);
				v87 = any(&v86);
				if v87 {
					v89 = lda_u64(v23, v86);
					v90 = ib8830f670945515d(cx, fp.wrapping_add(11264), v86, v89, a2, a3, a4);
					v91 = bsl_r(v86, v90, v85);
					v39 = v91;
					break 'b5;
				} else {
					v39 = v85;
					break 'b5;
				}
			} else {
				v39 = v51;
				break 'b5;
			}
		} else {
			v37 = i6ecc327aca2e85f6(cx, fp.wrapping_add(0), v0, v17, a1, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wv_xhash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8088c56e4dc0e835(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v66: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v68: R<1>;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: u64;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: u64;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: u64;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: u64;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v70: R<1>;
	let mut v116: u64;
	let mut v117: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v135: R<1>;
	let mut v140: R<1>;
	let mut v142: u32;
	'b4: {
		v1 = k;
		v21 = (l64(a0)[first(&v1) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = (l64(a1)[first(&v1) & 15] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a2)[first(&v1) & 15] as u64);
		v32 = eq64(a2, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v1) & 15] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a4)[first(&v1) & 15] as u64);
		v42 = eq64(a4, splat64(v40 as u64));
		v43 = bic_r(v1, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a5)[first(&v1) & 15] as u64);
		v47 = eq64(a5, splat64(v45 as u64));
		v48 = bic_r(v1, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a6)[first(&v1) & 15] as u64);
		v52 = eq64(a6, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			v57 = eor_r(splat(2654435769u32 as u32), a10);
			(v63, v64, v65) = (v1, 0u32, v57);
			'l3: loop {
				'b9: {
					v66 = any(&v63);
					if v66 {
						v73 = clt_r(splat(v64 as u32), a9);
						v74 = and_r(v63, v73);
						v75 = any(&v74);
						if v75 {
							'b12: {
								v78 = fla((fp as u64).wrapping_add(20736), 296);
								v79 = (l64(a0)[first(&v74) & 15] as u64);
								v81 = eq64(a0, splat64(v79 as u64));
								v82 = bic_r(v74, v81);
								v83 = (l64(a1)[first(&v74) & 15] as u64);
								v85 = eq64(a1, splat64(v83 as u64));
								v86 = bic_r(v74, v85);
								v87 = orr_r(v82, v86);
								v88 = (l64(a2)[first(&v74) & 15] as u64);
								v90 = eq64(a2, splat64(v88 as u64));
								v91 = bic_r(v74, v90);
								v92 = orr_r(v87, v91);
								v93 = (l64(a3)[first(&v74) & 15] as u64);
								v95 = eq64(a3, splat64(v93 as u64));
								v96 = bic_r(v74, v95);
								v97 = orr_r(v92, v96);
								v98 = (l64(a4)[first(&v74) & 15] as u64);
								v100 = eq64(a4, splat64(v98 as u64));
								v101 = bic_r(v74, v100);
								v102 = orr_r(v97, v101);
								v103 = (l64(a5)[first(&v74) & 15] as u64);
								v105 = eq64(a5, splat64(v103 as u64));
								v106 = bic_r(v74, v105);
								v107 = orr_r(v102, v106);
								v108 = (l64(a6)[first(&v74) & 15] as u64);
								v110 = eq64(a6, splat64(v108 as u64));
								v111 = bic_r(v74, v110);
								v112 = orr_r(v107, v111);
								v113 = any(&v112);
								if v113 {
									v116 = (fp as u64).wrapping_add(20736);
									v117 = (fp as u64).wrapping_add(58368);
									i5f167de1a071cac1(cx, fp.wrapping_add(30720), v74, a0, a1, a2, a3, a4, a5, a6, v116.wrapping_sub(v117));
									break 'b12;
								} else {
									v121 = (fp as u64).wrapping_add(20736);
									v122 = (fp as u64).wrapping_add(58368);
									ie01c505effd3bd5d(cx, fp.wrapping_add(30720), v74, v79, v83, v88, v93, v98, v103, v108, v121.wrapping_sub(v122));
									break 'b12;
								}
							}
							v130 = i58319dbf3d08b281(cx, fp.wrapping_add(30720), v74, v78, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v64))) as u32)));
							v131 = v130;
							v135 = bsl_r(v74, mul_r(eor_r(v65, (lo::<1, 2>(v131))), splat(2246822519u32 as u32)), v65);
							v140 = bsl_r(v74, mul_r(eor_r(v135, (lo::<1, 2>(shr64(v131, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v65);
							if v75 {
								v142 = v64.wrapping_add(1u32);
								(v63, v64, v65) = (v74, v142, v140);
								continue 'l3;
							} else {
								v68 = v140;
								break 'b9;
							}
						} else {
							v68 = v65;
							break 'b9;
						}
					} else {
						v68 = v65;
						break 'b9;
					}
				}
				v70 = eor_r(v68, R([{ let r = 0usize; vshlq_u32(v68.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
				v61 = v70;
				break 'b4;
			}
		} else {
			v59 = ide1f289fd1fb8462(cx, fp.wrapping_add(0), v1, v21, v25, v30, v35, v40, v45, v50, a7, a8, a9, a10);
			v61 = v59;
			break 'b4;
		}
	}
	return v61;
}

/// `choice_const`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i808ca7f89c77564f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: i64, a2: u64) {
	let mut v3: R<1>;
	let mut v18: u64;
	let mut v19: u64;
	v3 = k;
	v18 = (fp as u64).wrapping_add(2560);
	v19 = a2.wrapping_add(v18);
	(((v19.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v19.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v19.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v19.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v19.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(a0);
	(((v19.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(a1);
	(((v19.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v19.wrapping_add(40u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v19.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(1u64);
	(((v19.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80f0a3cdc01b0d2e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v45: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v73: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(47616);
		i1c9e7a3b96f93dcf(cx, fp.wrapping_add(27648), v3, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i69bb0c54529c180e(cx, fp.wrapping_add(27648), v3, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(30720);
		i3f3bdbd4039de31e(cx, fp.wrapping_add(27648), v3, v20, v17, v21.wrapping_sub(v22));
		v26 = (((v21.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = i69bb0c54529c180e(cx, fp.wrapping_add(27648), v3, a0, v27);
		v29 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v45 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
				v38 = (((v29 as u64)) as *const u64).read_unaligned();
				v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v42 = (((v26.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v42 < v40)) {
					v49 = v40;
					break 'b6;
				} else {
					v49 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v50 = (fp as u64).wrapping_add(25600);
				v51 = (fp as u64).wrapping_add(37376);
				icdfed237f59a7203(cx, fp.wrapping_add(27648), v3, v12, v50.wrapping_sub(v51));
				v54 = (((v50 as u64)) as *const u32).read_unaligned();
				v55 = (fp as u64).wrapping_add(26368);
				icdfed237f59a7203(cx, fp.wrapping_add(27648), v3, v12, v55.wrapping_sub(v51));
				v59 = (((v55.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v60 = v54.wrapping_add(v59);
				core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
				v62 = (((v29 as u64)) as *const u64).read_unaligned();
				v64 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v65 = v60.wrapping_mul(v64);
				v67 = (((v26.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v67 < v65)) {
					v72 = v65;
					break 'b9;
				} else {
					v72 = 0u32;
					break 'b9;
				}
			}
			v73 = v49.wrapping_add(v72);
			v45 = v73;
			break 'b3;
		}
	}
	return v45;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80f29845db4cf4ac(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v19: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v46: u32;
	let mut v37: u64;
	let mut v38: u32;
	let mut v43: u32;
	let mut v49: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u32;
	'b6: {
		'b5: {
			v1 = k;
			v19 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v24 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v25 = (v24 as u64);
			if ((v25 != 0u64)) {
				v28 = (v19 as u64);
				if ((v28.wrapping_add(((a3 as u64))).wrapping_add(1u64) > v25)) {
					v46 = 0u32;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		v37 = i75facd77699aae80(cx, fp.wrapping_add(2560), v1, a0, v19, a3, 1u32);
		v38 = (v37 as u32);
		v43 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v38 < v43)) {
			v46 = v38;
			break 'b6;
		} else {
			v49 = v38.wrapping_sub(v43);
			v54 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v56 = v43.wrapping_add(v49.wrapping_mul(v54));
			v57 = ic2c7954034a1444b(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32, a3);
			v58 = v56.wrapping_add(v57);
			v46 = v58;
			break 'b6;
		}
	}
	return v46;
}

/// `wave_join_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810b72806b9176e9(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v58: u32;
	let mut v60: u64;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v74: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v128: R<1>;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: R<1>;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v229: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v270: R<1>;
	let mut v273: u32;
	let mut v274: u64;
	let mut v275: u64;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v315: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v318: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u64;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v346: R<1>;
	v14 = k;
	v58 = 0u32;
	v60 = 0u64;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(44032);
	i9698089b3dd3cd53(cx, fp.wrapping_add(27136), v14, v67.wrapping_sub(v68));
	v71 = fla((fp as u64).wrapping_add(7936), 176);
	v72 = (l64(v71)[first(&v14) & 15] as u64);
	core::ptr::copy((v72 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = iaa5f307f01ec3341(cx, fp.wrapping_add(27136), v14, a27);
	if ((v74 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v78 = id1ba8af78dbc54b1(cx, fp.wrapping_add(27136), v14, v74);
			v82 = a1.wrapping_add((((v74.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v85 = a2.wrapping_add(((v74.wrapping_mul(v65) as u64)));
			v91 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v92 = a4.wrapping_add(v91);
			v93 = a5.wrapping_add(v91);
			v95 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v96 = (v95 != 0u32);
			if v96 {
				v103 = v96;
				break 'b5;
			} else {
				v100 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v101 = (v100 != 0u32);
				v103 = v101;
				break 'b5;
			}
		}
		if v103 {
			return ;
		} else {
			v106 = v82.wrapping_add(24u64);
			v107 = (((v106 as u64)) as *const u32).read_unaligned();
			v108 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v14, v67, v107);
			v110 = (((v82.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v111 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v14, v67, v110);
			v113 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v114 = v85.wrapping_add(8u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v117 = (((v82.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v118 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v14, v67, v117);
			v119 = (fp as u64).wrapping_add(19712);
			v120 = (fp as u64).wrapping_add(30720);
			id0567631421cdd28(cx, fp.wrapping_add(27136), v14, v82, v108, v111, 8u32, v113, v115, v118, v119.wrapping_sub(v120));
			v123 = fla((fp as u64).wrapping_add(19712), 56);
			v124 = (l64(v123)[first(&v14) & 15] as u64);
			core::ptr::copy((v124 as u64) as *const u8, (v119 as u64) as *mut u8, 56);
			v128 = add_r(splat(a27.wrapping_sub(v78).wrapping_mul(16u32) as u32), a28);
			v133 = (((v92.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v135 = cge_r(v128, splat(v133 as u32));
			v136 = and_r(v14, v135);
			v137 = bic_r(v14, v136);
			v138 = any(&v137);
			if v138 {
				v141 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v142 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v137, v67, v141);
				v144 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v145 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v137, v67, v144);
				v147 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v151 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v147 as u32), v128), splat(3u32 as u32))));
				v154 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v137, v151), 1);
				v155 = (((v85 as u64)) as *const u32).read_unaligned();
				v158 = cne_r(R([{ let r = 0usize; vshlq_u32(v154.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(2u32 as u32));
				v159 = and_r(v137, v158);
				v160 = orr_r(v136, v159);
				v161 = bic_r(v137, v160);
				v162 = any(&v161);
				if v162 {
					v165 = v82.wrapping_add(20u64);
					v166 = (((v165 as u64)) as *const u32).read_unaligned();
					v167 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v161, v67, v166);
					v168 = (((v114 as u64)) as *const u32).read_unaligned();
					v169 = i241e3818653ecaa4(cx, fp.wrapping_add(27136), v161, v142, v167, v145, v128, v155, 2u32, v168);
					v171 = ceq_r(v169, splat(4294967295u32 as u32));
					v172 = and_r(v161, v171);
					v173 = orr_r(v160, v172);
					v174 = bic_r(v161, v173);
					v175 = any(&v174);
					if v175 {
						'b16: {
							v178 = i53547815f2e5898b(cx, fp.wrapping_add(27136), v174, v142, v145, v128, v155);
							v179 = v178;
							v180 = and_r(v174, v179);
							v181 = bic_r(v174, v179);
							v182 = any(&v180);
							if v182 {
								v186 = (((v82.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v187 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v180, v67, v186);
								v190 = v187;
								break 'b16;
							} else {
								v190 = v60;
								break 'b16;
							}
						}
						'b19: {
							v191 = any(&v181);
							if v191 {
								v194 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v195 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v181, v67, v194);
								v196 = bsl_w(v181, splat64(v195 as u64), splat64(v190 as u64));
								v199 = v196;
								break 'b19;
							} else {
								v199 = splat64(v190 as u64);
								break 'b19;
							}
						}
						'b22: {
							v200 = and_r(v154, splat(268435455u32 as u32));
							v201 = v82.wrapping_add(8u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v174, v67, v202);
							v204 = v82.wrapping_add(12u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v174, v67, v205);
							v207 = (((v165 as u64)) as *const u32).read_unaligned();
							v208 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v174, v67, v207);
							v209 = (((v106 as u64)) as *const u32).read_unaligned();
							v210 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v174, v67, v209);
							v211 = ia31666d63ecae656(cx, fp.wrapping_add(27136), v174, v67, v142, v203, v206, v208, v210, v119, v145, v128, v169, 2u32);
							if v182 {
								v213 = (((v201 as u64)) as *const u32).read_unaligned();
								v214 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v180, v67, v213);
								v215 = (((v204 as u64)) as *const u32).read_unaligned();
								v216 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v180, v67, v215);
								v217 = (((v165 as u64)) as *const u32).read_unaligned();
								v218 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v180, v67, v217);
								v219 = (((v106 as u64)) as *const u32).read_unaligned();
								v220 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v180, v67, v219);
								v222 = (((v82.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v223 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v180, v67, v222);
								v224 = i175e964662dca20d(cx, fp.wrapping_add(27136), v180, v67, v142, v214, v216, v218, v220, v119, v145, v128, v169, 2u32, v223, v200);
								v227 = v224;
								break 'b22;
							} else {
								v227 = splat(v58 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v191 {
								v229 = (((v201 as u64)) as *const u32).read_unaligned();
								v230 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v181, v67, v229);
								v231 = (((v204 as u64)) as *const u32).read_unaligned();
								v232 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v181, v67, v231);
								v233 = (((v165 as u64)) as *const u32).read_unaligned();
								v234 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v181, v67, v233);
								v235 = (((v106 as u64)) as *const u32).read_unaligned();
								v236 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v181, v67, v235);
								v238 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v239 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v181, v67, v238);
								v240 = i175e964662dca20d(cx, fp.wrapping_add(27136), v181, v67, v142, v230, v232, v234, v236, v119, v145, v128, v169, 2u32, v239, v200);
								v241 = bsl_r(v181, v240, v227);
								v244 = v241;
								break 'b25;
							} else {
								v244 = v227;
								break 'b25;
							}
						}
						v245 = add_r(v200, v244);
						(v247, v248) = (v174, v245);
						'l26: loop {
							'b31: {
								v249 = any(&v247);
								if v249 {
									v260 = clt_r(v248, add_r(v200, v211));
									v261 = and_r(v247, v260);
									v262 = any(&v261);
									if v262 {
										i8a36ace90b55a563(cx, fp.wrapping_add(27136), v261, v199, v248);
										v266 = bic_r(v261, v173);
										v267 = any(&v266);
										if v267 {
											v270 = add_r(v248, splat(1u32 as u32));
											(v247, v248) = (v266, v270);
											continue 'l26;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							'b38: {
								v251 = ceq_r(v178, R([vdupq_n_u32(0); 1]));
								v253 = and_r(v251, cne_r(v244, splat(0u32 as u32)));
								v254 = v253;
								v255 = and_r(v174, v254);
								v256 = any(&v255);
								if v256 {
									v273 = (((v106 as u64)) as *const u32).read_unaligned();
									v274 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v255, v67, v273);
									v275 = v274.wrapping_add(328u64);
									v276 = { let mut b = bits(&v255); let mut o = [0; 16]; if b != 0 { let a = [(v275 as u64); 16]; let xs = words1(v244);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v279 = clt_r(add_r(v276, v244), v276);
									v280 = and_r(v255, v279);
									v281 = any(&v280);
									if v281 {
										{ let b = bits(&v280); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v275.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b38;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
							'b41: {
								if v256 {
									v289 = i4fd4002c3a6f25dc(cx, fp.wrapping_add(27136), v255, v142, v169);
									v290 = bsl_r(v255, v289, v253);
									v293 = v290;
									break 'b41;
								} else {
									v293 = v253;
									break 'b41;
								}
							}
							'b46: {
								v294 = v293;
								v295 = and_r(v174, v294);
								v296 = any(&v295);
								if v296 {
									v298 = (((v106 as u64)) as *const u32).read_unaligned();
									v299 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v295, v67, v298);
									v300 = v299.wrapping_add(376u64);
									v301 = { let mut b = bits(&v295); let mut o = [0; 16]; if b != 0 { let a = [(v300 as u64); 16]; let xs = words1(v244);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v304 = clt_r(add_r(v301, v244), v301);
									v305 = and_r(v295, v304);
									v306 = any(&v305);
									if v306 {
										{ let b = bits(&v305); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v300.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b46;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							}
							'b49: {
								v309 = v251;
								v310 = and_r(v174, v309);
								v311 = bic_r(v174, v309);
								v312 = any(&v310);
								if v312 {
									v318 = (((v201 as u64)) as *const u32).read_unaligned();
									v319 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v310, v67, v318);
									v320 = (((v204 as u64)) as *const u32).read_unaligned();
									v321 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v310, v67, v320);
									v322 = (((v165 as u64)) as *const u32).read_unaligned();
									v323 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v310, v67, v322);
									v324 = i84f1fe298cb8d80b(cx, fp.wrapping_add(27136), v310, v67, v142, v319, v321, v323, v119, v145, v128, v169);
									v327 = v324;
									break 'b49;
								} else {
									v327 = splat(v58 as u32);
									break 'b49;
								}
							}
							v328 = bsl_r(v311, splat(0u32 as u32), v327);
							v330 = cne_r(v328, splat(0u32 as u32));
							v331 = and_r(v174, v330);
							v332 = any(&v331);
							if v332 {
								v334 = (((v106 as u64)) as *const u32).read_unaligned();
								v335 = i69bb0c54529c180e(cx, fp.wrapping_add(27136), v331, v67, v334);
								v336 = v335.wrapping_add(336u64);
								v337 = { let mut b = bits(&v331); let mut o = [0; 16]; if b != 0 { let a = [(v336 as u64); 16]; let xs = words1(v328);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v340 = clt_r(add_r(v337, v328), v337);
								v341 = and_r(v331, v340);
								v342 = any(&v341);
								if v342 {
									{ let b = bits(&v341); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v336.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
									return ;
								} else {
									return ;
								}
							} else {
								return ;
							}
						}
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
}

/// `merge_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8113a6b1b154b6e2(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	ie83a877df7d97106(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8121e14c9dd2c269(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v38: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v39: u32;
	let mut v61: R<1>;
	'b3: {
		v0 = k;
		v10 = and_r(a1, splat(15));
		v11 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-4)) }]);
		v12 = a2.checked_div(16u32).unwrap_or(0);
		if ((v12 <= 1u32)) {
			v15 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v23 = v15;
			break 'b3;
		} else {
			'b6: {
				v17 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v19 = ceq_r(v10, splat(0u32 as u32));
				v20 = and_r(v0, v19);
				v21 = any(&v20);
				if v21 {
					{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(v17 as u32), v11, v20); for r in 0..1 { scatter_u32((0u64.wrapping_add((a3 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v33, v34, v35) = (v0, v10, splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v36 = any(&v33);
					if v36 {
						v43 = clt_r(v34, splat(v12 as u32));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v50 = add64(splat64(a3 as u64), mul64(cat_w(v34, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v51 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v44.0[r]) }]);
							v53 = clt_r(v51, v35);
							v54 = and_r(v44, v53);
							v55 = bic_r(v44, v53);
							v56 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v54.0[r]) }]);
							v58 = bsl_r(v44, bsl_r(v55, v35, v56), v35);
							if v45 {
								v61 = add_r(v34, splat(16u32 as u32));
								(v33, v34, v35) = (v44, v61, v58);
								continue 'l7;
							} else {
								v38 = v58;
								break 'b12;
							}
						} else {
							v38 = v35;
							break 'b12;
						}
					} else {
						v38 = v35;
						break 'b12;
					}
				}
				v39 = { let v = words1(v38); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v23 = v39;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81363ebb57e2fcf2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = iac62bb4eb6118f01(cx, fp.wrapping_add(8704), v3, a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = iac62bb4eb6118f01(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i813ac22a88cb1bcb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = a4.wrapping_mul(v16);
		v18 = iaab599d40b2e8248(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32);
		v19 = v17.wrapping_add(v18);
		if ((a3 == 0u32)) {
			v32 = v19;
			break 'b3;
		} else {
			'b6: {
				v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v29 = v27.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v29 < 1024u32)) {
					v36 = v29;
					break 'b6;
				} else {
					v36 = 1024u32;
					break 'b6;
				}
			}
			v37 = iaab599d40b2e8248(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3);
			v39 = v19.wrapping_add(v36.wrapping_mul(v37));
			v32 = v39;
			break 'b3;
		}
	}
	return v32;
}

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i813dd80822ba0e4f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u32, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u64) {
	let mut v0: R<1>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	v0 = k;
	v26 = fla((fp as u64).wrapping_add(9728), 296);
	cpy(at((fp as u64).wrapping_add(9728), iota(0), 296), l64(a0), &v0, 176);
	v28 = add64(v26, splat64(200u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 296), l64(a4), &v0, 56);
	v30 = fla((fp as u64).wrapping_add(19456), 296);
	v31 = add64(splat64(a11 as u64), v30);
	v32 = add64(v31, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(0u64), iota(0), 296), at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 296), &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(200u64), iota(0), 296), at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 296), &v0, 56);
	stj_u64(v0, a1, |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a5 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(256u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a6 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(260u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a7 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a8 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(268u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a9 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a10 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(276u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	return ;
}

/// `probe_open_within`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i814d328c651b6159(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v9: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v142: bool;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v279: bool;
	let mut v171: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v292: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v307: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v319: u32;
	let mut v320: R<1>;
	let mut v199: bool;
	let mut v321: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v323: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v201: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v339: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: R<2>;
	let mut v348: u64;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v229: bool;
	let mut v358: u32;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v378: bool;
	let mut v495: u32;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v385: R<1>;
	let mut v386: R<2>;
	let mut v387: R<1>;
	let mut v390: R<2>;
	let mut v393: R<1>;
	let mut v401: R<2>;
	let mut v405: R<1>;
	let mut v409: R<2>;
	let mut v410: R<1>;
	let mut v411: R<2>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v430: R<1>;
	let mut v432: R<2>;
	let mut v434: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v471: R<1>;
	let mut v473: R<2>;
	let mut v475: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	'b5: {
		v9 = k;
		v36 = (l64(a0)[first(&v9) & 15] as u64);
		v38 = eq64(a0, splat64(v36 as u64));
		v39 = bic_r(v9, v38);
		v40 = (l64(a1)[first(&v9) & 15] as u64);
		v42 = eq64(a1, splat64(v40 as u64));
		v43 = bic_r(v9, v42);
		v44 = orr_r(v39, v43);
		v45 = any(&v44);
		if v45 {
			v47 = add64(a0, splat64(360u64 as u64));
			v48 = lda_u32(v47, v9);
			v50 = ceq_r(v48, splat(4294967295u32 as u32));
			v51 = and_r(v9, v50);
			v52 = bic_r(v9, v51);
			v53 = any(&v52);
			if v53 {
				v60 = lda_u32(add64(a0, splat64(304u64 as u64)), v52);
				(v63, v64) = (v52, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v65 = any(&v63);
						if v65 {
							'b12: {
								v89 = clt_r(v64, v60);
								v90 = v89;
								v91 = and_r(v63, v90);
								v93 = lda_u32(add64(a1, splat64(56u64 as u64)), v91);
								v95 = and_r(v89, clt_r(v64, v93));
								v96 = v95;
								v97 = and_r(v63, v96);
								v98 = any(&v97);
								if v98 {
									v102 = lda_u64(add64(a1, splat64(24u64 as u64)), v97);
									v105 = lda_u8(add64(v102, cat_w(v64, R([vdupq_n_u32(0); 1]))), v97);
									v106 = v105;
									v108 = lda_u64(add64(a0, splat64(280u64 as u64)), v97);
									v115 = bsl_r(v97, ceq_r(v106, and_r((lo::<1, 2>(shrv64(v108, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v64), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v95);
									v118 = v115;
									break 'b12;
								} else {
									v118 = v95;
									break 'b12;
								}
							}
							v119 = v118;
							v120 = and_r(v63, v119);
							v121 = any(&v120);
							if v121 {
								v124 = bsl_r(v120, add_r(v64, splat(1u32 as u32)), v64);
								v125 = bic_r(v120, v51);
								(v63, v64) = (v125, v124);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v67 = ceq_r(v64, v60);
						v68 = v67;
						v69 = and_r(v52, v68);
						v71 = lda_u32(add64(a1, splat64(56u64 as u64)), v69);
						v73 = and_r(v67, clt_r(v60, v71));
						v74 = v73;
						v75 = and_r(v52, v74);
						v77 = lda_u64(add64(a1, splat64(24u64 as u64)), v75);
						v80 = lda_u8_o(add64(v77, cat_w(v60, R([vdupq_n_u32(0); 1]))), v75);
						v81 = v80;
						v82 = lda_u32(v47, v75);
						v85 = and_r(v73, ceq_r(v81, v82));
						v86 = and_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v129 = lda_u32(add64(a1, splat64(44u64 as u64)), v86);
							v130 = add64(a1, splat64(48u64 as u64));
							v131 = lda_u32(v130, v86);
							(v139, v140, v141) = (v86, v129, v131);
							'l17: loop {
								'b25: {
									v142 = any(&v139);
									if v142 {
										v149 = clt_r(v140, v141);
										v150 = and_r(v139, v149);
										v151 = any(&v150);
										if v151 {
											v156 = add_r(v140, R([{ let r = 0usize; vshlq_u32(sub_r(v141, v140).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
											v157 = id1504c1435e8ce25(cx, fp.wrapping_add(6144), v150, a0, a1, v156, v60);
											v159 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v157.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v160 = and_r(v150, v159);
											v161 = bic_r(v150, v159);
											v163 = bsl_r(v160, add_r(v156, splat(1u32 as u32)), v140);
											v164 = bsl_r(v161, v156, v141);
											v165 = bic_r(v150, v51);
											(v139, v140, v141) = (v165, v163, v164);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v144 = bic_r(v86, v51);
								v145 = lda_u32(v130, v144);
								v146 = bsl_r(v144, v145, v141);
								(v168, v169, v170) = (v144, v140, v146);
								'l27: loop {
									'b37: {
										v171 = any(&v168);
										if v171 {
											v177 = clt_r(v169, v170);
											v178 = and_r(v168, v177);
											v179 = any(&v178);
											if v179 {
												v184 = add_r(v169, R([{ let r = 0usize; vshlq_u32(sub_r(v170, v169).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
												v185 = id1504c1435e8ce25(cx, fp.wrapping_add(6144), v178, a0, a1, v184, v60);
												v187 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v185.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v188 = and_r(v178, v187);
												v189 = bic_r(v178, v187);
												v191 = bsl_r(v188, add_r(v184, splat(1u32 as u32)), v169);
												v192 = bsl_r(v189, v184, v170);
												v193 = bic_r(v178, v51);
												(v168, v169, v170) = (v193, v191, v192);
												continue 'l27;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									}
									v173 = bsl_r(v144, v140, v169);
									v174 = bsl_r(v144, v169, v170);
									(v196, v197, v198) = (v144, v173, v174);
									'l40: loop {
										'b48: {
											v199 = any(&v196);
											if v199 {
												v204 = clt_r(v197, v198);
												v205 = and_r(v196, v204);
												v206 = any(&v205);
												if v206 {
													v211 = add_r(v197, R([{ let r = 0usize; vshlq_u32(sub_r(v198, v197).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
													v212 = lda_u32(v47, v205);
													v213 = i005962bb8fe9c4a7(cx, fp.wrapping_add(6144), v205, a1, v211, v212);
													v215 = lda_u64(add64(a0, splat64(368u64 as u64)), v205);
													v217 = lt64s(v213, v215);
													v218 = and_r(v205, v217);
													v219 = bic_r(v205, v217);
													v221 = bsl_r(v218, add_r(v211, splat(1u32 as u32)), v197);
													v222 = bsl_r(v219, v211, v198);
													v223 = bic_r(v205, v51);
													(v196, v197, v198) = (v223, v221, v222);
													continue 'l40;
												} else {
													break 'b48;
												}
											} else {
												break 'b48;
											}
										}
										v201 = bsl_r(v144, v169, v198);
										(v226, v227, v228) = (v144, v197, v201);
										'l52: loop {
											'b64: {
												v229 = any(&v226);
												if v229 {
													v243 = clt_r(v227, v228);
													v244 = and_r(v226, v243);
													v245 = any(&v244);
													if v245 {
														v250 = add_r(v227, R([{ let r = 0usize; vshlq_u32(sub_r(v228, v227).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
														v251 = lda_u32(v47, v244);
														v252 = i005962bb8fe9c4a7(cx, fp.wrapping_add(6144), v244, a1, v250, v251);
														v254 = lda_u64(add64(a0, splat64(376u64 as u64)), v244);
														v256 = ge64s(v254, v252);
														v257 = and_r(v244, v256);
														v258 = bic_r(v244, v256);
														v260 = bsl_r(v257, add_r(v250, splat(1u32 as u32)), v227);
														v261 = bsl_r(v258, v250, v228);
														v262 = bic_r(v244, v51);
														(v226, v227, v228) = (v262, v260, v261);
														continue 'l52;
													} else {
														break 'b64;
													}
												} else {
													break 'b64;
												}
											}
											sta_u32(add64(a0, splat64(320u64 as u64)), v144, splat(0u32 as u32));
											sta_u32(add64(a0, splat64(336u64 as u64)), v144, v60);
											sta_u32(add64(a0, splat64(328u64 as u64)), v144, v197);
											sta_u32(add64(a0, splat64(332u64 as u64)), v144, v227);
											v239 = bsl_r(v144, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
											v240 = orr_r(v51, v144);
											(v134, v135) = (v240, v239);
											break 'b18;
										}
									}
								}
							}
						} else {
							(v134, v135) = (v51, splat(if false { u32::MAX } else { 0 }));
							break 'b18;
						}
					}
					v136 = bic_r(v52, v134);
					v137 = any(&v136);
					if v137 {
						v266 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v136), R([vdupq_n_u32(0); 1]));
						v267 = v266;
						v268 = bic_r(v136, v267);
						v269 = lda_u64(a1, v268);
						v271 = lda_u32_o(add64(v269, splat64(36u64 as u64)), v268);
						v272 = bsl_r(v268, v271, splat(0u32 as u32));
						(v275, v276, v277, v278) = (v136, 0u32, v134, v135);
						'l26: loop {
							'b34: {
								v279 = any(&v275);
								if v279 {
									v287 = clt_r(splat(v276 as u32), v272);
									v288 = and_r(v275, v287);
									v289 = any(&v288);
									if v289 {
										'b41: {
											v292 = ib52a70e6908baee3(cx, fp.wrapping_add(6144), v288, a1, v276);
											v294 = lda_u32(add64(v292, splat64(4u64 as u64)), v288);
											v295 = ceq_r(v294, splat(2u32 as u32));
											v296 = v295;
											v297 = and_r(v288, v296);
											v299 = lda_u32(add64(v292, splat64(0u64 as u64)), v297);
											v301 = and_r(v295, cgt_r(v299, v60));
											v302 = v301;
											v303 = and_r(v288, v302);
											v304 = any(&v303);
											if v304 {
												v307 = add64(v292, splat64(8u64 as u64));
												v311 = lda_u16(add64(v307, cat_w(mul_r(splat(2u32 as u32), v60), R([vdupq_n_u32(0); 1]))), v303);
												v312 = v311;
												v313 = lda_u32(v47, v303);
												v315 = bsl_r(v303, ceq_r(v312, v313), v301);
												(v318, v319, v320) = (v288, 0u32, v315);
												break 'b41;
											} else {
												(v318, v319, v320) = (v288, 0u32, v301);
												break 'b41;
											}
										}
										'l41: loop {
											'b51: {
												v321 = any(&v318);
												if v321 {
													v334 = and_r(clt_r(splat(v319 as u32), v60), v320);
													v335 = and_r(v318, v334);
													v336 = any(&v335);
													if v336 {
														v339 = add64(v292, splat64(8u64 as u64));
														v343 = lda_u16(add64(v339, splat64(((2u32.wrapping_mul(v319) as u64)) as u64)), v335);
														v344 = v343;
														v346 = lda_u64(add64(a0, splat64(280u64 as u64)), v335);
														v348 = (4u32.wrapping_mul(v319) as u64);
														v353 = bsl_r(v335, ceq_r(v344, and_r((lo::<1, 2>(shr64(v346, (v348 as u32) % 64))), splat(15u32 as u32))), v320);
														v354 = bic_r(v335, v277);
														v355 = any(&v354);
														if v355 {
															v358 = v319.wrapping_add(1u32);
															(v318, v319, v320) = (v354, v358, v353);
															continue 'l41;
														} else {
															v323 = v353;
															break 'b51;
														}
													} else {
														v323 = v320;
														break 'b51;
													}
												} else {
													v323 = v320;
													break 'b51;
												}
											}
											'b61: {
												v324 = bic_r(v288, v277);
												v326 = ceq_r(v323, R([vdupq_n_u32(0); 1]));
												v327 = and_r(v324, v326);
												v328 = bic_r(v324, v327);
												v329 = bic_r(v328, v277);
												v330 = any(&v329);
												if v330 {
													'b65: {
														sta_u32(add64(a0, splat64(320u64 as u64)), v329, splat(4u32 as u32));
														v364 = cne_r(v60, splat(0u32 as u32));
														v365 = and_r(v329, v364);
														v366 = bic_r(v329, v364);
														v367 = any(&v365);
														if v367 {
															ia718af72ff78e6e5(cx, fp.wrapping_add(6144), v365, a0, v292);
															break 'b65;
														} else {
															break 'b65;
														}
													}
													'b70: {
														v378 = any(&v366);
														if v378 {
															v380 = lda_u64(a1, v366);
															v381 = v292;
															v383 = sub64(v381, v380);
															v385 = lo::<1, 2>(({ let w0 = l64(v383); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
															v386 = add64(a0, splat64(340u64 as u64));
															v387 = add_r(v385, splat(40u32 as u32));
															v390 = cat_w(and_r(v387, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
															v393 = lda_u32(add64(v380, cat_w(v387, R([vdupq_n_u32(0); 1]))), v366);
															sta_u32(v386, v366, (lo::<1, 2>(add64(v390, mul64(sx64(v393), splat64((4i64 as i64) as u64))))));
															sta_u32(add64(a0, splat64(328u64 as u64)), v366, splat(0u32 as u32));
															v401 = add64(a0, splat64(332u64 as u64));
															v405 = lda_u32(add64(v380, cat_w(add_r(v387, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v366);
															sta_u32(v401, v366, v405);
															break 'b70;
														} else {
															break 'b70;
														}
													}
													v409 = add64(a0, splat64(328u64 as u64));
													v410 = lda_u32(v409, v329);
													v411 = add64(a0, splat64(332u64 as u64));
													v412 = lda_u32(v411, v329);
													v413 = lda_u32(v411, v329);
													(v415, v416, v417) = (v329, v410, v412);
													'l71: loop {
														'b76: {
															v418 = any(&v415);
															if v418 {
																v423 = clt_r(v416, v417);
																v424 = and_r(v415, v423);
																v425 = any(&v424);
																if v425 {
																	v430 = add_r(v416, R([{ let r = 0usize; vshlq_u32(sub_r(v417, v416).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
																	v432 = lda_u64(add64(a0, splat64(184u64 as u64)), v424);
																	v434 = lda_u32(add64(a0, splat64(340u64 as u64)), v424);
																	v439 = lda_u32(add64(v432, cat_w(add_r(v434, mul_r(splat(4u32 as u32), v430)), R([vdupq_n_u32(0); 1]))), v424);
																	v440 = lda_u32(v47, v424);
																	v441 = i005962bb8fe9c4a7(cx, fp.wrapping_add(6144), v424, a1, v439, v440);
																	v443 = lda_u64(add64(a0, splat64(368u64 as u64)), v424);
																	v445 = lt64s(v441, v443);
																	v446 = and_r(v424, v445);
																	v447 = bic_r(v424, v445);
																	v449 = bsl_r(v446, add_r(v430, splat(1u32 as u32)), v416);
																	v450 = bsl_r(v447, v430, v417);
																	v451 = bic_r(v424, v277);
																	(v415, v416, v417) = (v451, v449, v450);
																	continue 'l71;
																} else {
																	break 'b76;
																}
															} else {
																break 'b76;
															}
														}
														sta_u32(v409, v329, v416);
														(v454, v455, v456) = (v329, v416, v413);
														'l77: loop {
															'b82: {
																v457 = any(&v454);
																if v457 {
																	v464 = clt_r(v455, v456);
																	v465 = and_r(v454, v464);
																	v466 = any(&v465);
																	if v466 {
																		v471 = add_r(v455, R([{ let r = 0usize; vshlq_u32(sub_r(v456, v455).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
																		v473 = lda_u64(add64(a0, splat64(184u64 as u64)), v465);
																		v475 = lda_u32(add64(a0, splat64(340u64 as u64)), v465);
																		v480 = lda_u32(add64(v473, cat_w(add_r(v475, mul_r(splat(4u32 as u32), v471)), R([vdupq_n_u32(0); 1]))), v465);
																		v481 = lda_u32(v47, v465);
																		v482 = i005962bb8fe9c4a7(cx, fp.wrapping_add(6144), v465, a1, v480, v481);
																		v484 = lda_u64(add64(a0, splat64(376u64 as u64)), v465);
																		v486 = ge64s(v484, v482);
																		v487 = and_r(v465, v486);
																		v488 = bic_r(v465, v486);
																		v490 = bsl_r(v487, add_r(v471, splat(1u32 as u32)), v455);
																		v491 = bsl_r(v488, v471, v456);
																		v492 = bic_r(v465, v277);
																		(v454, v455, v456) = (v492, v490, v491);
																		continue 'l77;
																	} else {
																		break 'b82;
																	}
																} else {
																	break 'b82;
																}
															}
															sta_u32(v411, v329, v455);
															v460 = bsl_r(v329, splat(if true { u32::MAX } else { 0 }), v278);
															v461 = orr_r(v277, v329);
															(v370, v371) = (v461, v460);
															break 'b61;
														}
													}
												} else {
													(v370, v371) = (v277, v278);
													break 'b61;
												}
											}
											v372 = bic_r(v288, v370);
											v373 = any(&v372);
											if v373 {
												v495 = v276.wrapping_add(1u32);
												(v275, v276, v277, v278) = (v372, v495, v370, v371);
												continue 'l26;
											} else {
												(v281, v282) = (v370, v371);
												break 'b34;
											}
										}
									} else {
										(v281, v282) = (v277, v278);
										break 'b34;
									}
								} else {
									(v281, v282) = (v277, v278);
									break 'b34;
								}
							}
							v283 = bic_r(v136, v281);
							v284 = bsl_r(v283, splat(if false { u32::MAX } else { 0 }), v282);
							v57 = v284;
							break 'b5;
						}
					} else {
						v57 = v135;
						break 'b5;
					}
				}
			} else {
				v57 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v55 = ib2b443d13e109fed(cx, fp.wrapping_add(0), v9, v36, v40);
			v57 = splat(if v55 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v57;
}

