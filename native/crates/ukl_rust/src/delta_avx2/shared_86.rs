//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `docs_of_docs_of_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc5451e9d7114290(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(27648), v14, v72.wrapping_sub(v73));
	v76 = fla((fp as u64).wrapping_add(8704), 176);
	v77 = (l64(v76)[first(&v14) & 7] as u64);
	core::ptr::copy((v77 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	v79 = i1589d6829c219f01(cx, fp.wrapping_add(27648), v14, a29);
	if ((v79 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v83 = i31c96e1c255d59d3(cx, fp.wrapping_add(27648), v14, v79);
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
				v129 = (words1(bsl_r(v127, splat(0u32 as u32), splat(1u32 as u32)))[first(&v102) & 7] as u32);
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
				v146 = i3da52405010071fc(cx, fp.wrapping_add(27648), v14, v72, v145);
				v148 = (((v87.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v149 = i3da52405010071fc(cx, fp.wrapping_add(27648), v14, v72, v148);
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
											v231 = i15b604dd42a5bc1a(cx, fp.wrapping_add(36352), v199, v146, v167, v203.wrapping_add(v225));
											{ let v: R<2> = v231; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v435 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v199, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v435 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v435 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v199, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v435 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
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
									v235 = i60e4abae1200018a(cx, fp.wrapping_add(36352), v199, splat64(v205 as u64), splat(v151 as u32), v436, v437);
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
											v257 = i15b604dd42a5bc1a(cx, fp.wrapping_add(36352), v199, v146, v167, v238.wrapping_add(v252));
											{ let v: R<2> = v257; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v439 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v199, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v439 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v439 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v199, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v439 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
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
									v260 = i60e4abae1200018a(cx, fp.wrapping_add(36352), v199, splat64(v205 as u64), splat(v151 as u32), v436, v440);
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
											v283 = i15b604dd42a5bc1a(cx, fp.wrapping_add(36352), v199, v146, v167, v264.wrapping_add(v278));
											{ let v: R<2> = v283; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v442 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v199, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v442 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v442 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v199, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v442 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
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
								v286 = i60e4abae1200018a(cx, fp.wrapping_add(36352), v199, splat64(v205 as u64), splat(v151 as u32), v436, v443);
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
							icabe9f72f5ce9c33(cx, fp.wrapping_add(27648), v14, v212, a30, a31, a27, v213.wrapping_sub(v214));
							v219 = and_r(v197, ceq_r(v209, R([vdupq_n_u32(0); 1])));
							v220 = bic_r(v14, v219);
							v222 = i943a3875a0a760bb(cx, fp.wrapping_add(27648), v14, bsl_r(v220, splat(4294967295u32 as u32), v167), a30, a31, a27);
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
								v307 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(25344)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								v308 = R([{ let r = 0usize; vshlq_u32(v307.0[r], vdupq_n_s32(-3)) }]);
								v311 = v308;
								break 'b55;
							} else {
								v311 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v313 = i8e40625a592b06d0(cx, fp.wrapping_add(27648), v14, bsl_r(v211, splat(0u32 as u32), v311), a30, a31, a27);
							v314 = v165.wrapping_add(v313);
							if v304 {
								v316 = fla((fp as u64).wrapping_add(26112), 8);
								v317 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v319 = mul_r(splat(8u32 as u32), add_r(v166, v317));
								v322 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(0u32 as u32))));
								v324 = add64(splat64(v149 as u64), cat_w(v322, R([vdupq_n_u32(0); 1])));
								v325 = (fp as u64).wrapping_add(21000);
								v326 = (((v325 as u64)) as *const u32).read_unaligned();
								v327 = i15b604dd42a5bc1a(cx, fp.wrapping_add(27648), v303, v146, v167, v326);
								{ let i = words1(v322); stj_u64(v303, v327, |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v332 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(1u32 as u32))));
								v334 = add64(splat64(v149 as u64), cat_w(v332, R([vdupq_n_u32(0); 1])));
								v335 = fla((fp as u64).wrapping_add(24064), 4);
								v336 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24064)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								{ let i = words1(v332); stj_u64(v303, cat_w(v336, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v341 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(2u32 as u32))));
								v343 = add64(splat64(v149 as u64), cat_w(v341, R([vdupq_n_u32(0); 1])));
								v344 = fla((fp as u64).wrapping_add(24576), 4);
								v345 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								{ let i = words1(v341); stj_u64(v303, cat_w(v345, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v350 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(3u32 as u32))));
								v352 = add64(splat64(v149 as u64), cat_w(v350, R([vdupq_n_u32(0); 1])));
								v353 = fla((fp as u64).wrapping_add(25088), 4);
								v354 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(25088)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								{ let i = words1(v350); stj_u64(v303, cat_w(v354, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v359 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(4u32 as u32))));
								v361 = add64(splat64(v149 as u64), cat_w(v359, R([vdupq_n_u32(0); 1])));
								v362 = fla((fp as u64).wrapping_add(24192), 4);
								v363 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24192)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								{ let i = words1(v359); stj_u64(v303, cat_w(v363, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v368 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(5u32 as u32))));
								v370 = add64(splat64(v149 as u64), cat_w(v368, R([vdupq_n_u32(0); 1])));
								v371 = fla((fp as u64).wrapping_add(24320), 4);
								v372 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								{ let i = words1(v368); stj_u64(v303, cat_w(v372, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v377 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(6u32 as u32))));
								v379 = add64(splat64(v149 as u64), cat_w(v377, R([vdupq_n_u32(0); 1])));
								v380 = fla((fp as u64).wrapping_add(24704), 4);
								v381 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24704)).wrapping_add(0) as *const u32).add(8 * r)) }]);
								{ let i = words1(v377); stj_u64(v303, cat_w(v381, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v386 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(7u32 as u32))));
								v388 = add64(splat64(v149 as u64), cat_w(v386, R([vdupq_n_u32(0); 1])));
								v389 = fla((fp as u64).wrapping_add(24832), 4);
								v390 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24832)).wrapping_add(0) as *const u32).add(8 * r)) }]);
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
						v414 = i55d2704a3a1bac32(cx, fp.wrapping_add(27648), v180, v146, v173, v413);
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

