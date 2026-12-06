//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_join_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ideb2dd88eaa5640e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v56: u32;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u64;
	let mut v187: bool;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: R<1>;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v242: R<1>;
	let mut v245: u32;
	let mut v246: u64;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v270: u32;
	let mut v271: u64;
	let mut v272: u64;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v287: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v302: u32;
	let mut v303: u64;
	let mut v304: u64;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v314: R<1>;
	v14 = k;
	v56 = 0u32;
	v59 = 0u64;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(27136), v14);
	v69 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i1589d6829c219f01(cx, fp.wrapping_add(27136), v14, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i31c96e1c255d59d3(cx, fp.wrapping_add(27136), v14, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v14, v113);
			v115 = bic_r(v14, v114);
			v116 = any(&v115);
			if v116 {
				v119 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v120 = i3da52405010071fc(cx, fp.wrapping_add(27136), v115, v66, v119);
				v122 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v123 = i3da52405010071fc(cx, fp.wrapping_add(27136), v115, v66, v122);
				v125 = (((v123.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v129 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v125 as u32), v106), splat(3u32 as u32))));
				v132 = ldg_u32_o((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v115, v129), 1);
				v133 = (((v83 as u64)) as *const u32).read_unaligned();
				v136 = cne_r(R([{ let r = 0usize; vshlq_u32(v132.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(2u32 as u32));
				v137 = and_r(v115, v136);
				v138 = orr_r(v114, v137);
				v139 = bic_r(v115, v138);
				v140 = any(&v139);
				if v140 {
					v143 = v80.wrapping_add(20u64);
					v144 = (((v143 as u64)) as *const u32).read_unaligned();
					v145 = i3da52405010071fc(cx, fp.wrapping_add(27136), v139, v66, v144);
					v146 = i5575ef9e4f37e649(cx, fp.wrapping_add(27136), v139, v120, v145, v123, v106, v133, 2u32);
					v148 = ceq_r(v146, splat(4294967295u32 as u32));
					v149 = and_r(v139, v148);
					v150 = orr_r(v138, v149);
					v151 = bic_r(v139, v150);
					v152 = any(&v151);
					if v152 {
						'b16: {
							v155 = (fp as u64).wrapping_add(21248);
							v156 = v80.wrapping_add(24u64);
							v157 = (((v156 as u64)) as *const u32).read_unaligned();
							v158 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v157);
							v160 = (((v80.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v161 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v160);
							v163 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v165 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v167 = (((v80.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							v168 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v167);
							v169 = (fp as u64).wrapping_add(23040);
							i6ae44a80434143d0(cx, fp.wrapping_add(27136), v151, v80, v158, v161, 8u32, v163, v165, v168);
							v171 = (fp as u64).wrapping_add(30720);
							core::ptr::copy((v171 as u64) as *const u8, (v169 as u64) as *mut u8, 56);
							core::ptr::copy((v169 as u64) as *const u8, (v155 as u64) as *mut u8, 56);
							v174 = if9aaa95a7e0d2ffb(cx, fp.wrapping_add(27136), v151, v120, v123, v106, v133);
							v175 = v174;
							v176 = and_r(v151, v175);
							v177 = bic_r(v151, v175);
							v178 = any(&v176);
							if v178 {
								v182 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v183 = i3da52405010071fc(cx, fp.wrapping_add(27136), v176, v66, v182);
								v186 = v183;
								break 'b16;
							} else {
								v186 = v59;
								break 'b16;
							}
						}
						'b19: {
							v187 = any(&v177);
							if v187 {
								v190 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v191 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v66, v190);
								v192 = bsl_w(v177, splat64(v191 as u64), splat64(v186 as u64));
								v195 = v192;
								break 'b19;
							} else {
								v195 = splat64(v186 as u64);
								break 'b19;
							}
						}
						v196 = and_r(v132, splat(268435455u32 as u32));
						v197 = v80.wrapping_add(8u64);
						v198 = (((v197 as u64)) as *const u32).read_unaligned();
						v199 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v198);
						v200 = v80.wrapping_add(12u64);
						v201 = (((v200 as u64)) as *const u32).read_unaligned();
						v202 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v201);
						v203 = (((v143 as u64)) as *const u32).read_unaligned();
						v204 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v203);
						v205 = (((v156 as u64)) as *const u32).read_unaligned();
						v206 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v205);
						v207 = i94cc79351a9f7be6(cx, fp.wrapping_add(27136), v151, v66, v120, v199, v202, v204, v206, v155, v123, v106, v146, 2u32);
						v208 = (((v197 as u64)) as *const u32).read_unaligned();
						v209 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v208);
						v210 = (((v200 as u64)) as *const u32).read_unaligned();
						v211 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v210);
						v212 = (((v143 as u64)) as *const u32).read_unaligned();
						v213 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v212);
						v214 = (((v156 as u64)) as *const u32).read_unaligned();
						v215 = i3da52405010071fc(cx, fp.wrapping_add(27136), v151, v66, v214);
						v216 = i53deaafe09d91b02(cx, fp.wrapping_add(27136), v151, splat64(v66 as u64), splat64(v120 as u64), splat64(v209 as u64), splat64(v211 as u64), splat64(v213 as u64), splat64(v215 as u64), splat64(v155 as u64), splat64(v123 as u64), v106, v146, 2u32, v195, v196);
						v217 = add_r(v196, v216);
						(v219, v220) = (v151, v217);
						'l20: loop {
							'b25: {
								v221 = any(&v219);
								if v221 {
									v232 = clt_r(v220, add_r(v196, v207));
									v233 = and_r(v219, v232);
									v234 = any(&v233);
									if v234 {
										i1e7037d5c4c42d65(cx, fp.wrapping_add(27136), v233, v195, v220);
										v238 = bic_r(v233, v150);
										v239 = any(&v238);
										if v239 {
											v242 = add_r(v220, splat(1u32 as u32));
											(v219, v220) = (v238, v242);
											continue 'l20;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							'b32: {
								v223 = ceq_r(v174, R([vdupq_n_u32(0); 1]));
								v225 = and_r(v223, cne_r(v216, splat(0u32 as u32)));
								v226 = v225;
								v227 = and_r(v151, v226);
								v228 = any(&v227);
								if v228 {
									v245 = (((v156 as u64)) as *const u32).read_unaligned();
									v246 = i3da52405010071fc(cx, fp.wrapping_add(27136), v227, v66, v245);
									v247 = v246.wrapping_add(328u64);
									v248 = { let mut b = bits(&v227); let mut o = [0; 8]; if b != 0 { let a = [(v247 as u64); 8]; let xs = words1(v216);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v251 = clt_r(add_r(v248, v216), v248);
									v252 = and_r(v227, v251);
									v253 = any(&v252);
									if v253 {
										{ let b = bits(&v252); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v247.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b32;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
							'b35: {
								if v228 {
									v261 = iad41b16f0d0acaf4(cx, fp.wrapping_add(27136), v227, v120, v146);
									v262 = bsl_r(v227, v261, v225);
									v265 = v262;
									break 'b35;
								} else {
									v265 = v225;
									break 'b35;
								}
							}
							'b40: {
								v266 = v265;
								v267 = and_r(v151, v266);
								v268 = any(&v267);
								if v268 {
									v270 = (((v156 as u64)) as *const u32).read_unaligned();
									v271 = i3da52405010071fc(cx, fp.wrapping_add(27136), v267, v66, v270);
									v272 = v271.wrapping_add(376u64);
									v273 = { let mut b = bits(&v267); let mut o = [0; 8]; if b != 0 { let a = [(v272 as u64); 8]; let xs = words1(v216);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v276 = clt_r(add_r(v273, v216), v273);
									v277 = and_r(v267, v276);
									v278 = any(&v277);
									if v278 {
										{ let b = bits(&v277); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v272.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b40;
									} else {
										break 'b40;
									}
								} else {
									break 'b40;
								}
							}
							'b43: {
								v281 = v223;
								v282 = and_r(v151, v281);
								v283 = bic_r(v151, v281);
								v284 = any(&v282);
								if v284 {
									v290 = (((v143 as u64)) as *const u32).read_unaligned();
									v291 = i3da52405010071fc(cx, fp.wrapping_add(27136), v282, v66, v290);
									v292 = i604170a189f9a2d5(cx, fp.wrapping_add(27136), v282, v66, v120, v291, v155, v123, v106, v146);
									v295 = v292;
									break 'b43;
								} else {
									v295 = splat(v56 as u32);
									break 'b43;
								}
							}
							v296 = bsl_r(v283, splat(0u32 as u32), v295);
							v298 = cne_r(v296, splat(0u32 as u32));
							v299 = and_r(v151, v298);
							v300 = any(&v299);
							if v300 {
								v302 = (((v156 as u64)) as *const u32).read_unaligned();
								v303 = i3da52405010071fc(cx, fp.wrapping_add(27136), v299, v66, v302);
								v304 = v303.wrapping_add(336u64);
								v305 = { let mut b = bits(&v299); let mut o = [0; 8]; if b != 0 { let a = [(v304 as u64); 8]; let xs = words1(v296);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v308 = clt_r(add_r(v305, v296), v305);
								v309 = and_r(v299, v308);
								v310 = any(&v309);
								if v310 {
									{ let b = bits(&v309); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v304.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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

/// `rl_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idebbd5fad8a1e61e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v63: u32;
	'b5: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a1, splat(0u32 as u32));
			v18 = and_r(v1, v17);
			v19 = bic_r(v1, v18);
			v20 = any(&v19);
			if v20 {
				(v28, v29, v30, v31) = (v19, 0u32, splat(4294967295u32 as u32), v18);
				'l6: loop {
					'b11: {
						v32 = any(&v28);
						if v32 {
							v40 = lda_u32(add64(a0, splat64(320u64 as u64)), v28);
							v42 = clt_r(splat(v29 as u32), v40);
							v43 = and_r(v28, v42);
							v44 = any(&v43);
							if v44 {
								v53 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v29).wrapping_add(0u32))) as u64)) as u64)), v43);
								v55 = ceq_r(v53, a1);
								v56 = and_r(v43, v55);
								v57 = bsl_r(v56, splat(v29 as u32), v30);
								v58 = orr_r(v31, v56);
								v59 = bic_r(v43, v58);
								v60 = any(&v59);
								if v60 {
									v63 = v29.wrapping_add(1u32);
									(v28, v29, v30, v31) = (v59, v63, v57, v58);
									continue 'l6;
								} else {
									(v34, v35) = (v58, v57);
									break 'b11;
								}
							} else {
								(v34, v35) = (v31, v30);
								break 'b11;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b11;
						}
					}
					v36 = bic_r(v19, v34);
					v37 = bsl_r(v36, splat(4294967295u32 as u32), v35);
					v24 = v37;
					break 'b5;
				}
			} else {
				v24 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v22 = i66bf22d8191d49a1(cx, fp.wrapping_add(0), v1, v10, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idecc18290312957e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v15: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v132: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: u32;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v167: u32;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v175: u32;
	let mut v176: R<1>;
	let mut v178: u32;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v185: u32;
	let mut v209: u32;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v224: R<1>;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v198: R<1>;
	let mut v210: u32;
	let mut v211: R<1>;
	let mut v243: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v235: u32;
	v15 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(23040), v15);
	v66 = (fp as u64).wrapping_add(39936);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i1589d6829c219f01(cx, fp.wrapping_add(23040), v15, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i31c96e1c255d59d3(cx, fp.wrapping_add(23040), v15, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v15, v110);
			v112 = bic_r(v15, v111);
			v113 = any(&v112);
			if v113 {
				'b12: {
					v116 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v117 = i3da52405010071fc(cx, fp.wrapping_add(23040), v112, v63, v116);
					v119 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v120 = i3da52405010071fc(cx, fp.wrapping_add(23040), v112, v63, v119);
					v122 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v123 = i3da52405010071fc(cx, fp.wrapping_add(23040), v112, v63, v122);
					v125 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v126 = v123.wrapping_add(324u64);
					v127 = (((v126 as u64)) as *const u32).read_unaligned();
					v128 = (((v126 as u64)) as *const u32).read_unaligned();
					v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v128 as u32), v103), splat(0u32 as u32))));
					if ((v125 == 0u32)) {
						v137 = (((v117.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
						v138 = bsl_r(v112, { let w0 = words1(v103); let w1 = words1(splat(v137 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
						v140 = (((v117.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
						v142 = add_r(splat(v140 as u32), mul_r(splat(4u32 as u32), v138));
						v145 = ldg_u32_o((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v112, v142), 1);
						v146 = bsl_r(v112, { let w0 = words1(v103); let w1 = words1(splat(v137 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
						(v150, v151, v152) = (v145, v146, splat(0u32 as u32));
						break 'b12;
					} else {
						if ((v125 == 1u32)) {
							v155 = (((v117.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
							v157 = add_r(splat(v155 as u32), mul_r(splat(4u32 as u32), v103));
							v160 = ldg_u32_o((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v112, v157), 1);
							(v150, v151, v152) = (v160, splat(0u32 as u32), splat(0u32 as u32));
							break 'b12;
						} else {
							if ((v125 == 2u32)) {
								v164 = ic90bf8de41a56c29(cx, fp.wrapping_add(23040), v112, v117, v120);
								v165 = add_r(splat(v164 as u32), v103);
								v167 = (((v117.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
								v169 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v165));
								v172 = ldg_u32_o((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v112, v169), 1);
								(v150, v151, v152) = (v172, splat(0u32 as u32), splat(0u32 as u32));
								break 'b12;
							} else {
								'b27: {
									v175 = (((v117.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
									v176 = bsl_r(v112, { let w0 = words1(v103); let w1 = words1(splat(v175 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
									v178 = (((v117.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
									v180 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v176));
									v183 = ldg_u32_o((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v112, v180), 1);
									v185 = (((v120.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
									if ((v185 != 0u32)) {
										v189 = (((v77.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v190 = i3da52405010071fc(cx, fp.wrapping_add(23040), v112, v63, v189);
										v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v112, { let w0 = words1(v103); let w1 = words1(splat(v175 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]))));
										v196 = ldg_u32_o((0u64.wrapping_add((v190 as u64))) as *const u8, ix_on(v112, v193), 1);
										v200 = v196;
										break 'b27;
									} else {
										v198 = bsl_r(v112, { let w0 = words1(v103); let w1 = words1(splat(v175 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
										v200 = v198;
										break 'b27;
									}
								}
								v204 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v200), splat(1u32 as u32))));
								v207 = ldg_u32_o((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v112, v204), 1);
								(v150, v151, v152) = (v183, v200, v207);
								break 'b12;
							}
						}
					}
				}
				'b21: {
					if v113 {
						if ((0u32 < v127)) {
							v209 = 0u32;
							'l24: loop {
								v210 = 4u32.wrapping_mul(v209);
								v211 = add_r(v132, splat(v210 as u32));
								{ let i = words1(v211); stj_u32(v112, splat(0u32 as u32), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v113 {
									v235 = v209.wrapping_add(1u32);
									if v113 {
										if ((v235 < v127)) {
											v209 = v235;
											continue 'l24;
										} else {
											break 'b21;
										}
									} else {
										break 'b21;
									}
								} else {
									break 'b21;
								}
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v216 = add_r(v132, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((v123 as u64))) as *mut u8, v216, 1, v112, v150);
				v220 = add_r(v132, splat(4u32 as u32));
				stg_u32_o((0u64.wrapping_add((v123 as u64))) as *mut u8, v220, 1, v112, v151);
				v224 = add_r(v132, splat(8u32 as u32));
				stg_u32_o((0u64.wrapping_add((v123 as u64))) as *mut u8, v224, 1, v112, splat(1u32 as u32));
				if ((v127 > 4u32)) {
					v243 = add_r(v132, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((v123 as u64))) as *mut u8, v243, 1, v112, v152);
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

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idef9b2f009607094(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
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
	let mut v116: u64;
	let mut v117: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v155: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v192: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v209: u32;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v223: R<1>;
	let mut v229: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v239: u32;
	let mut v241: u32;
	let mut v243: u32;
	let mut v246: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v252: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v258: u32;
	let mut v260: R<1>;
	let mut v266: u32;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: u32;
	let mut v280: u32;
	let mut v283: u32;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v295: u32;
	let mut v297: R<1>;
	let mut v303: u32;
	let mut v309: u32;
	let mut v310: u64;
	let mut v312: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v317: u32;
	let mut v320: u32;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v332: u32;
	let mut v334: R<1>;
	let mut v340: u32;
	let mut v346: u32;
	let mut v347: u64;
	let mut v349: u32;
	let mut v350: u32;
	let mut v352: u32;
	let mut v354: u32;
	let mut v357: u32;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v369: u32;
	let mut v371: R<1>;
	let mut v377: u32;
	let mut v383: u32;
	let mut v384: u64;
	let mut v386: u32;
	let mut v387: u32;
	let mut v389: u32;
	let mut v391: u32;
	let mut v394: u32;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: R<1>;
	let mut v414: u32;
	let mut v420: u32;
	let mut v421: u64;
	let mut v423: u32;
	let mut v424: u32;
	let mut v426: u32;
	let mut v428: u32;
	let mut v431: u32;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v437: u64;
	let mut v438: u32;
	let mut v439: u64;
	let mut v440: u32;
	let mut v441: u64;
	let mut v443: u32;
	let mut v445: R<1>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v14);
	v67 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v14, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v14, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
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
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v14, v111);
			v113 = bic_r(v14, v112);
			v114 = any(&v113);
			if v114 {
				'b12: {
					v116 = v81.wrapping_add(20u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v117.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v124 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v125 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v124);
						v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v128 = 320u32.wrapping_add(v127);
						v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
						v135 = v132;
						break 'b12;
					} else {
						v135 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v137 = clt_r(v104, splat(v135 as u32));
					v138 = and_r(v113, v137);
					v139 = any(&v138);
					if v139 {
						v141 = v78.wrapping_add(16u64);
						v142 = (((v141 as u64)) as *const u32).read_unaligned();
						v143 = i3da52405010071fc(cx, fp.wrapping_add(20480), v138, v64, v142);
						v144 = (((v141 as u64)) as *const u32).read_unaligned();
						v145 = i3da52405010071fc(cx, fp.wrapping_add(20480), v138, v64, v144);
						v147 = (((v145.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v149 = add_r(splat(v147 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v149, 1, v138, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v155 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v155.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v161 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v162 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v161);
						v164 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v165 = 320u32.wrapping_add(v164);
						v167 = (((v162.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v169 = v165.wrapping_sub(v167).checked_div(4u32).unwrap_or(0);
						v172 = v169;
						break 'b18;
					} else {
						v172 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v174 = clt_r(v104, splat(v172 as u32));
					v175 = and_r(v113, v174);
					v176 = any(&v175);
					if v176 {
						v178 = v78.wrapping_add(20u64);
						v179 = (((v178 as u64)) as *const u32).read_unaligned();
						v180 = i3da52405010071fc(cx, fp.wrapping_add(20480), v175, v64, v179);
						v181 = (((v178 as u64)) as *const u32).read_unaligned();
						v182 = i3da52405010071fc(cx, fp.wrapping_add(20480), v175, v64, v181);
						v184 = (((v182.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v186 = add_r(splat(v184 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v180 as u64))) as *mut u8, v186, 1, v175, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v192 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v192.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v198 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v199 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v198);
						v201 = (((v199.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v202 = 320u32.wrapping_add(v201);
						v204 = (((v199.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v206 = v202.wrapping_sub(v204).checked_div(4u32).unwrap_or(0);
						v209 = v206;
						break 'b24;
					} else {
						v209 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v211 = clt_r(v104, splat(v209 as u32));
					v212 = and_r(v113, v211);
					v213 = any(&v212);
					if v213 {
						v215 = v78.wrapping_add(24u64);
						v216 = (((v215 as u64)) as *const u32).read_unaligned();
						v217 = i3da52405010071fc(cx, fp.wrapping_add(20480), v212, v64, v216);
						v218 = (((v215 as u64)) as *const u32).read_unaligned();
						v219 = i3da52405010071fc(cx, fp.wrapping_add(20480), v212, v64, v218);
						v221 = (((v219.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v223 = add_r(splat(v221 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v217 as u64))) as *mut u8, v223, 1, v212, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v229 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v229.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v235 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v236 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v235);
						v238 = (((v236.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v239 = 320u32.wrapping_add(v238);
						v241 = (((v236.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v243 = v239.wrapping_sub(v241).checked_div(4u32).unwrap_or(0);
						v246 = v243;
						break 'b30;
					} else {
						v246 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v248 = clt_r(v104, splat(v246 as u32));
					v249 = and_r(v113, v248);
					v250 = any(&v249);
					if v250 {
						v252 = v78.wrapping_add(28u64);
						v253 = (((v252 as u64)) as *const u32).read_unaligned();
						v254 = i3da52405010071fc(cx, fp.wrapping_add(20480), v249, v64, v253);
						v255 = (((v252 as u64)) as *const u32).read_unaligned();
						v256 = i3da52405010071fc(cx, fp.wrapping_add(20480), v249, v64, v255);
						v258 = (((v256.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v260 = add_r(splat(v258 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v254 as u64))) as *mut u8, v260, 1, v249, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v266 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v266.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v272 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v273 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v272);
						v275 = (((v273.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v276 = 320u32.wrapping_add(v275);
						v278 = (((v273.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v280 = v276.wrapping_sub(v278).checked_div(4u32).unwrap_or(0);
						v283 = v280;
						break 'b36;
					} else {
						v283 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v285 = clt_r(v104, splat(v283 as u32));
					v286 = and_r(v113, v285);
					v287 = any(&v286);
					if v287 {
						v289 = v78.wrapping_add(32u64);
						v290 = (((v289 as u64)) as *const u32).read_unaligned();
						v291 = i3da52405010071fc(cx, fp.wrapping_add(20480), v286, v64, v290);
						v292 = (((v289 as u64)) as *const u32).read_unaligned();
						v293 = i3da52405010071fc(cx, fp.wrapping_add(20480), v286, v64, v292);
						v295 = (((v293.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v297 = add_r(splat(v295 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v291 as u64))) as *mut u8, v297, 1, v286, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v303 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v303.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v309 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v310 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v309);
						v312 = (((v310.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v313 = 320u32.wrapping_add(v312);
						v315 = (((v310.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v317 = v313.wrapping_sub(v315).checked_div(4u32).unwrap_or(0);
						v320 = v317;
						break 'b42;
					} else {
						v320 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v322 = clt_r(v104, splat(v320 as u32));
					v323 = and_r(v113, v322);
					v324 = any(&v323);
					if v324 {
						v326 = v78.wrapping_add(36u64);
						v327 = (((v326 as u64)) as *const u32).read_unaligned();
						v328 = i3da52405010071fc(cx, fp.wrapping_add(20480), v323, v64, v327);
						v329 = (((v326 as u64)) as *const u32).read_unaligned();
						v330 = i3da52405010071fc(cx, fp.wrapping_add(20480), v323, v64, v329);
						v332 = (((v330.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v334 = add_r(splat(v332 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v328 as u64))) as *mut u8, v334, 1, v323, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v340 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v340.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v346 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v347 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v346);
						v349 = (((v347.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v350 = 320u32.wrapping_add(v349);
						v352 = (((v347.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v354 = v350.wrapping_sub(v352).checked_div(4u32).unwrap_or(0);
						v357 = v354;
						break 'b48;
					} else {
						v357 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v359 = clt_r(v104, splat(v357 as u32));
					v360 = and_r(v113, v359);
					v361 = any(&v360);
					if v361 {
						v363 = v78.wrapping_add(40u64);
						v364 = (((v363 as u64)) as *const u32).read_unaligned();
						v365 = i3da52405010071fc(cx, fp.wrapping_add(20480), v360, v64, v364);
						v366 = (((v363 as u64)) as *const u32).read_unaligned();
						v367 = i3da52405010071fc(cx, fp.wrapping_add(20480), v360, v64, v366);
						v369 = (((v367.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v371 = add_r(splat(v369 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v365 as u64))) as *mut u8, v371, 1, v360, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v377 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v377.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v383 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v384 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v383);
						v386 = (((v384.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v387 = 320u32.wrapping_add(v386);
						v389 = (((v384.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v391 = v387.wrapping_sub(v389).checked_div(4u32).unwrap_or(0);
						v394 = v391;
						break 'b54;
					} else {
						v394 = 0u32;
						break 'b54;
					}
				}
				'b57: {
					v396 = clt_r(v104, splat(v394 as u32));
					v397 = and_r(v113, v396);
					v398 = any(&v397);
					if v398 {
						v400 = v78.wrapping_add(44u64);
						v401 = (((v400 as u64)) as *const u32).read_unaligned();
						v402 = i3da52405010071fc(cx, fp.wrapping_add(20480), v397, v64, v401);
						v403 = (((v400 as u64)) as *const u32).read_unaligned();
						v404 = i3da52405010071fc(cx, fp.wrapping_add(20480), v397, v64, v403);
						v406 = (((v404.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v408 = add_r(splat(v406 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v402 as u64))) as *mut u8, v408, 1, v397, splat(0u32 as u32));
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b60: {
					v414 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v414.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
						v420 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v421 = i3da52405010071fc(cx, fp.wrapping_add(20480), v113, v64, v420);
						v423 = (((v421.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v424 = 320u32.wrapping_add(v423);
						v426 = (((v421.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v428 = v424.wrapping_sub(v426).checked_div(4u32).unwrap_or(0);
						v431 = v428;
						break 'b60;
					} else {
						v431 = 0u32;
						break 'b60;
					}
				}
				v433 = clt_r(v104, splat(v431 as u32));
				v434 = and_r(v113, v433);
				v435 = any(&v434);
				if v435 {
					v437 = v78.wrapping_add(48u64);
					v438 = (((v437 as u64)) as *const u32).read_unaligned();
					v439 = i3da52405010071fc(cx, fp.wrapping_add(20480), v434, v64, v438);
					v440 = (((v437 as u64)) as *const u32).read_unaligned();
					v441 = i3da52405010071fc(cx, fp.wrapping_add(20480), v434, v64, v440);
					v443 = (((v441.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v445 = add_r(splat(v443 as u32), mul_r(splat(4u32 as u32), v104));
					stg_u32_o((0u64.wrapping_add((v439 as u64))) as *mut u8, v445, 1, v434, splat(0u32 as u32));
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

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf71062004bfb115(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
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
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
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
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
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
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idffa80656e078b1e(cx: Cx) {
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
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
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
	idef9b2f009607094(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie02f63de56ca97c5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v18: R<1>;
	let mut v36: u32;
	let mut v46: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v74: bool;
	let mut v76: u32;
	let mut v86: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v100: bool;
	let mut v118: u32;
	let mut v121: i64;
	let mut v124: i32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v102: u32;
	let mut v154: u32;
	let mut v155: R<1>;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v247: R<1>;
	let mut v158: u32;
	let mut v161: i64;
	let mut v164: i32;
	let mut v168: u32;
	let mut v244: u32;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v110: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v208: R<1>;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v273: u32;
	let mut v274: u64;
	let mut v276: u64;
	let mut v278: u32;
	let mut v280: u32;
	let mut v281: u32;
	let mut v291: u32;
	let mut v292: u64;
	let mut v294: u64;
	let mut v298: u32;
	let mut v299: R<1>;
	let mut v300: u32;
	let mut v301: u32;
	let mut v302: bool;
	let mut v304: bool;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v308: u32;
	let mut v319: u64;
	let mut v320: u64;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v331: u32;
	let mut v332: u64;
	let mut v334: u64;
	let mut v336: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v342: u64;
	let mut v344: u64;
	let mut v346: u64;
	let mut v349: u64;
	let mut v351: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v364: u64;
	let mut v367: i64;
	let mut v369: i64;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v229: u32;
	let mut v377: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v721: R<1>;
	let mut v722: u32;
	let mut v723: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v312: u32;
	let mut v380: R<2>;
	let mut v384: bool;
	let mut v433: bool;
	let mut v711: u32;
	let mut v725: u32;
	let mut v726: u32;
	let mut v727: u64;
	let mut v729: u64;
	let mut v730: u32;
	let mut v731: u32;
	let mut v734: u32;
	let mut v735: u64;
	let mut v737: u64;
	let mut v739: u64;
	let mut v741: u64;
	let mut v743: u64;
	let mut v745: u64;
	let mut v747: u64;
	let mut v749: u64;
	let mut v751: bool;
	let mut v221: u32;
	let mut v313: bool;
	let mut v387: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v394: u64;
	let mut v397: u64;
	let mut v399: u64;
	let mut v402: u32;
	let mut v403: u32;
	let mut v409: u32;
	let mut v410: u64;
	let mut v412: u64;
	let mut v414: u64;
	let mut v416: u64;
	let mut v418: u64;
	let mut v420: u64;
	let mut v422: u64;
	let mut v424: u32;
	let mut v682: u32;
	let mut v683: u32;
	let mut v684: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v758: R<1>;
	let mut v762: R<1>;
	let mut v760: bool;
	let mut v316: R<1>;
	let mut v443: u64;
	let mut v436: u64;
	let mut v437: u64;
	let mut v438: u64;
	let mut v439: u64;
	let mut v441: u64;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: bool;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v766: u32;
	let mut v768: u32;
	let mut v779: u64;
	let mut v781: bool;
	let mut v444: u64;
	let mut v445: bool;
	let mut v699: u32;
	let mut v700: u32;
	let mut v701: R<1>;
	let mut v703: R<1>;
	let mut v706: R<1>;
	let mut v818: u32;
	let mut v785: R<1>;
	let mut v447: bool;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v788: u32;
	let mut v790: u32;
	let mut v792: u64;
	let mut v793: u32;
	let mut v794: u64;
	let mut v795: u32;
	let mut v809: u64;
	let mut v811: bool;
	let mut v815: R<1>;
	let mut v453: R<1>;
	let mut v454: u32;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v457: bool;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v566: u32;
	let mut v567: u32;
	let mut v577: u32;
	let mut v578: bool;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v591: u64;
	let mut v594: R<2>;
	let mut v595: R<1>;
	let mut v597: u32;
	let mut v598: u32;
	let mut v605: u32;
	let mut v613: u64;
	let mut v616: u64;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v475: R<1>;
	let mut v478: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v625: u32;
	let mut v626: u32;
	let mut v633: u32;
	let mut v641: u64;
	let mut v643: R<2>;
	let mut v646: R<2>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v649: bool;
	let mut v650: u64;
	let mut v651: u64;
	let mut v488: u64;
	let mut v490: u32;
	let mut v493: R<2>;
	let mut v494: R<1>;
	let mut v657: u32;
	let mut v658: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v663: u32;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v670: u32;
	let mut v671: R<1>;
	let mut v529: u64;
	let mut v530: u32;
	let mut v522: u64;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v498: u32;
	let mut v499: u64;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v557: u32;
	let mut v501: u32;
	let mut v502: u32;
	let mut v508: u32;
	let mut v509: u64;
	let mut v512: u64;
	let mut v515: u64;
	let mut v519: u32;
	let mut v544: u64;
	let mut v537: u64;
	let mut v538: u64;
	let mut v539: u64;
	let mut v540: u64;
	let mut v542: u64;
	let mut v546: u64;
	let mut v548: u32;
	let mut v551: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v46 = 0i64;
		v50 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v51 = a0.wrapping_add(248u64);
		v52 = (((v51 as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v52.wrapping_add(((v54 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v52.wrapping_add(((v54.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v74 = (0u32 < v56);
		if v74 {
			v76 = 0u32;
			'l3: loop {
				v86 = 0u32;
				'l5: loop {
					'b16: {
						v87 = (fp as u64).wrapping_add(12800);
						i48fdbecfec9eb30a(cx, fp.wrapping_add(57856), v9, v51, v76, v86);
						v89 = (fp as u64).wrapping_add(62976);
						core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
						v91 = (fp as u64).wrapping_add(57856);
						core::ptr::copy((v51 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
						v93 = (fp as u64).wrapping_add(57904);
						v94 = (((v93 as u64)) as *const u32).read_unaligned();
						i3b681131f70e5a45(cx, fp.wrapping_add(57856), v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v76).wrapping_add(v86).wrapping_mul(128u32)));
						v100 = any(&v9);
						if v100 {
							v102 = v86.wrapping_add(1u32);
							if v100 {
								if ((v102 < 2u32)) {
									v86 = v102;
									continue 'l5;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					if v100 {
						v110 = v76.wrapping_add(1u32);
						if v100 {
							if ((v110 < v56)) {
								v76 = v110;
								continue 'l3;
							} else {
								break 'b4;
							}
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				}
			}
		} else {
			break 'b4;
		}
	}
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v58 == 2u32)) {
		v118 = v80.wrapping_add(8u32);
		v121 = (((v118 & ((!3u32)))) as i64);
		v124 = (((a1.wrapping_add(((v118 as u64))) as u64)) as *const i32).read_unaligned();
		v128 = (v121.wrapping_add((((v124 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v60)) {
			(v154, v155) = (0u32, v18);
			'l17: loop {
				'b33: {
					v158 = v128.wrapping_add(v154.wrapping_mul(24u32)).wrapping_add(16u32);
					v161 = (((v158 & ((!7u32)))) as i64);
					v164 = (((a1.wrapping_add(((v158 as u64))) as u64)) as *const i32).read_unaligned();
					v168 = (v161.wrapping_add((((v164 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v62)) {
						(v173, v174) = (0u32, v155);
						'l32: loop {
							'b52: {
								v176 = v168.wrapping_add(v173.wrapping_mul(64u32));
								v177 = (fp as u64).wrapping_add(57856);
								core::ptr::copy((v51 as u64) as *const u8, (v177 as u64) as *mut u8, 104);
								v179 = (fp as u64).wrapping_add(57896);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v181 = (fp as u64).wrapping_add(57952);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v188 = v180.wrapping_add(v154.wrapping_mul(v182).wrapping_add(v173).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v189 = (fp as u64).wrapping_add(68352);
								i738380096a4887aa(cx, fp.wrapping_add(73216), v9, v52, v188);
								v191 = (fp as u64).wrapping_add(76800);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 88);
								v193 = (fp as u64).wrapping_add(60416);
								i85df6a295651c561(cx, fp.wrapping_add(73216), v9, v189, 4294967295u32);
								v195 = (fp as u64).wrapping_add(88576);
								core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 248);
								v197 = (fp as u64).wrapping_add(58368);
								id586348c5f4f7791(cx, fp.wrapping_add(73216), v9, v193);
								v199 = (fp as u64).wrapping_add(86016);
								core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v201 = (fp as u64).wrapping_add(71168);
								core::ptr::copy((v197 as u64) as *const u8, (v201 as u64) as *mut u8, 64);
								v203 = (fp as u64).wrapping_add(13568);
								core::ptr::copy((v201 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = ib6ae236d43957a12(cx, fp.wrapping_add(57856), v9, a1, v51, v176, v203, 0u32, v154, 0u32, v173, a2);
								if ((!v205)) {
									v214 = orr_r(v174, v9);
									v217 = v214;
									break 'b52;
								} else {
									v217 = v174;
									break 'b52;
								}
							}
							v218 = bic_r(v9, v217);
							v219 = any(&v218);
							if v219 {
								v221 = v173.wrapping_add(1u32);
								if v219 {
									if ((v221 < v62)) {
										(v173, v174) = (v221, v217);
										continue 'l32;
									} else {
										v208 = v217;
										break 'b33;
									}
								} else {
									v208 = v217;
									break 'b33;
								}
							} else {
								v208 = v217;
								break 'b33;
							}
						}
					} else {
						v208 = v155;
						break 'b33;
					}
				}
				v209 = bic_r(v9, v208);
				v210 = any(&v209);
				if v210 {
					v229 = v154.wrapping_add(1u32);
					if v210 {
						if ((v229 < v60)) {
							(v154, v155) = (v229, v208);
							continue 'l17;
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
		} else {
			return ;
		}
	} else {
		'b19: {
			v131 = v80.wrapping_add(32u32);
			v132 = (!7u32);
			v134 = (((v131 & v132)) as i64);
			v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
			v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v142 = v80.wrapping_add(40u32);
			v144 = (((v142 & v132)) as i64);
			v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
			v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v60)) {
				(v237, v238, v239, v240, v241, v242) = (v9, 0u32, splat(v36 as u32), v18, splat64(v46 as u64), splat64(v46 as u64));
				'l18: loop {
					'b49: {
						v244 = v141.wrapping_add(v238.wrapping_mul(136u32));
						if ((v58 == 3u32)) {
							'b46: {
								v260 = v56.wrapping_add(v238);
								v261 = (fp as u64).wrapping_add(13824);
								v262 = (fp as u64).wrapping_add(57856);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v262 as u64) as *mut u8, 104); }
								v264 = (fp as u64).wrapping_add(57896);
								v265 = (((base_on(&v237, (v264 as u64)) as u64)) as *const u32).read_unaligned();
								v266 = (fp as u64).wrapping_add(57952);
								v267 = (((base_on(&v237, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v273 = v265.wrapping_add(v238.wrapping_mul(v267).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v274 = (fp as u64).wrapping_add(17920);
								i738380096a4887aa(cx, fp.wrapping_add(57856), v237, v52, v273);
								v276 = (fp as u64).wrapping_add(61440);
								if any(&v237) { core::ptr::copy((v276 as u64) as *const u8, (v274 as u64) as *mut u8, 88); }
								v278 = v60.wrapping_add(v260);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v262 as u64) as *mut u8, 104); }
								v280 = (((base_on(&v237, (v264 as u64)) as u64)) as *const u32).read_unaligned();
								v281 = (((base_on(&v237, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v291 = (((base_on(&v237, (v52.wrapping_add(((v280.wrapping_add(v278.wrapping_mul(v281).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v292 = (fp as u64).wrapping_add(15872);
								ib736d01b88de2652(cx, fp.wrapping_add(57856), v237, v274, v291);
								v294 = (fp as u64).wrapping_add(81408);
								if any(&v237) { core::ptr::copy((v294 as u64) as *const u8, (v292 as u64) as *mut u8, 64); }
								if any(&v237) { core::ptr::copy((v292 as u64) as *const u8, (v261 as u64) as *mut u8, 64); }
								v298 = (((base_on(&v237, (v292.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v299 = bsl_r(v237, splat(v298 as u32), v239);
								v300 = v244.wrapping_add(8u32);
								v301 = v298;
								v302 = (v301 == 5u32);
								if v302 {
									v308 = 2u32;
									break 'b46;
								} else {
									v308 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v302 {
									v312 = v260;
									break 'b67;
								} else {
									v312 = 0u32;
									break 'b67;
								}
							}
							v313 = ib6ae236d43957a12(cx, fp.wrapping_add(57856), v237, a1, v51, v300, v261, v308, v238, v312, 0u32, a2);
							if ((!v313)) {
								v316 = orr_r(v240, v237);
								(v253, v254, v255, v256) = (v316, v299, v241, v242);
								break 'b49;
							} else {
								(v253, v254, v255, v256) = (v240, v299, v241, v242);
								break 'b49;
							}
						} else {
							v304 = any(&v237);
							if v304 {
								'b59: {
									v319 = (fp as u64).wrapping_add(13568);
									v320 = (fp as u64).wrapping_add(57856);
									core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v322 = (fp as u64).wrapping_add(57896);
									v323 = (((v322 as u64)) as *const u32).read_unaligned();
									v324 = (fp as u64).wrapping_add(57952);
									v325 = (((v324 as u64)) as *const u32).read_unaligned();
									v331 = v323.wrapping_add(v238.wrapping_mul(v325).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v332 = (fp as u64).wrapping_add(68352);
									i738380096a4887aa(cx, fp.wrapping_add(73216), v237, v52, v331);
									v334 = (fp as u64).wrapping_add(76800);
									core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
									v336 = (fp as u64).wrapping_add(60416);
									i85df6a295651c561(cx, fp.wrapping_add(73216), v237, v332, 4294967295u32);
									v338 = (fp as u64).wrapping_add(88576);
									core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
									v340 = (fp as u64).wrapping_add(58368);
									id586348c5f4f7791(cx, fp.wrapping_add(73216), v237, v336);
									v342 = (fp as u64).wrapping_add(86016);
									core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
									v344 = (fp as u64).wrapping_add(71168);
									core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
									v346 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v344 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
									core::ptr::copy((v346 as u64) as *const u8, (v319 as u64) as *mut u8, 64);
									v349 = (fp as u64).wrapping_add(17664);
									core::ptr::copy((v319 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
									v351 = (fp as u64).wrapping_add(19712);
									core::ptr::copy((v319 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
									core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v354 = (((v322 as u64)) as *const u32).read_unaligned();
									v355 = (((v324 as u64)) as *const u32).read_unaligned();
									v361 = v354.wrapping_add(v238.wrapping_mul(v355).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v362 = (fp as u64).wrapping_add(25600);
									i738380096a4887aa(cx, fp.wrapping_add(57856), v237, v52, v361);
									v364 = (fp as u64).wrapping_add(61440);
									core::ptr::copy((v364 as u64) as *const u8, (v362 as u64) as *mut u8, 88);
									v367 = (((v362.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v369 = (((v362.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v370 = bsl_w(v237, splat64(v367 as u64), v241);
									v371 = bsl_w(v237, splat64(v369 as u64), v242);
									v372 = ie2dff35391d317a7(cx, fp.wrapping_add(57856), v237, v50, v60, v238);
									if ((v64 > 16u32)) {
										v377 = (words1(ge64s(v371, v370))[first(&v237) & 7] != 0);
										if v377 {
											v380 = v371;
											v384 = (words1(ge64(sub64(v380, v370), splat64(262144u64 as u64)))[first(&v237) & 7] != 0);
											if v384 {
												'b91: {
													v387 = (fp as u64).wrapping_add(29184);
													core::ptr::write_bytes((v387 as u64) as *mut u8, 0, 12);
													(((v387 as u64)) as *mut u32).write_unaligned(1u32);
													v390 = (fp as u64).wrapping_add(29188);
													(((v390 as u64)) as *mut u32).write_unaligned(3u32);
													v392 = (fp as u64).wrapping_add(29192);
													(((v392 as u64)) as *mut u32).write_unaligned(4u32);
													v394 = (fp as u64).wrapping_add(29696);
													core::ptr::write_bytes((v394 as u64) as *mut u8, 0, 12);
													(((v394 as u64)) as *mut u32).write_unaligned(3u32);
													v397 = (fp as u64).wrapping_add(29700);
													(((v397 as u64)) as *mut u32).write_unaligned(4u32);
													v399 = (fp as u64).wrapping_add(29704);
													(((v399 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v402 = (((v322 as u64)) as *const u32).read_unaligned();
													v403 = (((v324 as u64)) as *const u32).read_unaligned();
													v409 = v402.wrapping_add(v238.wrapping_mul(v403).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v410 = (fp as u64).wrapping_add(40448);
													i84b6d2a421dac0d4(cx, fp.wrapping_add(57856), v237, a0, v238, 0u32, v64, v409);
													v412 = (fp as u64).wrapping_add(80896);
													core::ptr::copy((v412 as u64) as *const u8, (v410 as u64) as *mut u8, 88);
													v414 = (fp as u64).wrapping_add(32512);
													i85df6a295651c561(cx, fp.wrapping_add(57856), v237, v410, 4294967295u32);
													v416 = (fp as u64).wrapping_add(73216);
													core::ptr::copy((v416 as u64) as *const u8, (v414 as u64) as *mut u8, 248);
													v418 = (fp as u64).wrapping_add(30464);
													id586348c5f4f7791(cx, fp.wrapping_add(57856), v237, v414);
													v420 = (fp as u64).wrapping_add(70656);
													core::ptr::copy((v420 as u64) as *const u8, (v418 as u64) as *mut u8, 64);
													v422 = (fp as u64).wrapping_add(57856);
													core::ptr::copy((v418 as u64) as *const u8, (v422 as u64) as *mut u8, 64);
													v424 = (((v422 as u64)) as *const u32).read_unaligned();
													if ((v424 == 0u32)) {
														v443 = 0u64;
														break 'b91;
													} else {
														v436 = (fp as u64).wrapping_add(57904);
														v437 = (((v436 as u64)) as *const u64).read_unaligned();
														v438 = (fp as u64).wrapping_add(57912);
														v439 = (((v438 as u64)) as *const u64).read_unaligned();
														v441 = 8u64.wrapping_mul(v437.wrapping_add(v439));
														v443 = v441;
														break 'b91;
													}
												}
												'b105: {
													v444 = v443.wrapping_add(128u64);
													v445 = (v372 != 0u32);
													if v445 {
														v447 = i0a4a66e4fbd00dfe(cx, fp.wrapping_add(57856), v237, a0, v238, v64);
														v448 = bsl_r(v237, splat(if v447 { u32::MAX } else { 0 }), splat(if v445 { u32::MAX } else { 0 }));
														v451 = v448;
														break 'b105;
													} else {
														v451 = splat(if v445 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v304 {
														(v453, v454, v455, v456) = (v237, 0u32, splat64(v444 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v457 = (v454 > 0u32);
																if v457 {
																	v466 = bsl_r(v453, splat(if ((v372 == 0u32)) { u32::MAX } else { 0 }), splat(if v457 { u32::MAX } else { 0 }));
																	v469 = v466;
																	break 'b118;
																} else {
																	v469 = splat(if v457 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v470 = v469;
																v471 = bic_r(v453, v470);
																v472 = (v454 == 1u32);
																if v472 {
																	v475 = bsl_r(v471, splat(if ((v372 != 2u32)) { u32::MAX } else { 0 }), splat(if v472 { u32::MAX } else { 0 }));
																	v478 = v475;
																	break 'b125;
																} else {
																	v478 = splat(if v472 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v481 = orr_r(v469, and_r(v478, v451));
																v482 = and_r(v453, v481);
																v483 = bic_r(v453, v482);
																v484 = bic_r(v483, v240);
																v485 = any(&v484);
																if v485 {
																	'b136: {
																		v488 = ((v454 as u64)).wrapping_mul(4u64);
																		v490 = (((v387.wrapping_add(v488) as u64)) as *const u32).read_unaligned();
																		if v485 {
																			v529 = v394.wrapping_add(v488);
																			v530 = (((v529 as u64)) as *const u32).read_unaligned();
																			if ((v490 < v530)) {
																				(v498, v499) = (v490, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																						v501 = (((v322 as u64)) as *const u32).read_unaligned();
																						v502 = (((v324 as u64)) as *const u32).read_unaligned();
																						v508 = v501.wrapping_add(v238.wrapping_mul(v502).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v498).wrapping_mul(128u32));
																						v509 = (fp as u64).wrapping_add(54272);
																						i84b6d2a421dac0d4(cx, fp.wrapping_add(57856), v484, a0, v238, v498, v64, v508);
																						core::ptr::copy((v412 as u64) as *const u8, (v509 as u64) as *mut u8, 88);
																						v512 = (fp as u64).wrapping_add(46336);
																						i85df6a295651c561(cx, fp.wrapping_add(57856), v484, v509, 4294967295u32);
																						core::ptr::copy((v416 as u64) as *const u8, (v512 as u64) as *mut u8, 248);
																						v515 = (fp as u64).wrapping_add(44288);
																						id586348c5f4f7791(cx, fp.wrapping_add(57856), v484, v512);
																						core::ptr::copy((v420 as u64) as *const u8, (v515 as u64) as *mut u8, 64);
																						core::ptr::copy((v515 as u64) as *const u8, (v422 as u64) as *mut u8, 64);
																						v519 = (((v422 as u64)) as *const u32).read_unaligned();
																						if ((v519 == 0u32)) {
																							v544 = 0u64;
																							break 'b146;
																						} else {
																							v537 = (fp as u64).wrapping_add(57904);
																							v538 = (((v537 as u64)) as *const u64).read_unaligned();
																							v539 = (fp as u64).wrapping_add(57912);
																							v540 = (((v539 as u64)) as *const u64).read_unaligned();
																							v542 = 8u64.wrapping_mul(v538.wrapping_add(v540));
																							v544 = v542;
																							break 'b146;
																						}
																					}
																					v546 = v499.wrapping_add(v544.wrapping_add(128u64));
																					if v485 {
																						v548 = v498.wrapping_add(1u32);
																						if v485 {
																							v551 = (((v529 as u64)) as *const u32).read_unaligned();
																							if ((v548 < v551)) {
																								(v498, v499) = (v548, v546);
																								continue 'l139;
																							} else {
																								v522 = v546;
																								break 'b136;
																							}
																						} else {
																							v522 = v546;
																							break 'b136;
																						}
																					} else {
																						v522 = v546;
																						break 'b136;
																					}
																				}
																			} else {
																				v522 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v522 = 0u64;
																			break 'b136;
																		}
																	}
																	v524 = lt64(splat64(v522 as u64), v455);
																	v525 = and_r(v484, v524);
																	v526 = bsl_w(v525, splat64(v522 as u64), v455);
																	v527 = bsl_r(v525, splat(v454 as u32), v456);
																	(v493, v494) = (v526, v527);
																	break 'b133;
																} else {
																	(v493, v494) = (v455, v456);
																	break 'b133;
																}
															}
															v495 = bic_r(v453, v240);
															v496 = any(&v495);
															if v496 {
																v557 = v454.wrapping_add(1u32);
																if v496 {
																	if ((v557 < 3u32)) {
																		(v453, v454, v455, v456) = (v495, v557, v493, v494);
																		continue 'l112;
																	} else {
																		v459 = v494;
																		break 'b113;
																	}
																} else {
																	v459 = v494;
																	break 'b113;
																}
															} else {
																v459 = v494;
																break 'b113;
															}
														}
													} else {
														v459 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v460 = bic_r(v237, v240);
												v461 = any(&v460);
												if v461 {
													core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v566 = (((v322 as u64)) as *const u32).read_unaligned();
													v567 = (((v324 as u64)) as *const u32).read_unaligned();
													v577 = (((v52.wrapping_add(((v566.wrapping_add(v238.wrapping_mul(v567).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v578 = (v577 != 0u32);
													v579 = clt_r(v459, splat(3u32 as u32));
													v580 = ceq_r(v459, splat(1u32 as u32));
													v586 = and_r(v579, ceq_r(and_r(and_r(v580, splat(if ((v372 != 2u32)) { u32::MAX } else { 0 })), splat(if v578 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v587 = and_r(v460, v586);
													v588 = any(&v587);
													if v588 {
														'b126: {
															v591 = (fp as u64).wrapping_add(43776);
															v594 = add64(splat64(v387 as u64), mul64(cat_w(v459, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v595 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v387 as u64))) as *const u32, v459.0[r], v587.0[r]) }]);
															core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
															v597 = (((v322 as u64)) as *const u32).read_unaligned();
															v598 = (((v324 as u64)) as *const u32).read_unaligned();
															v605 = (words1(add_r(splat(v597 as u32), mul_r(add_r(splat(v238.wrapping_mul(v598).wrapping_add(0u32).wrapping_mul(6u32) as u32), v595), splat(128u32 as u32))))[first(&v587) & 7] as u32);
															i738380096a4887aa(cx, fp.wrapping_add(73216), v587, v52, v605);
															core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
															i85df6a295651c561(cx, fp.wrapping_add(73216), v587, v332, 4294967295u32);
															core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
															id586348c5f4f7791(cx, fp.wrapping_add(73216), v587, v336);
															core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
															core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
															v613 = (fp as u64).wrapping_add(45824);
															core::ptr::copy((v344 as u64) as *const u8, (v613 as u64) as *mut u8, 64);
															core::ptr::copy((v613 as u64) as *const u8, (v591 as u64) as *mut u8, 64);
															v616 = (fp as u64).wrapping_add(47872);
															v617 = v580;
															v618 = bic_r(v587, v617);
															v619 = any(&v618);
															if v619 {
																v622 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v387 as u64))) as *const u32, v459.0[r], v618.0[r]) }]);
																v623 = add_r(v622, splat(1u32 as u32));
																core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																v625 = (((v322 as u64)) as *const u32).read_unaligned();
																v626 = (((v324 as u64)) as *const u32).read_unaligned();
																v633 = (words1(add_r(splat(v625 as u32), mul_r(add_r(splat(v238.wrapping_mul(v626).wrapping_add(0u32).wrapping_mul(6u32) as u32), v623), splat(128u32 as u32))))[first(&v618) & 7] as u32);
																i738380096a4887aa(cx, fp.wrapping_add(73216), v618, v52, v633);
																core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
																i85df6a295651c561(cx, fp.wrapping_add(73216), v618, v332, 4294967295u32);
																core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
																id586348c5f4f7791(cx, fp.wrapping_add(73216), v618, v336);
																core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
																core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
																v641 = (fp as u64).wrapping_add(49920);
																core::ptr::copy((v344 as u64) as *const u8, (v641 as u64) as *mut u8, 64);
																v643 = bsl_w(v618, splat64(v641 as u64), splat64(v591 as u64));
																v646 = v643;
																break 'b126;
															} else {
																v646 = splat64(v591 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v646); core::ptr::copy(f[first(&v587) & 7] as *const u8, (v616 as u64) as *mut u8, 64); }
														v649 = (words1(cne_r(v459, splat(1u32 as u32)))[first(&v587) & 7] != 0);
														v650 = i690f108a04510f03(cx, fp.wrapping_add(57856), v587, v591, v616, v649);
														v651 = i690f108a04510f03(cx, fp.wrapping_add(57856), v587, v319, v319, false);
														if ((v650 < v651)) {
															core::ptr::copy((v591 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
															core::ptr::copy((v616 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
															v657 = (words1(bsl_r(v618, splat(18u32 as u32), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v658 = bsl_r(v587, splat(v657 as u32), splat(0u32 as u32));
															v660 = ceq_r(v459, splat(0u32 as u32));
															v661 = bic_r(v587, v660);
															v663 = (words1(bsl_r(v661, splat(1u32 as u32), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v664 = bsl_r(v587, splat(v663 as u32), splat(0u32 as u32));
															v665 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v387 as u64))) as *const u32, v459.0[r], v587.0[r]) }]);
															v666 = bsl_r(v587, v665, splat(0u32 as u32));
															v667 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v387 as u64))) as *const u32, v459.0[r], v618.0[r]) }]);
															v670 = (words1(bsl_r(v618, add_r(v667, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v671 = bsl_r(v587, splat(v670 as u32), splat(0u32 as u32));
															(v428, v429, v430, v431, v432) = (v460, v658, v664, v666, v671);
															break 'b59;
														} else {
															(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v433 = any(&v428);
								if v433 {
									(((a1.wrapping_add(((v244.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v429)[last(&v428)] as u32));
									(((a1.wrapping_add(((v244.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v428)] as u32));
									v682 = v244.wrapping_add(8u32);
									v683 = (words1(v431)[first(&v428) & 7] as u32);
									v684 = i2ad4302e74654df3(cx, fp.wrapping_add(57856), v428, a1, v51, v682, v349, 0u32, v238, v683, 0u32, a2);
									v686 = ceq_r(v684, R([vdupq_n_u32(0); 1]));
									v687 = and_r(v428, v686);
									v688 = orr_r(v240, v687);
									v689 = bic_r(v428, v688);
									v690 = any(&v689);
									if v690 {
										'b100: {
											v693 = cne_r(v429, splat(0u32 as u32));
											v694 = v693;
											v695 = and_r(v689, v694);
											v696 = any(&v695);
											if v696 {
												v699 = v244.wrapping_add(72u32);
												v700 = (words1(v432)[first(&v695) & 7] as u32);
												v701 = i2ad4302e74654df3(cx, fp.wrapping_add(57856), v695, a1, v51, v699, v351, 0u32, v238, v700, 0u32, a2);
												v703 = bsl_r(v695, ceq_r(v701, R([vdupq_n_u32(0); 1])), v693);
												v706 = v703;
												break 'b100;
											} else {
												v706 = v693;
												break 'b100;
											}
										}
										v707 = v706;
										v708 = and_r(v689, v707);
										v709 = orr_r(v688, v708);
										(v253, v254, v255, v256) = (v709, v239, v370, v371);
										break 'b49;
									} else {
										(v253, v254, v255, v256) = (v688, v239, v370, v371);
										break 'b49;
									}
								} else {
									(v253, v254, v255, v256) = (v240, v239, v370, v371);
									break 'b49;
								}
							} else {
								(v253, v254, v255, v256) = (v240, v239, v241, v242);
								break 'b49;
							}
						}
					}
					v257 = bic_r(v237, v253);
					v258 = any(&v257);
					if v258 {
						v711 = v238.wrapping_add(1u32);
						if v258 {
							if ((v711 < v60)) {
								(v237, v238, v239, v240, v241, v242) = (v257, v711, v254, v253, v255, v256);
								continue 'l18;
							} else {
								v247 = v253;
								break 'b19;
							}
						} else {
							v247 = v253;
							break 'b19;
						}
					} else {
						v247 = v253;
						break 'b19;
					}
				}
			} else {
				v247 = v18;
				break 'b19;
			}
		}
		v248 = bic_r(v9, v247);
		v249 = any(&v248);
		if v249 {
			if v249 {
				if v74 {
					(v721, v722, v723) = (v248, 0u32, v247);
					'l62: loop {
						'b86: {
							v725 = v151.wrapping_add(v722.wrapping_mul(200u32));
							v726 = v725.wrapping_add(8u32);
							v727 = (fp as u64).wrapping_add(57856);
							if any(&v721) { core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104); }
							v729 = (fp as u64).wrapping_add(57904);
							v730 = (((base_on(&v721, (v729 as u64)) as u64)) as *const u32).read_unaligned();
							v731 = 2u32.wrapping_mul(v722);
							v734 = v730.wrapping_add(v731.wrapping_add(0u32).wrapping_mul(128u32));
							v735 = (fp as u64).wrapping_add(68352);
							i738380096a4887aa(cx, fp.wrapping_add(73216), v721, v52, v734);
							v737 = (fp as u64).wrapping_add(76800);
							if any(&v721) { core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88); }
							v739 = (fp as u64).wrapping_add(60416);
							i85df6a295651c561(cx, fp.wrapping_add(73216), v721, v735, 4294967295u32);
							v741 = (fp as u64).wrapping_add(88576);
							if any(&v721) { core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248); }
							v743 = (fp as u64).wrapping_add(58368);
							id586348c5f4f7791(cx, fp.wrapping_add(73216), v721, v739);
							v745 = (fp as u64).wrapping_add(86016);
							if any(&v721) { core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64); }
							v747 = (fp as u64).wrapping_add(71168);
							if any(&v721) { core::ptr::copy((v743 as u64) as *const u8, (v747 as u64) as *mut u8, 64); }
							v749 = (fp as u64).wrapping_add(13568);
							if any(&v721) { core::ptr::copy((v747 as u64) as *const u8, (v749 as u64) as *mut u8, 64); }
							v751 = ib6ae236d43957a12(cx, fp.wrapping_add(57856), v721, a1, v51, v726, v749, 1u32, v722, 0u32, 0u32, a2);
							if ((!v751)) {
								v758 = orr_r(v723, v721);
								v762 = v758;
								break 'b86;
							} else {
								v760 = any(&v721);
								if v760 {
									v766 = v725.wrapping_add(72u32);
									core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104);
									v768 = (((v729 as u64)) as *const u32).read_unaligned();
									i738380096a4887aa(cx, fp.wrapping_add(73216), v721, v52, v768.wrapping_add(v731.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88);
									i85df6a295651c561(cx, fp.wrapping_add(73216), v721, v735, 4294967295u32);
									core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248);
									id586348c5f4f7791(cx, fp.wrapping_add(73216), v721, v739);
									core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
									core::ptr::copy((v743 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
									v779 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v747 as u64) as *const u8, (v779 as u64) as *mut u8, 64);
									v781 = ib6ae236d43957a12(cx, fp.wrapping_add(57856), v721, a1, v51, v766, v779, 1u32, v722, 1u32, 0u32, a2);
									if ((!v781)) {
										v785 = orr_r(v723, v721);
										v762 = v785;
										break 'b86;
									} else {
										if v760 {
											v788 = v725.wrapping_add(136u32);
											v790 = v60.wrapping_add(v66).wrapping_add(v722);
											core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104);
											v792 = (fp as u64).wrapping_add(57896);
											v793 = (((v792 as u64)) as *const u32).read_unaligned();
											v794 = (fp as u64).wrapping_add(57952);
											v795 = (((v794 as u64)) as *const u32).read_unaligned();
											i738380096a4887aa(cx, fp.wrapping_add(73216), v721, v52, v793.wrapping_add(v790.wrapping_mul(v795).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88);
											i85df6a295651c561(cx, fp.wrapping_add(73216), v721, v735, 4294967295u32);
											core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248);
											id586348c5f4f7791(cx, fp.wrapping_add(73216), v721, v739);
											core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
											core::ptr::copy((v743 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
											v809 = (fp as u64).wrapping_add(17664);
											core::ptr::copy((v747 as u64) as *const u8, (v809 as u64) as *mut u8, 64);
											v811 = ib6ae236d43957a12(cx, fp.wrapping_add(57856), v721, a1, v51, v788, v809, 0u32, v790, 0u32, 0u32, a2);
											if ((!v811)) {
												v815 = orr_r(v723, v721);
												v762 = v815;
												break 'b86;
											} else {
												v762 = v723;
												break 'b86;
											}
										} else {
											v762 = v723;
											break 'b86;
										}
									}
								} else {
									v762 = v723;
									break 'b86;
								}
							}
						}
						v763 = bic_r(v721, v762);
						v764 = any(&v763);
						if v764 {
							v818 = v722.wrapping_add(1u32);
							if v764 {
								if ((v818 < v56)) {
									(v721, v722, v723) = (v763, v818, v762);
									continue 'l62;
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

/// `state_layers`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie044c196f5ae1885(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v16: R<1>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v54: R<1>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(a1 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = cne_r(v12, splat(4294967295u32 as u32));
				v21 = and_r(v18, clt_r(v13, splat(65u32 as u32)));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v27 = bsl_r(v22, add_r(v13, splat(1u32 as u32)), v13);
						v30 = add64(a2, mul64(cat_w(v13, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
						v31 = fla((fp as u64).wrapping_add(6656), 80);
						v32 = (l64(a0)[first(&v22) & 7] as u64);
						v34 = eq64(a0, splat64(v32 as u64));
						v35 = bic_r(v22, v34);
						v36 = any(&v35);
						if v36 {
							icf935a467d784e4e(cx, fp.wrapping_add(9728), v22, a0, v12);
							v40 = fla((fp as u64).wrapping_add(18432), 80);
							cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(18432), &v22, 80);
							break 'b9;
						} else {
							i835d92126de305a2(cx, fp.wrapping_add(9728), v22, v32, v12);
							v44 = fla((fp as u64).wrapping_add(18432), 80);
							cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(18432), &v22, 80);
							break 'b9;
						}
					}
					cpy(l64(v30), at((fp as u64).wrapping_add(6656), iota(0), 80), &v22, 80);
					if v23 {
						v54 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v27, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), splat64(52u64 as u64)), v22);
						(v11, v12, v13) = (v22, v54, v27);
						continue 'l1;
					} else {
						v16 = v27;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `merge_segments_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie06f70a93f0ff9c6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(38912), v5);
	v51 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i1589d6829c219f01(cx, fp.wrapping_add(38912), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i31c96e1c255d59d3(cx, fp.wrapping_add(38912), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				icb147acc183b4abf(cx, fp.wrapping_add(38912), v97, v48, v62, v65, false);
				v103 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = i3da52405010071fc(cx, fp.wrapping_add(38912), v97, v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				id73a473afb4cb312(cx, fp.wrapping_add(38912), v97, v111, v107);
				v114 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = i3da52405010071fc(cx, fp.wrapping_add(38912), v97, v48, v117);
				i66e4ef135071b01f(cx, fp.wrapping_add(38912), v97, v100, v108, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

