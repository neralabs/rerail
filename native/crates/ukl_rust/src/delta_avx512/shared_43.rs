//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_join_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92bca78e8b6c3a2d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v56: u32;
	let mut v60: u64;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v195: bool;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: R<1>;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v250: R<1>;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u64;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v278: u32;
	let mut v279: u64;
	let mut v280: u64;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v295: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v310: u32;
	let mut v311: u64;
	let mut v312: u64;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v322: R<1>;
	v14 = k;
	v56 = 0u32;
	v60 = 0u64;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(16u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v14, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v107 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v108 = (v107 != 0u32);
					if v108 {
						v123 = splat(if v108 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v121 = bsl_r(v103, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
						v123 = v121;
						break 'b8;
					}
				}
				v124 = bsl_r(v103, v123, v101);
				v111 = v124;
				break 'b7;
			} else {
				v111 = v101;
				break 'b7;
			}
		}
		v112 = v111;
		v113 = and_r(v14, v112);
		v114 = bic_r(v14, v113);
		v115 = any(&v114);
		if v115 {
			v127 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v114, v67, v127);
			v130 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v114, v67, v130);
			v133 = (((v131.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v137 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v133 as u32), v95), splat(3u32 as u32))));
			v140 = ld_u32((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v114, v137), 1);
			v141 = (((v84 as u64)) as *const u32).read_unaligned();
			v144 = cne_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v140.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
			v145 = and_r(v114, v144);
			v146 = orr_r(v113, v145);
			v147 = bic_r(v114, v146);
			v148 = any(&v147);
			if v148 {
				v151 = v81.wrapping_add(20u64);
				v152 = (((v151 as u64)) as *const u32).read_unaligned();
				v153 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v147, v67, v152);
				v154 = i851cf85990411c7e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v147, v128, v153, v131, v95, v141, 2u32);
				v156 = ceq_r(v154, splat(4294967295u32 as u32));
				v157 = and_r(v147, v156);
				v158 = orr_r(v146, v157);
				v159 = bic_r(v147, v158);
				v160 = any(&v159);
				if v160 {
					'b17: {
						v163 = (cx.fp as u64).wrapping_add(21248);
						v164 = v81.wrapping_add(24u64);
						v165 = (((v164 as u64)) as *const u32).read_unaligned();
						v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v165);
						v168 = (((v81.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v168);
						v171 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v173 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v175 = (((v81.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v176 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v175);
						v177 = (cx.fp as u64).wrapping_add(23040);
						idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v81, v166, v169, 8u32, v171, v173, v176);
						v179 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v179 as u64) as *const u8, (v177 as u64) as *mut u8, 56);
						core::ptr::copy((v177 as u64) as *const u8, (v163 as u64) as *mut u8, 56);
						v182 = ie5978937455a7d8a(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v128, v131, v95, v141);
						v183 = v182;
						v184 = and_r(v159, v183);
						v185 = bic_r(v159, v183);
						v186 = any(&v184);
						if v186 {
							v190 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v191 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v184, v67, v190);
							v194 = v191;
							break 'b17;
						} else {
							v194 = v60;
							break 'b17;
						}
					}
					'b20: {
						v195 = any(&v185);
						if v195 {
							v198 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v199 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v185, v67, v198);
							v200 = bsl_w(v185, splat64(v199 as u64), splat64(v194 as u64));
							v203 = v200;
							break 'b20;
						} else {
							v203 = splat64(v194 as u64);
							break 'b20;
						}
					}
					v204 = and_r(v140, splat(268435455u32 as u32));
					v205 = v81.wrapping_add(8u64);
					v206 = (((v205 as u64)) as *const u32).read_unaligned();
					v207 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v206);
					v208 = v81.wrapping_add(12u64);
					v209 = (((v208 as u64)) as *const u32).read_unaligned();
					v210 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v209);
					v211 = (((v151 as u64)) as *const u32).read_unaligned();
					v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v211);
					v213 = (((v164 as u64)) as *const u32).read_unaligned();
					v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v213);
					v215 = i4ebc167873e52c17(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v128, v207, v210, v212, v214, v163, v131, v95, v154, 2u32);
					v216 = (((v205 as u64)) as *const u32).read_unaligned();
					v217 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v216);
					v218 = (((v208 as u64)) as *const u32).read_unaligned();
					v219 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v218);
					v220 = (((v151 as u64)) as *const u32).read_unaligned();
					v221 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v220);
					v222 = (((v164 as u64)) as *const u32).read_unaligned();
					v223 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v222);
					v224 = ic2b609f8c35a8ce2(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, splat64(v67 as u64), splat64(v128 as u64), splat64(v217 as u64), splat64(v219 as u64), splat64(v221 as u64), splat64(v223 as u64), splat64(v163 as u64), splat64(v131 as u64), v95, v154, 2u32, v203, v204);
					v225 = add_r(v204, v224);
					(v227, v228) = (v159, v225);
					'l21: loop {
						'b26: {
							v229 = any(&v227);
							if v229 {
								v240 = clt_r(v228, add_r(v204, v215));
								v241 = and_r(v227, v240);
								v242 = any(&v241);
								if v242 {
									ie5dbecbf21aba421(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v241, v203, v228);
									v246 = bic_r(v241, v158);
									v247 = any(&v246);
									if v247 {
										v250 = add_r(v228, splat(1u32 as u32));
										(v227, v228) = (v246, v250);
										continue 'l21;
									} else {
										break 'b26;
									}
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						'b33: {
							v231 = ceq_r(v182, R([vdupq_n_u32(0); 1]));
							v233 = and_r(v231, cne_r(v224, splat(0u32 as u32)));
							v234 = v233;
							v235 = and_r(v159, v234);
							v236 = any(&v235);
							if v236 {
								v253 = (((v164 as u64)) as *const u32).read_unaligned();
								v254 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v235, v67, v253);
								v255 = v254.wrapping_add(328u64);
								v256 = { let a = [(v255 as u64); 16]; let xs = words1(v224); let ys = [0; 16]; let b = bits(&v235); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v259 = clt_r(add_r(v256, v224), v256);
								v260 = and_r(v235, v259);
								v261 = any(&v260);
								if v261 {
									{ let b = bits(&v260); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v255.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b33;
								} else {
									break 'b33;
								}
							} else {
								break 'b33;
							}
						}
						'b36: {
							if v236 {
								v269 = ifd3ec5ccbe345715(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v235, v128, v154);
								v270 = bsl_r(v235, v269, v233);
								v273 = v270;
								break 'b36;
							} else {
								v273 = v233;
								break 'b36;
							}
						}
						'b41: {
							v274 = v273;
							v275 = and_r(v159, v274);
							v276 = any(&v275);
							if v276 {
								v278 = (((v164 as u64)) as *const u32).read_unaligned();
								v279 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v275, v67, v278);
								v280 = v279.wrapping_add(376u64);
								v281 = { let a = [(v280 as u64); 16]; let xs = words1(v224); let ys = [0; 16]; let b = bits(&v275); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v284 = clt_r(add_r(v281, v224), v281);
								v285 = and_r(v275, v284);
								v286 = any(&v285);
								if v286 {
									{ let b = bits(&v285); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v280.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b41;
								} else {
									break 'b41;
								}
							} else {
								break 'b41;
							}
						}
						'b44: {
							v289 = v231;
							v290 = and_r(v159, v289);
							v291 = bic_r(v159, v289);
							v292 = any(&v290);
							if v292 {
								v298 = (((v151 as u64)) as *const u32).read_unaligned();
								v299 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v290, v67, v298);
								v300 = i1da925f969531361(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v290, v67, v128, v299, v163, v131, v95, v154);
								v303 = v300;
								break 'b44;
							} else {
								v303 = splat(v56 as u32);
								break 'b44;
							}
						}
						v304 = bsl_r(v291, splat(0u32 as u32), v303);
						v306 = cne_r(v304, splat(0u32 as u32));
						v307 = and_r(v159, v306);
						v308 = any(&v307);
						if v308 {
							v310 = (((v164 as u64)) as *const u32).read_unaligned();
							v311 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v307, v67, v310);
							v312 = v311.wrapping_add(336u64);
							v313 = { let a = [(v312 as u64); 16]; let xs = words1(v304); let ys = [0; 16]; let b = bits(&v307); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v316 = clt_r(add_r(v313, v304), v313);
							v317 = and_r(v307, v316);
							v318 = any(&v317);
							if v318 {
								{ let b = bits(&v317); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v312.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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

/// `order_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92e8e6f6864e3f4b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v5, v95);
		v97 = bic_r(v5, v96);
		v98 = any(&v97);
		if v98 {
			v109 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i7367e191216e20ee(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v50, v64, v67);
			v111 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v97, 144);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
			v116 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
			v118 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v50, v118);
			v120 = v119.wrapping_add(352u64);
			(((v120 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v116, splat(384u32 as u32)), R([vdupq_n_u32(0); 1])))[last(&v97)] as u64));
			v124 = (((cx.fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v97) as u64 * 144)) as *const u32).read_unaligned();
			ie74f866316a18164(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v119, v124);
			return ;
		} else {
			return ;
		}
	}
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92ea8150de26cdac(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: i32;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	'b5: {
		v3 = k;
		v13 = 0i32;
		v14 = 0u32;
		v15 = i4f8eb73c2c32f7cb(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v17 = ceq_r(v15, R([vdupq_n_u32(0); 1]));
		v18 = and_r(v3, v17);
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a3, splat64(60u64 as u64));
				v23 = lda_u32(v22, v19);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v19, v25);
				v27 = any(&v26);
				if v27 {
					v32 = lda_u32(v22, v26);
					v33 = i5e2660cf6a2f40ae(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a3, a4, v32);
					v34 = bsl_w(v26, v33, splat64((0i64 as i64) as u64));
					v37 = v34;
					break 'b6;
				} else {
					v37 = splat64((0i64 as i64) as u64);
					break 'b6;
				}
			}
			(v39, v40, v41, v42, v43) = (v19, a1, splat(v14 as u32), splat(if false { u32::MAX } else { 0 }), v18);
			'l7: loop {
				'b12: {
					v44 = any(&v39);
					if v44 {
						v50 = cne_r(v40, a2);
						v51 = and_r(v39, v50);
						v52 = any(&v51);
						if v52 {
							'b15: {
								v55 = fla((cx.fp as u64).wrapping_add(9472), 80);
								v56 = fla((cx.fp as u64).wrapping_add(12032), 80);
								v57 = (l64(a0)[first(&v51) & 15] as u64);
								v59 = eq64(a0, splat64(v57 as u64));
								v60 = bic_r(v51, v59);
								v61 = any(&v60);
								if v61 {
									i7a2a601ad31142fc(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v51, a0, v40);
									v65 = fla((cx.fp as u64).wrapping_add(24064), 80);
									cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v51, 80);
									break 'b15;
								} else {
									i087d32066042467e(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v51, v57, v40);
									v69 = fla((cx.fp as u64).wrapping_add(24064), 80);
									cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v51, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v51, 80);
								v74 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v75 = bsl_r(v51, v74, v41);
								v76 = fla((cx.fp as u64).wrapping_add(15360), 80);
								cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(9472), &v51, 80);
								v78 = fla((cx.fp as u64).wrapping_add(15424), 80);
								v79 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v80 = v79;
								v81 = and_r(v51, v80);
								v82 = bic_r(v51, v80);
								v83 = any(&v81);
								if v83 {
									v85 = ia54dff56aac2862f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v81, v76, a3, a4);
									v87 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v85.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v90 = v87;
									break 'b18;
								} else {
									v90 = splat(v13 as u32);
									break 'b18;
								}
							}
							'b21: {
								v91 = any(&v82);
								if v91 {
									v93 = i1e602e2f5c1c20f6(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v82, v76, v37, a4);
									v95 = bsl_r(v82, and_r(v93, splat(1)), v90);
									v98 = v95;
									break 'b21;
								} else {
									v98 = v90;
									break 'b21;
								}
							}
							v100 = cne_r(v98, R([vdupq_n_u32(0); 1]));
							v101 = and_r(v51, v100);
							v102 = bsl_r(v101, splat(if false { u32::MAX } else { 0 }), v42);
							v103 = orr_r(v43, v101);
							v104 = bic_r(v51, v103);
							v105 = bsl_r(v104, v75, v40);
							(v39, v40, v41, v42, v43) = (v104, v105, v75, v102, v103);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v46 = bic_r(v19, v43);
				v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v42);
				v30 = v47;
				break 'b5;
			}
		} else {
			v30 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v30;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i931d9b60e741eafb(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v17: u8;
	let mut v18: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v46: u64;
	let mut v49: u64;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v11 = 0u64;
	(v13, v14, v15, v16) = (0u32, 0u64, v5, v11);
	'l1: loop {
		'b4: {
			v17 = i4d0672715c7f1fdb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v18 = (v17 as u32);
			v20 = (((v18 & 127u32)) as u64);
			v23 = (v14 | v20.wrapping_shl(((v13 as u64)) as u32));
			if ((((v18 & 128u32)) == 0u32)) {
				v28 = orr_r(v15, v2);
				(v31, v32) = (v28, v23);
				break 'b4;
			} else {
				(v31, v32) = (v15, v16);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v2, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v13.wrapping_add(7u32);
				if v34 {
					if ((v36 < 64u32)) {
						(v13, v14, v15, v16) = (v36, v23, v31, v32);
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		'b14: {
			if v34 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v46 = if any(&v33) { 0u64 } else { v32 };
				v49 = v46;
				break 'b14;
			} else {
				v49 = v32;
				break 'b14;
			}
		}
		return v49;
	}
}

/// `enc_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93273a3e1bc5324b(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v12: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v46: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v57: u32;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v198: R<1>;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v201: R<2>;
	let mut v205: u64;
	let mut v73: bool;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v233: R<1>;
	let mut v234: u32;
	let mut v81: R<1>;
	let mut v92: bool;
	let mut v235: bool;
	let mut v87: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v252: R<1>;
	let mut v253: u32;
	let mut v109: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v243: R<1>;
	let mut v254: bool;
	let mut v115: u32;
	let mut v122: bool;
	let mut v249: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v271: R<1>;
	let mut v272: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v262: R<1>;
	let mut v273: bool;
	let mut v135: u32;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v268: u32;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v298: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v283: R<1>;
	let mut v287: R<1>;
	let mut v307: R<1>;
	let mut v308: u32;
	let mut v153: bool;
	let mut v304: u32;
	let mut v309: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v181: u32;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v337: R<1>;
	let mut v338: u32;
	let mut v172: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v319: R<2>;
	let mut v321: u64;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v339: bool;
	let mut v178: u32;
	let mut v334: u32;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: u32;
	let mut v359: R<1>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v341: R<1>;
	let mut v349: R<1>;
	let mut v369: u32;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v3);
		v31 = lda_u32(add64(v29, splat64(0u64 as u64)), v3);
		v33 = cgt_r(v31, splat(1u32 as u32));
		v34 = bic_r(v3, v33);
		v35 = bsl_r(v34, splat(1u32 as u32), v31);
		v36 = lda_u64(v28, v3);
		v38 = lda_u32(add64(v36, splat64(12u64 as u64)), v3);
		v40 = ceq_r(v38, splat(2u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v46 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v46 > 1u32)) {
					v57 = v46;
					break 'b6;
				} else {
					v57 = 1u32;
					break 'b6;
				}
			}
			v58 = ieb815fd498de775a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, v59, 4u32);
			v61 = ceq_r(v58, splat(4294967295u32 as u32));
			v64 = orr_r(v61, ceq_r(v60, splat(4294967295u32 as u32)));
			v65 = and_r(v41, v64);
			v66 = bic_r(v41, v65);
			v67 = any(&v66);
			if v67 {
				(v71, v72) = (v66, 0u32);
				'l14: loop {
					'b22: {
						v73 = any(&v71);
						if v73 {
							v76 = splat(if ((v72 < 16u32)) { u32::MAX } else { 0 });
							v77 = and_r(v71, v76);
							v78 = any(&v77);
							if v78 {
								v81 = add_r(v58, splat(v72 as u32));
								{ let i = words1(v81); stj_u32(v77, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v78 {
									v87 = v72.wrapping_add(4u32);
									(v71, v72) = (v77, v87);
									continue 'l14;
								} else {
									(v90, v91) = (v66, 0u32);
									break 'b22;
								}
							} else {
								(v90, v91) = (v66, 0u32);
								break 'b22;
							}
						} else {
							(v90, v91) = (v66, 0u32);
							break 'b22;
						}
					}
					'l22: loop {
						'b32: {
							v92 = any(&v90);
							if v92 {
								v104 = clt_r(splat(v91 as u32), v59);
								v105 = and_r(v90, v104);
								v106 = any(&v105);
								if v106 {
									v109 = add_r(v60, splat(v91 as u32));
									{ let i = words1(v109); stj_u32(v105, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v106 {
										v115 = v91.wrapping_add(4u32);
										(v90, v91) = (v105, v115);
										continue 'l22;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
						v94 = add_r(v58, splat(0u32 as u32));
						{ let i = words1(v94); stj_u32(v66, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v98 = add_r(v58, splat(4u32 as u32));
						{ let i = words1(v98); stj_u32(v66, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v118, v119, v120, v121) = (v66, 0u32, splat(4294967295u32 as u32), v65);
						'l38: loop {
							'b50: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v31);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										'b63: {
											v135 = v119.wrapping_mul(24u32);
											v136 = add_r(v60, splat(v135 as u32));
											v137 = 64u32.wrapping_mul(v57);
											v138 = ieb815fd498de775a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v131, a3, 1u32, v137, 8u32);
											v140 = ceq_r(v138, splat(4294967295u32 as u32));
											v141 = and_r(v131, v140);
											v142 = bsl_r(v141, splat(4294967295u32 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v131, v143);
											v145 = any(&v144);
											if v145 {
												(v151, v152) = (v144, 0u32);
												'l62: loop {
													'b75: {
														v153 = any(&v151);
														if v153 {
															v167 = splat(if ((v152 < v137)) { u32::MAX } else { 0 });
															v168 = and_r(v151, v167);
															v169 = any(&v168);
															if v169 {
																v172 = add_r(v138, splat(v152 as u32));
																{ let i = words1(v172); stj_u32(v168, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v169 {
																	v178 = v152.wrapping_add(4u32);
																	(v151, v152) = (v168, v178);
																	continue 'l62;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v155 = add_r(v136, splat(0u32 as u32));
													{ let i = words1(v155); stj_u32(v144, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v159 = add_r(v136, splat(8u32 as u32));
													{ let i = words1(v159); stj_u32(v144, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v144, a1, add_r(v136, splat(16u32 as u32)), v138, v46, 8u32);
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										if v145 {
											v181 = v119.wrapping_add(1u32);
											(v118, v119, v120, v121) = (v144, v181, v142, v143);
											continue 'l38;
										} else {
											(v124, v125) = (v143, v142);
											break 'b50;
										}
									} else {
										(v124, v125) = (v121, v120);
										break 'b50;
									}
								} else {
									(v124, v125) = (v121, v120);
									break 'b50;
								}
							}
							v126 = bic_r(v66, v124);
							v127 = any(&v126);
							if v127 {
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v126, a1, add_r(v58, splat(8u32 as u32)), v60, v31, 4u32);
								v186 = bsl_r(v126, v58, v125);
								v187 = orr_r(v124, v126);
								(v50, v51) = (v187, v186);
								break 'b5;
							} else {
								(v50, v51) = (v124, v125);
								break 'b5;
							}
						}
					}
				}
			} else {
				(v50, v51) = (v65, splat(4294967295u32 as u32));
				break 'b5;
			}
		} else {
			(v50, v51) = (v8, splat(v12 as u32));
			break 'b5;
		}
	}
	'b13: {
		v52 = bic_r(v3, v50);
		v53 = any(&v52);
		if v53 {
			'b15: {
				v190 = fla((cx.fp as u64).wrapping_add(8448), 216);
				v191 = (l64(a0)[first(&v52) & 15] as u64);
				v193 = eq64(a0, splat64(v191 as u64));
				v194 = bic_r(v52, v193);
				v195 = any(&v194);
				if v195 {
					id15639531d294f56(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a0);
					v201 = fla((cx.fp as u64).wrapping_add(33280), 216);
					cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(33280), &v52, 216);
					break 'b15;
				} else {
					i75a994a4a26ba549(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, v191);
					v205 = (cx.fp as u64).wrapping_add(33280);
					cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 216), [(v205 as u64); 16], &v52, 216);
					break 'b15;
				}
			}
			v209 = ld_u32(((cx.fp as u64).wrapping_add(8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v211 = cgt_r(v209, splat(1u32 as u32));
			v212 = bic_r(v52, v211);
			v213 = bsl_r(v212, splat(1u32 as u32), v209);
			v214 = ieb815fd498de775a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, 112u32, 8u32);
			v215 = mul_r(splat(136u32 as u32), v35);
			v216 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v215, 8u32);
			v217 = mul_r(splat(200u32 as u32), v213);
			v218 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v217, 8u32);
			v219 = ceq_r(v214, splat(4294967295u32 as u32));
			v221 = orr_r(v219, ceq_r(v216, splat(4294967295u32 as u32)));
			v224 = orr_r(v221, ceq_r(v218, splat(4294967295u32 as u32)));
			v225 = and_r(v52, v224);
			v226 = bsl_r(v225, splat(4294967295u32 as u32), v51);
			v227 = orr_r(v50, v225);
			v228 = bic_r(v52, v227);
			v229 = any(&v228);
			if v229 {
				(v233, v234) = (v228, 0u32);
				'l23: loop {
					'b35: {
						v235 = any(&v233);
						if v235 {
							v238 = splat(if ((v234 < 112u32)) { u32::MAX } else { 0 });
							v239 = and_r(v233, v238);
							v240 = any(&v239);
							if v240 {
								v243 = add_r(v214, splat(v234 as u32));
								{ let i = words1(v243); stj_u32(v239, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v240 {
									v249 = v234.wrapping_add(4u32);
									(v233, v234) = (v239, v249);
									continue 'l23;
								} else {
									(v252, v253) = (v228, 0u32);
									break 'b35;
								}
							} else {
								(v252, v253) = (v228, 0u32);
								break 'b35;
							}
						} else {
							(v252, v253) = (v228, 0u32);
							break 'b35;
						}
					}
					'l35: loop {
						'b47: {
							v254 = any(&v252);
							if v254 {
								v257 = clt_r(splat(v253 as u32), v215);
								v258 = and_r(v252, v257);
								v259 = any(&v258);
								if v259 {
									v262 = add_r(v216, splat(v253 as u32));
									{ let i = words1(v262); stj_u32(v258, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v259 {
										v268 = v253.wrapping_add(4u32);
										(v252, v253) = (v258, v268);
										continue 'l35;
									} else {
										(v271, v272) = (v228, 0u32);
										break 'b47;
									}
								} else {
									(v271, v272) = (v228, 0u32);
									break 'b47;
								}
							} else {
								(v271, v272) = (v228, 0u32);
								break 'b47;
							}
						}
						'l47: loop {
							'b61: {
								v273 = any(&v271);
								if v273 {
									v293 = clt_r(splat(v272 as u32), v217);
									v294 = and_r(v271, v293);
									v295 = any(&v294);
									if v295 {
										v298 = add_r(v218, splat(v272 as u32));
										{ let i = words1(v298); stj_u32(v294, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v295 {
											v304 = v272.wrapping_add(4u32);
											(v271, v272) = (v294, v304);
											continue 'l47;
										} else {
											break 'b61;
										}
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							}
							v276 = clt_r(v31, splat(8u32 as u32));
							v277 = bic_r(v228, v276);
							v278 = bsl_r(v277, splat(8u32 as u32), v31);
							v279 = add_r(v214, splat(0u32 as u32));
							{ let i = words1(v279); stj_u32(v228, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v283 = add_r(v214, splat(4u32 as u32));
							{ let i = words1(v283); stj_u32(v228, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v287 = add_r(v214, splat(8u32 as u32));
							{ let i = words1(v287); stj_u32(v228, v278, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							(v307, v308) = (v228, 0u32);
							'l66: loop {
								'b78: {
									v309 = any(&v307);
									if v309 {
										v312 = clt_r(splat(v308 as u32), v278);
										v313 = and_r(v307, v312);
										v314 = any(&v313);
										if v314 {
											v319 = add64(add64(splat64(a1 as u64), cat_w(v214, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
											v321 = (2u32.wrapping_mul(v308) as u64);
											v322 = add64(v319, splat64(v321 as u64));
											v323 = lda_u64(v28, v313);
											v327 = lda_u8(add64(v323, splat64(((48u32.wrapping_add(v308) as u64)) as u64)), v313);
											{ let i = words1(v214); stj_u16(v313, v327, |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v321 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v330 = bic_r(v313, v227);
											v331 = any(&v330);
											if v331 {
												v334 = v308.wrapping_add(1u32);
												(v307, v308) = (v330, v334);
												continue 'l66;
											} else {
												(v337, v338) = (v228, 0u32);
												break 'b78;
											}
										} else {
											(v337, v338) = (v228, 0u32);
											break 'b78;
										}
									} else {
										(v337, v338) = (v228, 0u32);
										break 'b78;
									}
								}
								'l78: loop {
									'b87: {
										v339 = any(&v337);
										if v339 {
											v352 = clt_r(splat(v338 as u32), v209);
											v353 = and_r(v337, v352);
											v354 = any(&v353);
											if v354 {
												v357 = v338.wrapping_mul(200u32);
												v359 = add_r(add_r(v218, splat(v357 as u32)), splat(0u32 as u32));
												v361 = add64(splat64(a1 as u64), cat_w(v359, R([vdupq_n_u32(0); 1])));
												v362 = lda_u64(v28, v353);
												v363 = i7416af8404aff6dd(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v353, v362, splat(v338 as u32));
												{ let i = words1(v359); stj_u32(v353, v363, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v365 = bic_r(v353, v227);
												v366 = any(&v365);
												if v366 {
													v369 = v338.wrapping_add(1u32);
													(v337, v338) = (v365, v369);
													continue 'l78;
												} else {
													break 'b87;
												}
											} else {
												break 'b87;
											}
										} else {
											break 'b87;
										}
									}
									v341 = add_r(v214, splat(12u32 as u32));
									{ let i = words1(v341); stj_u32(v228, v209, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v228, a1, add_r(v214, splat(32u32 as u32)), v216, v31, 8u32);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v228, a1, add_r(v214, splat(40u32 as u32)), v218, v209, 8u32);
									v349 = bsl_r(v228, v214, v226);
									v198 = v349;
									break 'b13;
								}
							}
						}
					}
				}
			} else {
				v198 = v226;
				break 'b13;
			}
		} else {
			v198 = v51;
			break 'b13;
		}
	}
	return v198;
}

/// `delta_guard`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93630b378e44b920(cx: Cx) {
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<1>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as u64);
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
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	if850e458f745401d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v61);
	return;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i936bc77f71cc0b9b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: u32) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v21: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v47: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v12, v13) = (0u32, 0u64);
			'l3: loop {
				v14 = (v12 as u64);
				v18 = (v13 | v14.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32));
				v19 = any(&v1);
				if v19 {
					v47 = v12.wrapping_add(1u32);
					if v19 {
						if ((v47 < a4)) {
							(v12, v13) = (v47, v18);
							continue 'l3;
						} else {
							v21 = v18;
							break 'b4;
						}
					} else {
						v21 = v18;
						break 'b4;
					}
				} else {
					v21 = v18;
					break 'b4;
				}
			}
		} else {
			v21 = 0u64;
			break 'b4;
		}
	}
	v22 = fla((cx.fp as u64).wrapping_add(37632), 368);
	v23 = fla((cx.fp as u64).wrapping_add(49408), 368);
	ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1, a0, a1);
	v25 = fla((cx.fp as u64).wrapping_add(91136), 368);
	cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(91136), &v1, 368);
	cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49408), &v1, 368);
	v28 = fla((cx.fp as u64).wrapping_add(37936), 368);
	{ let i = words1(iota(0)); stj_u32(v1, splat(a4 as u32), |j| (((cx.fp as u64).wrapping_add(37936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(37808), 368);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(37808)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(37928), 368);
	{ let i = words1(iota(0)); stj_u32(v1, a3, |j| (((cx.fp as u64).wrapping_add(37928)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(37912), 368);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v21 as u64), |j| (((cx.fp as u64).wrapping_add(37912)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(37920), 368);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v21 as u64), |j| (((cx.fp as u64).wrapping_add(37920)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(61440), 368);
	cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(37632), &v1, 368);
	v40 = fla((cx.fp as u64).wrapping_add(6912), 368);
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(61440), &v1, 368);
	v42 = fla((cx.fp as u64).wrapping_add(18944), 368);
	cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(6912), &v1, 368);
	return ;
}

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i936c967d1b96efc0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: u64;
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
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
			if v53 {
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
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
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
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i937a855fd227688f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v27: R<1>;
	let mut v58: R<1>;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: R<1>;
	let mut v121: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v144: R<1>;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: u64;
	let mut v157: u64;
	let mut v160: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u32;
	let mut v171: R<1>;
	let mut v172: u32;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v182: u32;
	let mut v185: u32;
	let mut v189: u32;
	let mut v193: u32;
	let mut v194: bool;
	let mut v245: bool;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v295: R<1>;
	let mut v296: u32;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v254: u32;
	let mut v257: u64;
	let mut v258: u32;
	let mut v260: bool;
	let mut v297: bool;
	let mut v210: u32;
	let mut v214: u32;
	let mut v215: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v221: R<1>;
	let mut v265: u32;
	let mut v270: u32;
	let mut v274: u32;
	let mut v275: bool;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v345: R<1>;
	let mut v346: u32;
	let mut v233: bool;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v224: u64;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: u32;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v306: u32;
	let mut v310: u32;
	let mut v311: bool;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v317: u32;
	let mut v319: bool;
	let mut v347: bool;
	let mut v238: R<1>;
	let mut v240: u32;
	let mut v284: u32;
	let mut v322: bool;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v380: R<1>;
	let mut v381: u32;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v356: u32;
	let mut v360: u32;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v387: bool;
	let mut v292: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v402: u32;
	let mut v405: u32;
	let mut v409: u32;
	let mut v413: u32;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v342: u32;
	let mut v377: u32;
	let mut v422: bool;
	let mut v433: R<1>;
	let mut v434: u32;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v558: R<1>;
	let mut v561: R<1>;
	let mut v562: u32;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v440: bool;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v575: bool;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v550: u32;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v453: u32;
	let mut v457: u32;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v471: u32;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v477: u32;
	let mut v592: u32;
	let mut v595: u32;
	let mut v599: u32;
	let mut v603: u32;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v611: R<1>;
	let mut v612: u64;
	let mut v614: u32;
	let mut v615: u64;
	let mut v617: u64;
	let mut v619: i64;
	let mut v620: i32;
	let mut v622: u32;
	let mut v625: i64;
	let mut v626: u32;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v931: u64;
	let mut v932: u32;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: bool;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v650: bool;
	let mut v664: R<1>;
	let mut v665: u32;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v973: u64;
	let mut v975: u32;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: bool;
	let mut v547: u32;
	let mut v498: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v674: bool;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v983: u64;
	let mut v506: bool;
	let mut v509: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v928: u32;
	let mut v523: u32;
	let mut v527: u32;
	let mut v528: bool;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v534: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v682: u32;
	let mut v687: u32;
	let mut v691: u32;
	let mut v692: u32;
	let mut v696: u32;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v710: u32;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v716: u32;
	let mut v540: bool;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v545: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v738: u64;
	let mut v739: u32;
	let mut v742: R<1>;
	let mut v743: u32;
	let mut v744: R<1>;
	let mut v925: u32;
	let mut v745: bool;
	let mut v773: bool;
	let mut v747: R<1>;
	let mut v777: R<1>;
	let mut v780: R<1>;
	let mut v748: R<1>;
	let mut v753: R<1>;
	let mut v754: bool;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v762: u64;
	let mut v763: u32;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: u32;
	let mut v768: R<1>;
	let mut v769: u32;
	let mut v771: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: bool;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v785: bool;
	let mut v888: R<1>;
	let mut v889: u32;
	let mut v890: R<1>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v832: bool;
	let mut v793: u32;
	let mut v795: R<1>;
	let mut v798: R<1>;
	let mut v891: bool;
	let mut v837: u32;
	let mut v838: u32;
	let mut v839: bool;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: bool;
	let mut v845: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: bool;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: bool;
	let mut v893: R<1>;
	let mut v851: bool;
	let mut v852: R<1>;
	let mut v855: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: bool;
	let mut v805: u32;
	let mut v901: R<1>;
	let mut v904: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: bool;
	let mut v856: R<1>;
	let mut v859: R<1>;
	let mut v861: R<1>;
	let mut v867: R<1>;
	let mut v914: u32;
	let mut v917: R<1>;
	let mut v919: R<2>;
	let mut v920: R<1>;
	let mut v868: bool;
	let mut v873: R<1>;
	let mut v875: R<1>;
	let mut v881: R<1>;
	let mut v883: R<1>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 1]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (cx.fp as u64).wrapping_add(7936);
	v89 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v91 = (cx.fp as u64).wrapping_add(61440);
	core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 176);
	core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v94 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v98 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v86) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v116 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(16u32) as u32), a28);
			v121 = (((v112.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v116, splat(v121 as u32));
			v123 = v122;
			v124 = bic_r(v27, v123);
			v125 = any(&v124);
			if v125 {
				'b8: {
					v128 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v129 = (v128 != 0u32);
					if v129 {
						v144 = splat(if v129 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v140 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v142 = bsl_r(v124, splat(if ((v140 != 0u32)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v144 = v142;
						break 'b8;
					}
				}
				v145 = bsl_r(v124, v144, v122);
				v132 = v145;
				break 'b7;
			} else {
				v132 = v122;
				break 'b7;
			}
		}
		v133 = v132;
		v134 = and_r(v27, v133);
		v135 = bic_r(v27, v134);
		v136 = any(&v135);
		if v136 {
			v148 = cne_r(v116, splat(0u32 as u32));
			v149 = and_r(v135, v148);
			v150 = orr_r(v134, v149);
			v151 = bic_r(v135, v150);
			v152 = any(&v151);
			if v152 {
				v155 = (cx.fp as u64).wrapping_add(26880);
				i23d41abef7242429(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v105);
				v157 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v157 as u64) as *const u8, (v155 as u64) as *mut u8, 216);
				v160 = (((v155.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
				v162 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v162);
				v164 = ib9e0a98cc18eb289(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v105);
				v166 = (((v163.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v167 = v163.wrapping_add(504u64);
				v168 = (((v167 as u64)) as *const u32).read_unaligned();
				(v171, v172) = (v151, 0u32);
				'l13: loop {
					'b18: {
						v173 = any(&v171);
						if v173 {
							v176 = splat(if ((v172 < v164)) { u32::MAX } else { 0 });
							v177 = and_r(v171, v176);
							v178 = any(&v177);
							if v178 {
								'b23: {
									v182 = 2784u32.wrapping_add(16u32.wrapping_mul(v172));
									v185 = (((v163.wrapping_add(((v182 as u64))) as u64)) as *const u32).read_unaligned();
									v189 = (((v163.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v193 = (((v163.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v194 = (v193 == 0u32);
									if v194 {
										v198 = bsl_r(v177, splat(if ((v189 > 0u32)) { u32::MAX } else { 0 }), splat(if v194 { u32::MAX } else { 0 }));
										v201 = v198;
										break 'b23;
									} else {
										v201 = splat(if v194 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								'b35: {
									v202 = v201;
									v203 = and_r(v177, v202);
									v204 = any(&v203);
									if v204 {
										'b40: {
											v210 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v185)) as u64))) as u64)) as *const u32).read_unaligned();
											v214 = (((v163.wrapping_add(((v210.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v215 = (v214 != 0u32);
											v216 = splat(if v215 { u32::MAX } else { 0 });
											v217 = and_r(v203, v216);
											v218 = any(&v217);
											if v218 {
												v233 = i60b4b677527393b4(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v217, v163, v210);
												v234 = bsl_r(v217, splat(if v233 { u32::MAX } else { 0 }), splat(if v215 { u32::MAX } else { 0 }));
												v237 = v234;
												break 'b40;
											} else {
												v237 = splat(if v215 { u32::MAX } else { 0 });
												break 'b40;
											}
										}
										v238 = bsl_r(v203, v237, splat(if false { u32::MAX } else { 0 }));
										v221 = v238;
										break 'b35;
									} else {
										v221 = splat(if false { u32::MAX } else { 0 });
										break 'b35;
									}
								}
								v224 = v163.wrapping_add(((v182.wrapping_add(8u32) as u64)));
								v225 = v221;
								v226 = bic_r(v177, v225);
								v228 = (words1(bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32)))[first(&v177) & 15] as u32);
								(((v224 as u64)) as *mut u32).write_unaligned(v228);
								v230 = bic_r(v177, v150);
								v231 = any(&v230);
								if v231 {
									v240 = v172.wrapping_add(1u32);
									(v171, v172) = (v230, v240);
									continue 'l13;
								} else {
									(v243, v244) = (v151, 0u32);
									break 'b18;
								}
							} else {
								(v243, v244) = (v151, 0u32);
								break 'b18;
							}
						} else {
							(v243, v244) = (v151, 0u32);
							break 'b18;
						}
					}
					'l18: loop {
						'b26: {
							v245 = any(&v243);
							if v245 {
								v248 = splat(if ((v244 < v164)) { u32::MAX } else { 0 });
								v249 = and_r(v243, v248);
								v250 = any(&v249);
								if v250 {
									'b36: {
										v254 = 2784u32.wrapping_add(16u32.wrapping_mul(v244));
										v257 = v163.wrapping_add(((v254.wrapping_add(8u32) as u64)));
										v258 = (((v257 as u64)) as *const u32).read_unaligned();
										v260 = (((v258 & 1u32)) != 0u32);
										if v260 {
											v265 = (((v163.wrapping_add(((v254 as u64))) as u64)) as *const u32).read_unaligned();
											v270 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v265)) as u64))) as u64)) as *const u32).read_unaligned();
											v274 = (((v163.wrapping_add(((v270.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v275 = ib0c92796ee1e8263(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v249, v163, v164, v166, v274, v274);
											v276 = bsl_r(v249, splat(if v275 { u32::MAX } else { 0 }), splat(if v260 { u32::MAX } else { 0 }));
											v279 = v276;
											break 'b36;
										} else {
											v279 = splat(if v260 { u32::MAX } else { 0 });
											break 'b36;
										}
									}
									'b49: {
										v280 = v279;
										v281 = and_r(v249, v280);
										v282 = any(&v281);
										if v282 {
											v284 = (((v257 as u64)) as *const u32).read_unaligned();
											(((v257 as u64)) as *mut u32).write_unaligned(((v284 | 2u32)));
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v289 = bic_r(v249, v150);
									v290 = any(&v289);
									if v290 {
										v292 = v244.wrapping_add(1u32);
										(v243, v244) = (v289, v292);
										continue 'l18;
									} else {
										(v295, v296) = (v151, 0u32);
										break 'b26;
									}
								} else {
									(v295, v296) = (v151, 0u32);
									break 'b26;
								}
							} else {
								(v295, v296) = (v151, 0u32);
								break 'b26;
							}
						}
						'l26: loop {
							'b39: {
								v297 = any(&v295);
								if v297 {
									v300 = splat(if ((v296 < v164)) { u32::MAX } else { 0 });
									v301 = and_r(v295, v300);
									v302 = any(&v301);
									if v302 {
										'b50: {
											v306 = 2784u32.wrapping_add(16u32.wrapping_mul(v296));
											v310 = (((v163.wrapping_add(((v306.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v311 = (v310 == 0u32);
											v312 = splat(if v311 { u32::MAX } else { 0 });
											v313 = and_r(v301, v312);
											v317 = (((base_on(&v313, (v163.wrapping_add(((v306.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v319 = (v311 & ((v317 > 0u32)));
											if v319 {
												v322 = i7cc4782810fc960b(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v301, v163, v164, v166, v296);
												v323 = bsl_r(v301, splat(if v322 { u32::MAX } else { 0 }), splat(if v319 { u32::MAX } else { 0 }));
												v326 = v323;
												break 'b50;
											} else {
												v326 = splat(if v319 { u32::MAX } else { 0 });
												break 'b50;
											}
										}
										'b62: {
											v327 = v326;
											v328 = and_r(v301, v327);
											v329 = any(&v328);
											if v329 {
												v333 = v163.wrapping_add(((v306.wrapping_add(8u32) as u64)));
												v334 = (((v333 as u64)) as *const u32).read_unaligned();
												(((v333 as u64)) as *mut u32).write_unaligned(((v334 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v339 = bic_r(v301, v150);
										v340 = any(&v339);
										if v340 {
											v342 = v296.wrapping_add(1u32);
											(v295, v296) = (v339, v342);
											continue 'l26;
										} else {
											(v345, v346) = (v151, 0u32);
											break 'b39;
										}
									} else {
										(v345, v346) = (v151, 0u32);
										break 'b39;
									}
								} else {
									(v345, v346) = (v151, 0u32);
									break 'b39;
								}
							}
							'l39: loop {
								'b53: {
									v347 = any(&v345);
									if v347 {
										v350 = splat(if ((v346 < v164)) { u32::MAX } else { 0 });
										v351 = and_r(v345, v350);
										v352 = any(&v351);
										if v352 {
											'b63: {
												v356 = 2784u32.wrapping_add(16u32.wrapping_mul(v346));
												v360 = (((v163.wrapping_add(((v356.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v363 = splat(if ((((v360 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v364 = and_r(v351, v363);
												v365 = any(&v364);
												if v365 {
													(((v163.wrapping_add(((v356.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v374 = bic_r(v351, v150);
											v375 = any(&v374);
											if v375 {
												v377 = v346.wrapping_add(1u32);
												(v345, v346) = (v374, v377);
												continue 'l39;
											} else {
												(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v387 = any(&v380);
										if v387 {
											v396 = splat(if ((v381 < v164)) { u32::MAX } else { 0 });
											v397 = and_r(v380, v396);
											v398 = any(&v397);
											if v398 {
												'b76: {
													v402 = 2784u32.wrapping_add(16u32.wrapping_mul(v381));
													v405 = (((v163.wrapping_add(((v402 as u64))) as u64)) as *const u32).read_unaligned();
													v409 = (((v163.wrapping_add(((v402.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v413 = (((v163.wrapping_add(((v402.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v415 = splat(if ((v413 != 0u32)) { u32::MAX } else { 0 });
													v416 = and_r(v397, v415);
													v417 = bic_r(v397, v416);
													v418 = bic_r(v417, v150);
													v419 = any(&v418);
													if v419 {
														v422 = i819c253fae28b4d6(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v418, v163, v164, v166, v381);
														(v433, v434, v435, v436, v437, v438, v439) = (v418, 0u32, v382, v383, v384, v385, v386);
														'l75: loop {
															v440 = any(&v433);
															if v440 {
																v443 = splat(if ((v434 < v409)) { u32::MAX } else { 0 });
																v444 = and_r(v433, v443);
																v445 = any(&v444);
																if v445 {
																	'b101: {
																		'b97: {
																			v453 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v405.wrapping_add(v434))) as u64))) as u64)) as *const u32).read_unaligned();
																			v457 = (((v163.wrapping_add(((v453.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v459 = splat(if ((v457 == 0u32)) { u32::MAX } else { 0 });
																			v460 = and_r(v444, v459);
																			v461 = bic_r(v444, v460);
																			v463 = splat(if ((v457 == 2u32)) { u32::MAX } else { 0 });
																			v464 = and_r(v461, v463);
																			v465 = bsl_r(v464, splat(3u32 as u32), splat(0u32 as u32));
																			v466 = orr_r(v460, v464);
																			v467 = bic_r(v461, v466);
																			v471 = (((base_on(&v467, (v163.wrapping_add(((v453.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v473 = splat(if ((v471 == 4294967295u32)) { u32::MAX } else { 0 });
																			v474 = bic_r(v467, v473);
																			v477 = (words1(bsl_r(v467, bsl_r(v474, splat(2u32 as u32), splat(1u32 as u32)), v465))[first(&v444) & 15] as u32);
																			if v422 {
																				if ((v477 == 3u32)) {
																					(v486, v487, v488, v489, v490) = (v435, v436, v437, v438, v439);
																					break 'b101;
																				} else {
																					break 'b97;
																				}
																			} else {
																				break 'b97;
																			}
																		}
																		if v445 {
																			'b115: {
																				if ((v477 == 0u32)) {
																					v498 = bsl_r(v444, add_r(v435, splat(1u32 as u32)), v435);
																					(v502, v503, v504, v505) = (v498, v436, v437, v438);
																					break 'b115;
																				} else {
																					if ((v477 == 1u32)) {
																						v509 = bsl_r(v444, add_r(v436, splat(1u32 as u32)), v436);
																						(v502, v503, v504, v505) = (v435, v509, v437, v438);
																						break 'b115;
																					} else {
																						if ((v477 == 2u32)) {
																							v514 = bsl_r(v444, add_r(v437, splat(1u32 as u32)), v437);
																							(v502, v503, v504, v505) = (v435, v436, v514, v438);
																							break 'b115;
																						} else {
																							v517 = bsl_r(v444, add_r(v438, splat(1u32 as u32)), v438);
																							(v502, v503, v504, v505) = (v435, v436, v437, v517);
																							break 'b115;
																						}
																					}
																				}
																			}
																			'b130: {
																				v506 = (v477 == 2u32);
																				if v506 {
																					'b133: {
																						v523 = (((v163.wrapping_add(((v453.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v527 = (((v163.wrapping_add(((v453.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v528 = (v523 == v527);
																						v529 = splat(if v528 { u32::MAX } else { 0 });
																						v530 = bic_r(v444, v529);
																						v531 = any(&v530);
																						if v531 {
																							v540 = ib0c92796ee1e8263(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v530, v163, v164, v166, v523, v527);
																							v541 = bsl_r(v530, splat(if v540 { u32::MAX } else { 0 }), splat(if v528 { u32::MAX } else { 0 }));
																							v544 = v541;
																							break 'b133;
																						} else {
																							v544 = splat(if v528 { u32::MAX } else { 0 });
																							break 'b133;
																						}
																					}
																					v545 = bsl_r(v444, v544, splat(if v506 { u32::MAX } else { 0 }));
																					v534 = v545;
																					break 'b130;
																				} else {
																					v534 = splat(if v506 { u32::MAX } else { 0 });
																					break 'b130;
																				}
																			}
																			v535 = v534;
																			v536 = and_r(v444, v535);
																			v538 = bsl_r(v536, add_r(v439, splat(1u32 as u32)), v439);
																			(v486, v487, v488, v489, v490) = (v502, v503, v504, v505, v538);
																			break 'b101;
																		} else {
																			(v486, v487, v488, v489, v490) = (v435, v436, v437, v438, v439);
																			break 'b101;
																		}
																	}
																	v491 = bic_r(v444, v150);
																	v492 = any(&v491);
																	if v492 {
																		v547 = v434.wrapping_add(1u32);
																		(v433, v434, v435, v436, v437, v438, v439) = (v491, v547, v486, v487, v488, v489, v490);
																		continue 'l75;
																	} else {
																		(v425, v426, v427, v428, v429) = (v486, v487, v488, v489, v490);
																		break 'b76;
																	}
																} else {
																	(v425, v426, v427, v428, v429) = (v435, v436, v437, v438, v439);
																	break 'b76;
																}
															} else {
																(v425, v426, v427, v428, v429) = (v435, v436, v437, v438, v439);
																break 'b76;
															}
														}
													} else {
														(v425, v426, v427, v428, v429) = (v382, v383, v384, v385, v386);
														break 'b76;
													}
												}
												v430 = bic_r(v397, v150);
												v431 = any(&v430);
												if v431 {
													v550 = v381.wrapping_add(1u32);
													(v380, v381, v382, v383, v384, v385, v386) = (v430, v550, v425, v426, v427, v428, v429);
													continue 'l53;
												} else {
													(v389, v390, v391, v392, v393) = (v425, v426, v427, v429, v428);
													break 'b66;
												}
											} else {
												(v389, v390, v391, v392, v393) = (v382, v383, v384, v386, v385);
												break 'b66;
											}
										} else {
											(v389, v390, v391, v392, v393) = (v382, v383, v384, v386, v385);
											break 'b66;
										}
									}
									if v152 {
										v554 = add_r(splat(v168 as u32), mul_r(splat(4u32 as u32), v389));
										v556 = add_r(v554, mul_r(splat(4u32 as u32), v390));
										v558 = add_r(v556, mul_r(splat(4u32 as u32), v391));
										(v561, v562, v563, v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v392, splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v575 = any(&v561);
												if v575 {
													v586 = splat(if ((v562 < v164)) { u32::MAX } else { 0 });
													v587 = and_r(v561, v586);
													v588 = any(&v587);
													if v588 {
														'b98: {
															v592 = 2784u32.wrapping_add(16u32.wrapping_mul(v562));
															v595 = (((v163.wrapping_add(((v592 as u64))) as u64)) as *const u32).read_unaligned();
															v599 = (((v163.wrapping_add(((v592.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v603 = (((v163.wrapping_add(((v592.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v605 = splat(if ((v603 != 0u32)) { u32::MAX } else { 0 });
															v606 = and_r(v587, v605);
															v607 = any(&v606);
															if v607 {
																v611 = bsl_r(v606, add_r(v563, splat(1u32 as u32)), v563);
																v612 = (cx.fp as u64).wrapping_add(44544);
																core::ptr::copy((v88 as u64) as *const u8, (v612 as u64) as *mut u8, 176);
																v614 = i6ab499dc6337242e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v160, v562);
																v615 = (cx.fp as u64).wrapping_add(50944);
																i73d3ca0a68241ced(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v614);
																v617 = (cx.fp as u64).wrapping_add(62976);
																core::ptr::copy((v617 as u64) as *const u8, (v615 as u64) as *mut u8, 80);
																v619 = i1921cb0d1fbc963d(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v615, v562, 0u32);
																v620 = (v619 as i32);
																core::ptr::copy((v88 as u64) as *const u8, (v612 as u64) as *mut u8, 176);
																v622 = i6ab499dc6337242e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v160, v562);
																i73d3ca0a68241ced(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v622);
																core::ptr::copy((v617 as u64) as *const u8, (v615 as u64) as *mut u8, 80);
																v625 = i1921cb0d1fbc963d(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v615, v562, 1u32);
																v626 = (v625 as u32);
																v627 = ceq_r(v564, splat(0u32 as u32));
																v629 = orr_r(v627, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v620 as u32).0[r]), vreinterpretq_s32_u32(v565.0[r])))));
																v630 = ceq_r(splat(v620 as u32), v565);
																v634 = orr_r(v629, and_r(v630, clt_r(splat(v626 as u32), v566)));
																v635 = and_r(v606, v634);
																v636 = bsl_r(v635, splat(v620 as u32), v565);
																v637 = bsl_r(v635, splat(v626 as u32), v566);
																v638 = bsl_r(v635, splat(v603 as u32), v564);
																(v641, v642, v643, v644, v645) = (v606, v611, v638, v636, v637);
																break 'b98;
															} else {
																(v641, v642, v643, v644, v645) = (v58, v563, v564, v565, v566);
																break 'b98;
															}
														}
														'b112: {
															v646 = bic_r(v587, v641);
															v647 = bic_r(v646, v150);
															v648 = any(&v647);
															if v648 {
																v650 = i819c253fae28b4d6(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v647, v163, v164, v166, v562);
																(v664, v665, v666, v667, v668, v669, v670, v671, v672, v673) = (v647, 0u32, v567, v568, v569, v570, v571, v572, v573, v574);
																'l111: loop {
																	v674 = any(&v664);
																	if v674 {
																		v677 = splat(if ((v665 < v599)) { u32::MAX } else { 0 });
																		v678 = and_r(v664, v677);
																		v679 = any(&v678);
																		if v679 {
																			'b137: {
																				'b136: {
																					v682 = v595.wrapping_add(v665);
																					v687 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v682)) as u64))) as u64)) as *const u32).read_unaligned();
																					v691 = (((v163.wrapping_add(((v687.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v692 = v687.wrapping_add(48u32);
																					v696 = (((v163.wrapping_add(((v687.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v698 = splat(if ((v696 == 0u32)) { u32::MAX } else { 0 });
																					v699 = and_r(v678, v698);
																					v700 = bic_r(v678, v699);
																					v702 = splat(if ((v696 == 2u32)) { u32::MAX } else { 0 });
																					v703 = and_r(v700, v702);
																					v704 = bsl_r(v703, splat(3u32 as u32), splat(0u32 as u32));
																					v705 = orr_r(v699, v703);
																					v706 = bic_r(v700, v705);
																					v710 = (((base_on(&v706, (v163.wrapping_add(((v687.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v712 = splat(if ((v710 == 4294967295u32)) { u32::MAX } else { 0 });
																					v713 = bic_r(v706, v712);
																					v716 = (words1(bsl_r(v706, bsl_r(v713, splat(2u32 as u32), splat(1u32 as u32)), v704))[first(&v678) & 15] as u32);
																					if v650 {
																						if ((v716 == 3u32)) {
																							(v725, v726, v727, v728, v729, v730, v731, v732) = (v666, v667, v668, v669, v670, v671, v672, v673);
																							break 'b137;
																						} else {
																							break 'b136;
																						}
																					} else {
																						break 'b136;
																					}
																				}
																				if v679 {
																					v738 = v163.wrapping_add(((v687.wrapping_add(8u32) as u64)));
																					v739 = (((v738 as u64)) as *const u32).read_unaligned();
																					(v742, v743, v744) = (v678, 0u32, splat(4294967295u32 as u32));
																					'l142: loop {
																						'b147: {
																							v745 = any(&v742);
																							if v745 {
																								'b148: {
																									v773 = (v743 < 8u32);
																									if v773 {
																										v777 = bsl_r(v742, ceq_r(v744, splat(4294967295u32 as u32)), splat(if v773 { u32::MAX } else { 0 }));
																										v780 = v777;
																										break 'b148;
																									} else {
																										v780 = splat(if v773 { u32::MAX } else { 0 });
																										break 'b148;
																									}
																								}
																								v781 = v780;
																								v782 = and_r(v742, v781);
																								v783 = any(&v782);
																								if v783 {
																									'b161: {
																										v785 = (v739 != 0u32);
																										if v785 {
																											v793 = (((v163.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v743))) as u64))) as u64)) as *const u32).read_unaligned();
																											v795 = bsl_r(v782, splat(if ((v793 == v739)) { u32::MAX } else { 0 }), splat(if v785 { u32::MAX } else { 0 }));
																											v798 = v795;
																											break 'b161;
																										} else {
																											v798 = splat(if v785 { u32::MAX } else { 0 });
																											break 'b161;
																										}
																									}
																									v799 = v798;
																									v800 = and_r(v782, v799);
																									v801 = bsl_r(v800, splat(v743 as u32), v744);
																									v802 = bic_r(v782, v150);
																									v803 = any(&v802);
																									if v803 {
																										v805 = v743.wrapping_add(1u32);
																										(v742, v743, v744) = (v802, v805, v801);
																										continue 'l142;
																									} else {
																										v747 = v801;
																										break 'b147;
																									}
																								} else {
																									v747 = v744;
																									break 'b147;
																								}
																							} else {
																								v747 = v744;
																								break 'b147;
																							}
																						}
																						'b153: {
																							v748 = bic_r(v678, v150);
																							if any(&v748) { (((v163.wrapping_add(((v687.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v747)[last(&v748)] as u32)); }
																							v753 = ceq_r(v747, splat(4294967295u32 as u32));
																							v754 = (v716 == 0u32);
																							v756 = and_r(v753, splat(if v754 { u32::MAX } else { 0 }));
																							v757 = and_r(v748, v756);
																							v759 = bsl_r(v757, add_r(v666, splat(1u32 as u32)), v666);
																							v762 = v163.wrapping_add(((v687.wrapping_add(28u32) as u64)));
																							v763 = (((base_on(&v748, (v762 as u64)) as u64)) as *const u32).read_unaligned();
																							v765 = cgt_r(splat(v763 as u32), v667);
																							v766 = and_r(v748, v765);
																							v767 = (((base_on(&v766, (v762 as u64)) as u64)) as *const u32).read_unaligned();
																							v768 = bsl_r(v766, splat(v767 as u32), v667);
																							v769 = i0c617d972c27c76f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v748, v163, v687);
																							v771 = bsl_r(v748, add_r(v668, splat(v769 as u32)), v668);
																							if v754 {
																								v809 = bsl_r(v748, add_r(v669, splat(1u32 as u32)), v669);
																								v811 = add_r(splat(v168 as u32), mul_r(splat(4u32 as u32), v669));
																								{ let i = words1(v811); stj_u32(v748, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v818, v819, v820, v821, v822) = (v809, v670, v671, v672, v673);
																								break 'b153;
																							} else {
																								if ((v716 == 1u32)) {
																									v825 = bsl_r(v748, add_r(v670, splat(1u32 as u32)), v670);
																									v827 = add_r(v554, mul_r(splat(4u32 as u32), v670));
																									{ let i = words1(v827); stj_u32(v748, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v818, v819, v820, v821, v822) = (v669, v825, v671, v672, v673);
																									break 'b153;
																								} else {
																									'b166: {
																										v832 = (v716 == 2u32);
																										if v832 {
																											'b172: {
																												v837 = (((base_on(&v748, (v163.wrapping_add(((v692.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v838 = (((base_on(&v748, (v738 as u64)) as u64)) as *const u32).read_unaligned();
																												v839 = (v837 == v838);
																												v840 = splat(if v839 { u32::MAX } else { 0 });
																												v841 = bic_r(v748, v840);
																												v842 = any(&v841);
																												if v842 {
																													v851 = ib0c92796ee1e8263(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v841, v163, v164, v166, v837, v838);
																													v852 = bsl_r(v841, splat(if v851 { u32::MAX } else { 0 }), splat(if v839 { u32::MAX } else { 0 }));
																													v855 = v852;
																													break 'b172;
																												} else {
																													v855 = splat(if v839 { u32::MAX } else { 0 });
																													break 'b172;
																												}
																											}
																											v856 = bsl_r(v748, v855, splat(if v832 { u32::MAX } else { 0 }));
																											v845 = v856;
																											break 'b166;
																										} else {
																											v845 = splat(if v832 { u32::MAX } else { 0 });
																											break 'b166;
																										}
																									}
																									'b179: {
																										v846 = v845;
																										v847 = and_r(v748, v846);
																										v848 = bic_r(v748, v846);
																										v849 = any(&v847);
																										if v849 {
																											v859 = bsl_r(v847, add_r(v671, splat(1u32 as u32)), v671);
																											v861 = add_r(v556, mul_r(splat(4u32 as u32), v671));
																											{ let i = words1(v861); stj_u32(v847, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v867 = v859;
																											break 'b179;
																										} else {
																											v867 = v671;
																											break 'b179;
																										}
																									}
																									v868 = any(&v848);
																									if v868 {
																										if v832 {
																											v873 = bsl_r(v848, add_r(v672, splat(1u32 as u32)), v672);
																											v875 = add_r(v556, mul_r(splat(4u32 as u32), v672));
																											{ let i = words1(v875); stj_u32(v848, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v818, v819, v820, v821, v822) = (v669, v670, v867, v873, v673);
																											break 'b153;
																										} else {
																											v881 = bsl_r(v848, add_r(v673, splat(1u32 as u32)), v673);
																											v883 = add_r(v558, mul_r(splat(4u32 as u32), v673));
																											{ let i = words1(v883); stj_u32(v848, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v818, v819, v820, v821, v822) = (v669, v670, v867, v672, v881);
																											break 'b153;
																										}
																									} else {
																										(v818, v819, v820, v821, v822) = (v669, v670, v867, v672, v673);
																										break 'b153;
																									}
																								}
																							}
																						}
																						(v888, v889, v890) = (v748, 0u32, splat(v692 as u32));
																						'l158: loop {
																							'b171: {
																								v891 = any(&v888);
																								if v891 {
																									v896 = splat(if ((v889 < v691)) { u32::MAX } else { 0 });
																									v897 = and_r(v888, v896);
																									v898 = any(&v897);
																									if v898 {
																										v901 = add_r(v890, splat(8u32 as u32));
																										v904 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v897, v901), 1);
																										v909 = bsl_r(v897, add_r(v890, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v904)))), v890);
																										v910 = bic_r(v897, v150);
																										v911 = any(&v910);
																										if v911 {
																											v914 = v889.wrapping_add(1u32);
																											(v888, v889, v890) = (v910, v914, v909);
																											continue 'l158;
																										} else {
																											v893 = v909;
																											break 'b171;
																										}
																									} else {
																										v893 = v890;
																										break 'b171;
																									}
																								} else {
																									v893 = v890;
																									break 'b171;
																								}
																							}
																							if v650 {
																								v917 = add_r(v893, splat(12u32 as u32));
																								v919 = add64(splat64(v163 as u64), cat_w(v917, R([vdupq_n_u32(0); 1])));
																								v920 = ld_u32(base_on(&v748, 0u64.wrapping_add((v163 as u64))), ix_on(v748, v917), 1);
																								{ let i = words1(v917); stj_u32(v748, orr_r(v920, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v725, v726, v727, v728, v729, v730, v731, v732) = (v759, v768, v771, v818, v819, v820, v821, v822);
																								break 'b137;
																							} else {
																								(v725, v726, v727, v728, v729, v730, v731, v732) = (v759, v768, v771, v818, v819, v820, v821, v822);
																								break 'b137;
																							}
																						}
																					}
																				} else {
																					(v725, v726, v727, v728, v729, v730, v731, v732) = (v666, v667, v668, v669, v670, v671, v672, v673);
																					break 'b137;
																				}
																			}
																			v733 = bic_r(v678, v150);
																			v734 = any(&v733);
																			if v734 {
																				v925 = v665.wrapping_add(1u32);
																				(v664, v665, v666, v667, v668, v669, v670, v671, v672, v673) = (v733, v925, v725, v726, v727, v728, v729, v730, v731, v732);
																				continue 'l111;
																			} else {
																				(v653, v654, v655, v656, v657, v658, v659, v660) = (v725, v726, v727, v728, v729, v730, v731, v732);
																				break 'b112;
																			}
																		} else {
																			(v653, v654, v655, v656, v657, v658, v659, v660) = (v666, v667, v668, v669, v670, v671, v672, v673);
																			break 'b112;
																		}
																	} else {
																		(v653, v654, v655, v656, v657, v658, v659, v660) = (v666, v667, v668, v669, v670, v671, v672, v673);
																		break 'b112;
																	}
																}
															} else {
																(v653, v654, v655, v656, v657, v658, v659, v660) = (v567, v568, v569, v570, v571, v572, v573, v574);
																break 'b112;
															}
														}
														v661 = bic_r(v587, v150);
														v662 = any(&v661);
														if v662 {
															v928 = v562.wrapping_add(1u32);
															(v561, v562, v563, v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574) = (v661, v928, v642, v643, v644, v645, v653, v654, v655, v656, v657, v658, v659, v660);
															continue 'l77;
														} else {
															(v577, v578, v579, v580, v581, v582, v583) = (v642, v654, v653, v655, v643, v644, v645);
															break 'b88;
														}
													} else {
														(v577, v578, v579, v580, v581, v582, v583) = (v563, v568, v567, v569, v564, v565, v566);
														break 'b88;
													}
												} else {
													(v577, v578, v579, v580, v581, v582, v583) = (v563, v568, v567, v569, v564, v565, v566);
													break 'b88;
												}
											}
											if v152 {
												'b106: {
													v931 = v163.wrapping_add(476u64);
													v932 = ia1d2ec335f1b7bad(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v163, v164);
													(((v931 as u64)) as *mut u32).write_unaligned(v932);
													(((v163.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v577)[last(&v151)] as u32));
													(((v163.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v578)[last(&v151)] as u32));
													(((v163.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v389)[last(&v151)] as u32));
													(((v167 as u64)) as *mut u32).write_unaligned(v168);
													(((v163.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v390)[last(&v151)] as u32));
													(((v163.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v554)[last(&v151)] as u32));
													(((v163.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v391)[last(&v151)] as u32));
													(((v163.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v556)[last(&v151)] as u32));
													(((v163.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v393)[last(&v151)] as u32));
													(((v163.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v558)[last(&v151)] as u32));
													(((v163.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v579)[last(&v151)] as u32));
													(((v163.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v392)[last(&v151)] as u32));
													(((v163.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v580)[last(&v151)] as u32));
													v960 = cne_r(v581, splat(0u32 as u32));
													v961 = and_r(v151, v960);
													v962 = any(&v961);
													if v962 {
														(((v163.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v581)[last(&v961)] as u32));
														(((v163.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v582)[last(&v961)] as i32));
														(((v163.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v583)[last(&v961)] as u32));
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v973 = v113.wrapping_add(412u64);
												v975 = (((v163.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v973 as u64)) as *mut u32).write_unaligned(v975.wrapping_sub(320u32));
												v979 = cne_r(v577, splat(0u32 as u32));
												v980 = and_r(v151, v979);
												v981 = any(&v980);
												if v981 {
													v983 = v113.wrapping_add(360u64);
													(((v983 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v581))[last(&v980)] as u32));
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
								}
							}
						}
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