/// `plan_order_patterns_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc6672cfc7f5b7da(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v18: R<1>;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	let mut v143: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: R<1>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v134: u32;
	let mut v187: R<1>;
	let mut v168: u32;
	let mut v176: R<1>;
	let mut v177: u32;
	let mut v178: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v184: u32;
	let mut v229: u32;
	let mut v231: u32;
	let mut v232: u32;
	let mut v234: u32;
	let mut v236: u32;
	let mut v196: R<1>;
	let mut v201: bool;
	let mut v263: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v204: u32;
	let mut v209: u32;
	let mut v213: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v239: R<1>;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v220: u32;
	let mut v242: u32;
	let mut v248: u32;
	let mut v254: u32;
	let mut v260: u32;
	let mut v278: u32;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v285: bool;
	let mut v407: u32;
	let mut v289: R<1>;
	let mut v290: u32;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v298: bool;
	let mut v294: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v311: u32;
	let mut v314: u32;
	let mut v399: R<1>;
	let mut v404: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v327: u32;
	let mut v328: u32;
	let mut v330: u32;
	let mut v390: u32;
	let mut v333: R<1>;
	let mut v334: u32;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v348: u64;
	let mut v353: R<2>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<2>;
	let mut v372: u64;
	let mut v377: R<2>;
	let mut v379: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v384: u64;
	let mut v385: u32;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v363: u32;
	v18 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(44032);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(27136), v18, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(7936), 176);
	v71 = (l64(v70)[first(&v18) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = i1589d6829c219f01(cx, fp.wrapping_add(27136), v18, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i31c96e1c255d59d3(cx, fp.wrapping_add(27136), v18, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v87 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v18, v111);
			v113 = bic_r(v18, v112);
			v114 = any(&v113);
			if v114 {
				'b14: {
					v117 = (((v81.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v118 = i3da52405010071fc(cx, fp.wrapping_add(27136), v113, v66, v117);
					v120 = (((v81.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v121 = i3da52405010071fc(cx, fp.wrapping_add(27136), v113, v66, v120);
					v123 = (((v81.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v124 = i3da52405010071fc(cx, fp.wrapping_add(27136), v113, v66, v123);
					i2ec384c055daeea8(cx, fp.wrapping_add(27136), v113, v118, v121);
					v127 = (((v118.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
					v129 = (((v118.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
					if v114 {
						if ((0u32 < v129)) {
							v132 = 0u32;
							'l15: loop {
								v134 = v127.wrapping_add(8u32.wrapping_mul(v132));
								(((v118.wrapping_add(((v134 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								(((v118.wrapping_add(((v134.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v114 {
									v168 = v132.wrapping_add(1u32);
									if v114 {
										if ((v168 < v129)) {
											v132 = v168;
											continue 'l15;
										} else {
											break 'b14;
										}
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					v143 = (fp as u64).wrapping_add(21248);
					(((v143 as u64)) as *mut u64).write_unaligned(v118);
					v145 = (fp as u64).wrapping_add(21256);
					(((v145 as u64)) as *mut u32).write_unaligned(0u32);
					v147 = (fp as u64).wrapping_add(21260);
					(((v147 as u64)) as *mut u32).write_unaligned(0u32);
					v149 = (fp as u64).wrapping_add(21264);
					(((v149 as u64)) as *mut u32).write_unaligned(0u32);
					v151 = (fp as u64).wrapping_add(21268);
					(((v151 as u64)) as *mut u32).write_unaligned(0u32);
					v153 = v118.wrapping_add(508u64);
					v155 = (((v118.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
					v156 = i41f6b3ec44b17fb1(cx, fp.wrapping_add(27136), v113, v118, v155, false, v143);
					(((v153 as u64)) as *mut u32).write_unaligned((words1(v156)[last(&v113)] as u32));
					v158 = v118.wrapping_add(528u64);
					v159 = (((v158 as u64)) as *const u32).read_unaligned();
					v160 = v118.wrapping_add(484u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					if v114 {
						if ((0u32 < v161)) {
							(v176, v177, v178) = (v113, 0u32, splat(v159 as u32));
							'l25: loop {
								'b34: {
									v184 = (((base_on(&v176, (v121.wrapping_add(((336u32.wrapping_add(4488u32.wrapping_mul(v177)).wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v184 == 0u32)) {
										v196 = v178;
										break 'b34;
									} else {
										v201 = any(&v176);
										if v201 {
											v204 = (((v118.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
											v209 = (((v118.wrapping_add(((v204.wrapping_add(4u32.wrapping_mul(v177)) as u64))) as u64)) as *const u32).read_unaligned();
											v213 = (((v118.wrapping_add(((v209.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
											v215 = cgt_r(splat(v213 as u32), v178);
											v216 = and_r(v176, v215);
											v217 = bsl_r(v216, splat(v213 as u32), v178);
											v196 = v217;
											break 'b34;
										} else {
											v196 = v178;
											break 'b34;
										}
									}
								}
								v197 = bic_r(v176, v112);
								v198 = any(&v197);
								if v198 {
									v220 = v177.wrapping_add(1u32);
									if v198 {
										if ((v220 < v161)) {
											(v176, v177, v178) = (v197, v220, v196);
											continue 'l25;
										} else {
											v187 = v196;
											break 'b22;
										}
									} else {
										v187 = v196;
										break 'b22;
									}
								} else {
									v187 = v196;
									break 'b22;
								}
							}
						} else {
							v187 = splat(v159 as u32);
							break 'b22;
						}
					} else {
						v187 = splat(v159 as u32);
						break 'b22;
					}
				}
				v188 = bic_r(v113, v112);
				v189 = any(&v188);
				if v189 {
					'b39: {
						(((v158 as u64)) as *mut u32).write_unaligned((words1(v187)[last(&v188)] as u32));
						v229 = (((v160 as u64)) as *const u32).read_unaligned();
						v231 = 336u32.wrapping_add(4488u32.wrapping_mul(v229));
						v232 = (((v160 as u64)) as *const u32).read_unaligned();
						v234 = v231.wrapping_add(4u32.wrapping_mul(v232));
						v236 = (((v124.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if v189 {
							if ((0u32 < v236)) {
								(v239, v240, v241) = (v188, 0u32, splat(0u32 as u32));
								'l42: loop {
									'b51: {
										v242 = 8u32.wrapping_mul(v240);
										v248 = (((base_on(&v239, (v124.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v254 = (((base_on(&v239, (v124.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(3u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v260 = (((base_on(&v239, (v124.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(2u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v254 != 4294967295u32)) {
											v278 = v254;
											break 'b51;
										} else {
											v278 = v260;
											break 'b51;
										}
									}
									'b54: {
										if ((v248 == 0u32)) {
											v272 = v241;
											break 'b54;
										} else {
											if ((v278 == 4294967295u32)) {
												v272 = v241;
												break 'b54;
											} else {
												v285 = any(&v239);
												if v285 {
													(v289, v290, v291) = (v239, 0u32, splat(if false { u32::MAX } else { 0 }));
													'l63: loop {
														'b70: {
															v292 = any(&v289);
															if v292 {
																'b71: {
																	v298 = (v290 < v129);
																	if v298 {
																		v302 = bsl_r(v289, ceq_r(v291, R([vdupq_n_u32(0); 1])), splat(if v298 { u32::MAX } else { 0 }));
																		v305 = v302;
																		break 'b71;
																	} else {
																		v305 = splat(if v298 { u32::MAX } else { 0 });
																		break 'b71;
																	}
																}
																v306 = v305;
																v307 = and_r(v289, v306);
																v308 = any(&v307);
																if v308 {
																	'b80: {
																		v311 = v127.wrapping_add(8u32.wrapping_mul(v290));
																		v314 = (((v118.wrapping_add(((v311 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v314 != v248)) {
																			v320 = v291;
																			break 'b80;
																		} else {
																			if v308 {
																				'b88: {
																					v327 = (((v118.wrapping_add(((v311.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v328 = v327.wrapping_shr(16u32 as u32);
																					v330 = (v327.wrapping_shr(8u32 as u32) & 255u32);
																					if v308 {
																						(v333, v334, v335, v336) = (v307, 0u32, splat(0u32 as u32), splat64(0u64 as u64));
																						'l87: loop {
																							'b93: {
																								if ((((v328.wrapping_shr(v334 as u32) & 1u32)) != 0u32)) {
																									v348 = (v334 as u64);
																									v353 = bsl_w(v333, orr_r(v336, shlv64(splat64(v348 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v335), R([vdupq_n_u32(0); 1]))), splat(63)))), v336);
																									v355 = bsl_r(v333, add_r(v335, splat(1u32 as u32)), v335);
																									(v358, v359) = (v355, v353);
																									break 'b93;
																								} else {
																									(v358, v359) = (v335, v336);
																									break 'b93;
																								}
																							}
																							v360 = bic_r(v333, v112);
																							v361 = any(&v360);
																							if v361 {
																								v363 = v334.wrapping_add(1u32);
																								if v361 {
																									if ((v363 < 16u32)) {
																										(v333, v334, v335, v336) = (v360, v363, v358, v359);
																										continue 'l87;
																									} else {
																										(v341, v342) = (v358, v359);
																										break 'b88;
																									}
																								} else {
																									(v341, v342) = (v358, v359);
																									break 'b88;
																								}
																							} else {
																								(v341, v342) = (v358, v359);
																								break 'b88;
																							}
																						}
																					} else {
																						(v341, v342) = (splat(0u32 as u32), splat64(0u64 as u64));
																						break 'b88;
																					}
																				}
																				'b94: {
																					v343 = bic_r(v307, v112);
																					if ((v330 != 0u32)) {
																						v372 = (v330.wrapping_sub(1u32) as u64);
																						v377 = bsl_w(v343, orr_r(v342, shlv64(splat64(v372 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v341), R([vdupq_n_u32(0); 1]))), splat(63)))), v342);
																						v379 = bsl_r(v343, add_r(v341, splat(1u32 as u32)), v341);
																						(v382, v383) = (v377, v379);
																						break 'b94;
																					} else {
																						(v382, v383) = (v342, v341);
																						break 'b94;
																					}
																				}
																				v384 = (l64(v382)[first(&v343) & 7] as u64);
																				v385 = (words1(v383)[first(&v343) & 7] as u32);
																				v386 = i8df32e8f32463922(cx, fp.wrapping_add(27136), v343, v66, v278, v384, v385);
																				v388 = bsl_r(v343, ceq_r(v386, R([vdupq_n_u32(0); 1])), v291);
																				v320 = v388;
																				break 'b80;
																			} else {
																				v320 = v291;
																				break 'b80;
																			}
																		}
																	}
																	v321 = bic_r(v307, v112);
																	v322 = any(&v321);
																	if v322 {
																		v390 = v290.wrapping_add(1u32);
																		(v289, v290, v291) = (v321, v390, v320);
																		continue 'l63;
																	} else {
																		v294 = v320;
																		break 'b70;
																	}
																} else {
																	v294 = v291;
																	break 'b70;
																}
															} else {
																v294 = v291;
																break 'b70;
															}
														}
														v295 = bic_r(v239, v112);
														v296 = any(&v295);
														if v296 {
															v393 = v294;
															v394 = and_r(v295, v393);
															v395 = any(&v394);
															if v395 {
																v399 = add_r(splat(v234 as u32), mul_r(splat(4u32 as u32), v241));
																{ let i = words1(v399); stj_u32(v394, splat(v248 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v404 = bsl_r(v394, add_r(v241, splat(1u32 as u32)), v241);
																v272 = v404;
																break 'b54;
															} else {
																v272 = v241;
																break 'b54;
															}
														} else {
															v272 = v241;
															break 'b54;
														}
													}
												} else {
													v272 = v241;
													break 'b54;
												}
											}
										}
									}
									v273 = bic_r(v239, v112);
									v274 = any(&v273);
									if v274 {
										v407 = v240.wrapping_add(1u32);
										if v274 {
											if ((v407 < v236)) {
												(v239, v240, v241) = (v273, v407, v272);
												continue 'l42;
											} else {
												v263 = v272;
												break 'b39;
											}
										} else {
											v263 = v272;
											break 'b39;
										}
									} else {
										v263 = v272;
										break 'b39;
									}
								}
							} else {
								v263 = splat(0u32 as u32);
								break 'b39;
							}
						} else {
							v263 = splat(0u32 as u32);
							break 'b39;
						}
					}
					v264 = bic_r(v188, v112);
					v265 = any(&v264);
					if v265 {
						(((v121.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v263)[last(&v264)] as u32));
						return ;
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

/// `ch_pv_binds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc6d58d67ab09c3c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v12: bool;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v97: u32;
	'b5: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v15 = (l64(a0)[first(&v2) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = (l64(a1)[first(&v2) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v2) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = cne_r(a3, splat(4294967294u32 as u32));
				v32 = v31;
				v33 = and_r(v2, v32);
				v34 = any(&v33);
				if v34 {
					v40 = i3765401ca77e9107(cx, fp.wrapping_add(10752), v33, a0, a1, a2, a3);
					v42 = bsl_r(v33, ceq_r(v40, splat(4294967295u32 as u32)), v31);
					v45 = v42;
					break 'b6;
				} else {
					v45 = v31;
					break 'b6;
				}
			}
			'b9: {
				v46 = v45;
				v47 = and_r(v2, v46);
				v48 = any(&v47);
				if v48 {
					v50 = lda_u64(a2, v47);
					v52 = lda_u64(add64(a2, splat64(8u64 as u64)), v47);
					v53 = ia35b7cceb9595e5f(cx, fp.wrapping_add(10752), v47, a0, a1, v50, v52, a3, a4);
					(v56, v57) = (v47, v53);
					break 'b9;
				} else {
					(v56, v57) = (v8, splat(if v12 { u32::MAX } else { 0 }));
					break 'b9;
				}
			}
			v58 = bic_r(v2, v56);
			v59 = any(&v58);
			if v59 {
				v61 = icd80d6676def6945(cx, fp.wrapping_add(10752), v58, a0, a1, a2, a3);
				(v64, v65, v66, v67) = (v58, 0u32, v57, v56);
				'l12: loop {
					'b17: {
						v68 = any(&v64);
						if v68 {
							v76 = clt_r(splat(v65 as u32), v61);
							v77 = and_r(v64, v76);
							v78 = any(&v77);
							if v78 {
								v81 = fla((fp as u64).wrapping_add(9984), 8);
								v82 = i378cb545533f5d83(cx, fp.wrapping_add(10752), v77, a0, a1, a2, a3, splat(v65 as u32), v81);
								v83 = ceq_r(v82, splat(1u32 as u32));
								v84 = v83;
								v85 = and_r(v77, v84);
								v86 = ld64n((fp as u64).wrapping_add(9984) as u64);
								v89 = and_r(v83, eq64(v86, a4));
								v90 = and_r(v77, v89);
								v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), v66);
								v92 = orr_r(v67, v90);
								v93 = bic_r(v77, v92);
								v94 = any(&v93);
								if v94 {
									v97 = v65.wrapping_add(1u32);
									(v64, v65, v66, v67) = (v93, v97, v91, v92);
									continue 'l12;
								} else {
									(v70, v71) = (v92, v91);
									break 'b17;
								}
							} else {
								(v70, v71) = (v67, v66);
								break 'b17;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b17;
						}
					}
					v72 = bic_r(v58, v70);
					v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v71);
					v38 = v73;
					break 'b5;
				}
			} else {
				v38 = v57;
				break 'b5;
			}
		} else {
			v36 = i5ae91134acf4d8d5(cx, fp.wrapping_add(0), v2, v15, v19, v24, a3, a4);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc99a8fa1ae1663e(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifca807dd15447cd6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: i64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v58: u64;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v28: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = ie0d6af2f688b4a7e(cx, fp.wrapping_add(13824), v13, v16, a1, a2);
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = fla((fp as u64).wrapping_add(7424), 4);
				v58 = (fp as u64).wrapping_add(7424);
				v26 = fla((fp as u64).wrapping_add(7680), 1);
				v27 = (fp as u64).wrapping_add(7936);
				v28 = (fp as u64).wrapping_add(30208);
				ia75a015542f9c898(cx, fp.wrapping_add(13824), v22, a0, a1, v58, v26, v27.wrapping_sub(v28));
				v31 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v32 = v31;
				v33 = and_r(v22, v32);
				v34 = bic_r(v22, v32);
				v35 = any(&v33);
				if v35 {
					v41 = lda_u32(add64(a0, splat64(200u64 as u64)), v33);
					v42 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v43 = i2a8758219f01828e(cx, fp.wrapping_add(13824), v33, a0, v41, v42, a2);
					v46 = v43;
					break 'b9;
				} else {
					v46 = splat64(v7 as u64);
					break 'b9;
				}
			}
			'b12: {
				v47 = any(&v34);
				if v47 {
					v49 = fla((fp as u64).wrapping_add(7936), 80);
					v50 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v51 = iaeac84f1e04a0895(cx, fp.wrapping_add(13824), v34, v49, v50, a2);
					v52 = bsl_w(v34, v51, v46);
					v55 = v52;
					break 'b12;
				} else {
					v55 = v46;
					break 'b12;
				}
			}
			v56 = bsl_w(v22, v55, v21);
			v38 = v56;
			break 'b8;
		} else {
			v38 = v21;
			break 'b8;
		}
	}
	return v38;
}

/// `intern_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcc25c247e6d262f(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(528);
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
	if0ec46d2bcdc5589(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `delta_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifccd386034467c49(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v14: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v29: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: u32;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v14 = 0u32;
	(v18, v19, v20, v21, v22, v23) = (v6, a1, 0u32, splat(0u32 as u32), splat(v14 as u32), v10);
	'l1: loop {
		'b6: {
			v24 = any(&v18);
			if v24 {
				v32 = cne_r(v19, splat(4294967295u32 as u32));
				v35 = and_r(v32, splat(if ((v20 < 65u32)) { u32::MAX } else { 0 }));
				v36 = and_r(v18, v35);
				v37 = any(&v36);
				if v37 {
					'b9: {
						v40 = i6c2029adf23c09f0(cx, fp.wrapping_add(7680), v36, a0, v19);
						v42 = lda_u32(add64(v40, splat64(328u64 as u64)), v36);
						v45 = ceq_r(ceq_r(v42, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 1]));
						v46 = and_r(v36, v45);
						v47 = any(&v46);
						if v47 {
							v50 = i7acbdd3063e0bc19(cx, fp.wrapping_add(7680), v46, v40);
							v52 = bsl_r(v46, add_r(v21, v50), v22);
							v53 = orr_r(v23, v46);
							(v56, v57) = (v53, v52);
							break 'b9;
						} else {
							(v56, v57) = (v23, v22);
							break 'b9;
						}
					}
					'b12: {
						v58 = bic_r(v36, v56);
						v59 = any(&v58);
						if v59 {
							v62 = lda_u32(add64(v40, splat64(336u64 as u64)), v58);
							v64 = lda_u32(add64(v40, splat64(332u64 as u64)), v58);
							v66 = clt_r(v62, v64);
							v67 = bic_r(v58, v66);
							v70 = bsl_r(v58, add_r(v21, bsl_r(v67, v64, v62)), v21);
							v72 = lda_u32(add64(v40, splat64(64u64 as u64)), v58);
							v73 = ceq_r(v72, splat(809911634u32 as u32));
							v74 = v73;
							v75 = and_r(v58, v74);
							v77 = lda_u32(add64(v40, splat64(68u64 as u64)), v75);
							v80 = and_r(v73, cgt_r(v77, splat(0u32 as u32)));
							v81 = and_r(v58, v80);
							v82 = bic_r(v58, v80);
							v84 = lda_u32(add64(v40, splat64(72u64 as u64)), v81);
							v86 = bsl_r(v58, bsl_r(v82, splat(4294967295u32 as u32), v84), v19);
							(v89, v90) = (v86, v70);
							break 'b12;
						} else {
							(v89, v90) = (v19, v21);
							break 'b12;
						}
					}
					if v59 {
						v92 = v20.wrapping_add(1u32);
						(v18, v19, v20, v21, v22, v23) = (v58, v89, v92, v90, v57, v56);
						continue 'l1;
					} else {
						(v26, v27, v28) = (v56, v90, v57);
						break 'b6;
					}
				} else {
					(v26, v27, v28) = (v23, v21, v22);
					break 'b6;
				}
			} else {
				(v26, v27, v28) = (v23, v21, v22);
				break 'b6;
			}
		}
		v29 = bic_r(v6, v26);
		return bsl_r(v29, v27, v28);
	}
}

/// `merge_seal_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcd938e2b3e518a1(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcfe249b9bc73b05(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v41: bool;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v69: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v153: bool;
	let mut v154: R<1>;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: bool;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v164: u32;
	let mut v169: u32;
	v6 = k;
	v41 = false;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7680), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v6, v61);
	v63 = bic_r(v6, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if ((v46 == 0u32)) {
				v69 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
				v71 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v63, v69);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v64 {
				if ((0u32 < v48)) {
					(v84, v85) = (0u32, splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v91 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v63, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v63, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v63, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v63, v114);
							if v116 {
								v142 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v146 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v146 as u64) as *mut u8, 176);
								v148 = (fp as u64).wrapping_add(32512);
								v149 = (fp as u64).wrapping_add(52224);
								i77993988416102d1(cx, fp.wrapping_add(37888), v115, v146, v142, v145, v148.wrapping_sub(v149));
								v153 = ((((v148.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
								v154 = bsl_r(v115, splat(if v153 { u32::MAX } else { 0 }), v85);
								v156 = (((v142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v157 = i3da52405010071fc(cx, fp.wrapping_add(37888), v115, v146, v156);
								v158 = v153;
								if v158 {
									(v161, v162) = (0u32, v154);
									break 'b27;
								} else {
									(v161, v162) = (1u32, v154);
									break 'b27;
								}
							} else {
								(v161, v162) = (v45, v85);
								break 'b27;
							}
						}
						v164 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v161 as u32)))[first(&v63) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v63, v92, v164);
						if v64 {
							v169 = v84.wrapping_add(1u32);
							if v64 {
								if ((v169 < v48)) {
									(v84, v85) = (v169, v162);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v63);
		return ;
	} else {
		return ;
	}
}

/// `wv_xdoc`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd4c629a2a2e2812(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	v1 = k;
	v17 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
	v21 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
	v23 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
	v25 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v31 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v27 as u32), a1), splat(1u32 as u32))));
	v34 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v31), 1);
	v35 = fla((fp as u64).wrapping_add(10240), 184);
	v36 = fla((fp as u64).wrapping_add(16128), 184);
	v37 = (fp as u64).wrapping_add(16128);
	v38 = (fp as u64).wrapping_add(40960);
	idfde787c0dc8e9a7(cx, fp.wrapping_add(22528), v1, a0, v19, v34, v21, v23, v37.wrapping_sub(v38));
	cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(16128), &v1, 184);
	v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v34), splat(0u32 as u32))));
	v48 = ldg_u64_o((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v1, v45), 1);
	v50 = ida1ff352dbc9f1fd(cx, fp.wrapping_add(22528), v1, splat64(v25 as u64), v35, v48, splat64(v17 as u64), a1, a2);
	return v50;
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd535b69e92db539(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v2: R<1>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	v2 = k;
	v33 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v33 as u64) as *mut u8, 176);
	v35 = fla((fp as u64).wrapping_add(18432), 384);
	v36 = add64(splat64(a2 as u64), v35);
	v37 = add64(v36, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 384), [(v33.wrapping_add(0u64) as u64); 8], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(296u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(300u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(304u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(a1 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(308u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(312u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(a1 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(316u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(320u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(324u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(328u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(332u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(336u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(340u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(65u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(344u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(352u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(360u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(368u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(376u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	return ;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd542ac95b9b0543(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u64, a5: u64) {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u64;
	v0 = k;
	v15 = 8u32.wrapping_mul(a2);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = i3da52405010071fc(cx, fp.wrapping_add(24576), v0, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = i3da52405010071fc(cx, fp.wrapping_add(24576), v0, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = i3da52405010071fc(cx, fp.wrapping_add(24576), v0, a0, ((v55 as u32)));
	v58 = (fp as u64).wrapping_add(6656);
	v59 = (fp as u64).wrapping_add(32256);
	i2caf7406455e8e5a(cx, fp.wrapping_add(24576), v0, v23, v29, v37, v43, v49, v57, a3, v58.wrapping_sub(v59));
	v62 = (fp as u64).wrapping_add(6688);
	(((v62 as u64)) as *mut u64).write_unaligned(a4);
	v64 = (fp as u64).wrapping_add(18432);
	v65 = a5.wrapping_add(v64);
	core::ptr::copy((v58 as u64) as *const u8, (v65 as u64) as *mut u8, 184);
	return ;
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd683aac22982285(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v35: bool;
	let mut v41: R<2>;
	'b3: {
		v0 = k;
		v12 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v15 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v12), 1);
		v16 = add_r(splat(376u32 as u32), a2);
		v19 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v16), 1);
		v22 = cne_r(v19, splat(0u32 as u32));
		v23 = and_r(v0, v22);
		v24 = bic_r(v0, v22);
		v25 = any(&v23);
		if v25 {
			sta_u64_o(add64(splat64(a0 as u64), add64(v15, mul64(splat64(8u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 1]))))), v23, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v35 = any(&v24);
	if v35 {
		v41 = add64(splat64(a0 as u64), add64(v15, mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])))));
		sta_u32_o(v41, v24, (lo::<1, 2>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `sk_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd717be49adcad80(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u8 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v25: u8;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u8;
	'b3: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = (((v8 as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 >= v11)) {
			(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v25 = 0u8;
			break 'b3;
		} else {
			v17 = (((a0 as u64)) as *const u64).read_unaligned();
			v18 = (((v8 as u64)) as *const u32).read_unaligned();
			(((v8 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(1u32));
			v23 = (((v17.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd75b0ce721c9d27(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i3a8dc98ae1f1161c(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = idb88d1b2a23e3e2e(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = iefaa8f48f012a816(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i1a1ce9221b29c007(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `chains_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd7d20801699169f(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd7e432c69c57010(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i9a64f27524b3f5b3(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd8033c6a5c88e84(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>, a5: u64) {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v17: R<2>;
	let mut v30: u64;
	let mut v35: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v38: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v25 = clt_r(splat(v13 as u32), a4);
				v26 = and_r(v12, v25);
				v27 = any(&v26);
				if v27 {
					v30 = (v13 as u64);
					v35 = bsl_w(v26, orr_r(v14, splat64(v30.wrapping_shl(((4u32.wrapping_mul(v13) as u64)) as u32) as u64)), v14);
					if v27 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v26, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		'b11: {
			v18 = (l64(a0)[first(&v1) & 7] as u64);
			v20 = eq64(a0, splat64(v18 as u64));
			v21 = bic_r(v1, v20);
			v22 = any(&v21);
			if v22 {
				v41 = (fp as u64).wrapping_add(38656);
				v42 = (fp as u64).wrapping_add(94208);
				i649781273845d37e(cx, fp.wrapping_add(75776), v1, a0, a1, v41.wrapping_sub(v42));
				break 'b11;
			} else {
				v46 = (fp as u64).wrapping_add(38656);
				v47 = (fp as u64).wrapping_add(94208);
				if11508a1931ee4d0(cx, fp.wrapping_add(75776), v1, v18, a1, v46.wrapping_sub(v47));
				break 'b11;
			}
		}
		v51 = fla((fp as u64).wrapping_add(38960), 384);
		stj_u32(v1, a4, |j| (((fp as u64).wrapping_add(38960)).wrapping_add(j as u64 * 384)) as *mut u8);
		v53 = fla((fp as u64).wrapping_add(38832), 384);
		stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(38832)).wrapping_add(j as u64 * 384)) as *mut u8);
		v55 = fla((fp as u64).wrapping_add(38952), 384);
		stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(38952)).wrapping_add(j as u64 * 384)) as *mut u8);
		v57 = fla((fp as u64).wrapping_add(38936), 384);
		stj_u64(v1, v17, |j| (((fp as u64).wrapping_add(38936)).wrapping_add(j as u64 * 384)) as *mut u8);
		v59 = fla((fp as u64).wrapping_add(38944), 384);
		stj_u64(v1, v17, |j| (((fp as u64).wrapping_add(38944)).wrapping_add(j as u64 * 384)) as *mut u8);
		v61 = fla((fp as u64).wrapping_add(38656), 384);
		v62 = fla((fp as u64).wrapping_add(63488), 4);
		v64 = fla((fp as u64).wrapping_add(6912), 4);
		v66 = fla((fp as u64).wrapping_add(19456), 384);
		cpyb((fp as u64).wrapping_add(19456).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(38656), &v1, 384);
		return ;
	}
}

/// `merge_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife7570785c78ea4c(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i281876e4693b8ca9(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

