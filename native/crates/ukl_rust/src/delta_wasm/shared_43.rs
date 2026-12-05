//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_pattern_insert`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i916bbc6e7cea16d6(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: bool;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v61: u32;
	let mut v55: bool;
	let mut v56: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27, v28) = (v1, v23, v16, v7);
	'l1: loop {
		'b4: {
			v30 = a1.wrapping_add(8u32.wrapping_mul(v26));
			v32 = a0.wrapping_add(((v30 as u64)));
			v33 = (((base_on(&v25, (v32 as u64)) as u64)) as *const u32).read_unaligned();
			v36 = a0.wrapping_add(((v30.wrapping_add(4u32) as u64)));
			v37 = (((base_on(&v25, (v36 as u64)) as u64)) as *const u32).read_unaligned();
			if ((v33 == 0u32)) {
				if any(&v25) { (((v32 as u64)) as *mut u32).write_unaligned(a3); }
				if any(&v25) { (((v36 as u64)) as *mut u32).write_unaligned(a4); }
				v42 = if any(&v25) { true } else { v27 };
				v43 = orr_r(v28, v25);
				(v47, v48) = (v43, v42);
				break 'b4;
			} else {
				if ((v33 == a3)) {
					if ((v37 == a4)) {
						v55 = if any(&v25) { false } else { v27 };
						v56 = orr_r(v28, v25);
						(v47, v48) = (v56, v55);
						break 'b4;
					} else {
						(v47, v48) = (v28, v27);
						break 'b4;
					}
				} else {
					(v47, v48) = (v28, v27);
					break 'b4;
				}
			}
		}
		v49 = bic_r(v25, v47);
		v50 = any(&v49);
		if v50 {
			v61 = if any(&v49) { ((v26.wrapping_add(1u32) & v22)) } else { v26 };
			if v50 {
				(v25, v26, v27, v28) = (v49, v61, v48, v47);
				continue 'l1;
			} else {
				return v48;
			}
		} else {
			return v48;
		}
	}
}

/// `wave_join_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9175c65c192a0ea3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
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
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: u64;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u64;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u64;
	let mut v194: bool;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: R<4>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: R<2>;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v250: R<2>;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u64;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v278: u32;
	let mut v279: u64;
	let mut v280: u64;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v295: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v310: u32;
	let mut v311: u64;
	let mut v312: u64;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v322: R<2>;
	v14 = k;
	v56 = 0u32;
	v59 = 0u64;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v14, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v14, v111);
		v113 = bic_r(v14, v112);
		v114 = any(&v113);
		if v114 {
			v126 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v127 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v113, v66, v126);
			v129 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v130 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v113, v66, v129);
			v132 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v136 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v132 as u32), v94), splat(3u32 as u32))));
			v139 = ld_u32((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v113, v136), 1);
			v140 = (((v83 as u64)) as *const u32).read_unaligned();
			v143 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v139.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
			v144 = and_r(v113, v143);
			v145 = orr_r(v112, v144);
			v146 = bic_r(v113, v145);
			v147 = any(&v146);
			if v147 {
				v150 = v80.wrapping_add(20u64);
				v151 = (((v150 as u64)) as *const u32).read_unaligned();
				v152 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v146, v66, v151);
				v153 = i114b6d2db3fa89f9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v146, v127, v152, v130, v94, v140, 2u32);
				v155 = ceq_r(v153, splat(4294967295u32 as u32));
				v156 = and_r(v146, v155);
				v157 = orr_r(v145, v156);
				v158 = bic_r(v146, v157);
				v159 = any(&v158);
				if v159 {
					'b17: {
						v162 = (cx.fp as u64).wrapping_add(21248);
						v163 = v80.wrapping_add(24u64);
						v164 = (((v163 as u64)) as *const u32).read_unaligned();
						v165 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v164);
						v167 = (((v80.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v168 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v167);
						v170 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v172 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v174 = (((v80.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v175 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v174);
						v176 = (cx.fp as u64).wrapping_add(23040);
						i98d1419ae23831b8(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v80, v165, v168, 8u32, v170, v172, v175);
						v178 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v178 as u64) as *const u8, (v176 as u64) as *mut u8, 56);
						core::ptr::copy((v176 as u64) as *const u8, (v162 as u64) as *mut u8, 56);
						v181 = i4372547738138374(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v127, v130, v94, v140);
						v182 = v181;
						v183 = and_r(v158, v182);
						v184 = bic_r(v158, v182);
						v185 = any(&v183);
						if v185 {
							v189 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v190 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v183, v66, v189);
							v193 = v190;
							break 'b17;
						} else {
							v193 = v59;
							break 'b17;
						}
					}
					'b20: {
						v194 = any(&v184);
						if v194 {
							v197 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v198 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v184, v66, v197);
							v199 = bsl_w(v184, splat64(v198 as u64), splat64(v193 as u64));
							v202 = v199;
							break 'b20;
						} else {
							v202 = splat64(v193 as u64);
							break 'b20;
						}
					}
					v203 = and_r(v139, splat(268435455u32 as u32));
					v204 = v80.wrapping_add(8u64);
					v205 = (((v204 as u64)) as *const u32).read_unaligned();
					v206 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v205);
					v207 = v80.wrapping_add(12u64);
					v208 = (((v207 as u64)) as *const u32).read_unaligned();
					v209 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v208);
					v210 = (((v150 as u64)) as *const u32).read_unaligned();
					v211 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v210);
					v212 = (((v163 as u64)) as *const u32).read_unaligned();
					v213 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v212);
					v214 = i621736c8b4ff6a2b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v127, v206, v209, v211, v213, v162, v130, v94, v153, 2u32);
					v215 = (((v204 as u64)) as *const u32).read_unaligned();
					v216 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v215);
					v217 = (((v207 as u64)) as *const u32).read_unaligned();
					v218 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v217);
					v219 = (((v150 as u64)) as *const u32).read_unaligned();
					v220 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v219);
					v221 = (((v163 as u64)) as *const u32).read_unaligned();
					v222 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, v66, v221);
					v223 = ia565a5f785b3ea82(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v158, splat64(v66 as u64), splat64(v127 as u64), splat64(v216 as u64), splat64(v218 as u64), splat64(v220 as u64), splat64(v222 as u64), splat64(v162 as u64), splat64(v130 as u64), v94, v153, 2u32, v202, v203);
					v224 = add_r(v203, v223);
					(v226, v227) = (v158, v224);
					'l21: loop {
						'b26: {
							v228 = any(&v226);
							if v228 {
								v239 = clt_r(v227, add_r(v203, v214));
								v240 = and_r(v226, v239);
								v241 = any(&v240);
								if v241 {
									i1f5afcc7115222ad(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v240, v202, v227);
									v245 = bic_r(v240, v157);
									v246 = any(&v245);
									if v246 {
										v250 = bsl_r(v245, add_r(v227, splat(1u32 as u32)), v227);
										(v226, v227) = (v245, v250);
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
							v230 = ceq_r(v181, R([vdupq_n_u32(0); 2]));
							v232 = and_r(v230, cne_r(v223, splat(0u32 as u32)));
							v233 = v232;
							v234 = and_r(v158, v233);
							v235 = any(&v234);
							if v235 {
								v253 = (((v163 as u64)) as *const u32).read_unaligned();
								v254 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v234, v66, v253);
								v255 = v254.wrapping_add(328u64);
								v256 = { let a = [(v255 as u64); 8]; let xs = words2(v223); let ys = [0; 8]; let b = bits(&v234); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v259 = clt_r(add_r(v256, v223), v256);
								v260 = and_r(v234, v259);
								v261 = any(&v260);
								if v261 {
									{ let b = bits(&v260); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v255.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b33;
								} else {
									break 'b33;
								}
							} else {
								break 'b33;
							}
						}
						'b36: {
							if v235 {
								v269 = i04ae7de3b79f0fda(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v234, v127, v153);
								v270 = bsl_r(v234, v269, v232);
								v273 = v270;
								break 'b36;
							} else {
								v273 = v232;
								break 'b36;
							}
						}
						'b41: {
							v274 = v273;
							v275 = and_r(v158, v274);
							v276 = any(&v275);
							if v276 {
								v278 = (((v163 as u64)) as *const u32).read_unaligned();
								v279 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v275, v66, v278);
								v280 = v279.wrapping_add(376u64);
								v281 = { let a = [(v280 as u64); 8]; let xs = words2(v223); let ys = [0; 8]; let b = bits(&v275); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v284 = clt_r(add_r(v281, v223), v281);
								v285 = and_r(v275, v284);
								v286 = any(&v285);
								if v286 {
									{ let b = bits(&v285); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v280.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b41;
								} else {
									break 'b41;
								}
							} else {
								break 'b41;
							}
						}
						'b44: {
							v289 = v230;
							v290 = and_r(v158, v289);
							v291 = bic_r(v158, v289);
							v292 = any(&v290);
							if v292 {
								v298 = (((v150 as u64)) as *const u32).read_unaligned();
								v299 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v290, v66, v298);
								v300 = ic44b1fe2ca84bbf7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v290, v66, v127, v299, v162, v130, v94, v153);
								v303 = v300;
								break 'b44;
							} else {
								v303 = splat(v56 as u32);
								break 'b44;
							}
						}
						v304 = bsl_r(v291, splat(0u32 as u32), v303);
						v306 = cne_r(v304, splat(0u32 as u32));
						v307 = and_r(v158, v306);
						v308 = any(&v307);
						if v308 {
							v310 = (((v163 as u64)) as *const u32).read_unaligned();
							v311 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v307, v66, v310);
							v312 = v311.wrapping_add(336u64);
							v313 = { let a = [(v312 as u64); 8]; let xs = words2(v304); let ys = [0; 8]; let b = bits(&v307); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v316 = clt_r(add_r(v313, v304), v313);
							v317 = and_r(v307, v316);
							v318 = any(&v317);
							if v318 {
								{ let b = bits(&v317); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v312.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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

/// `delta_set_grid`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i917b8eeae670424b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v1: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `replace_rows_replace_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i917da7edee576cf7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v68 as u64) as *const u8, (v120 as u64) as *mut u8, 32);
			v123 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v123);
			v125 = (cx.fp as u64).wrapping_add(21000);
			v126 = (((v125 as u64)) as *const u64).read_unaligned();
			v128 = v124.wrapping_add(((v126 as u64)));
			v130 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v130);
			i3507296303d6885b(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9184880e4f2e8c59(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v3: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v77: R<2>;
	v3 = k;
	v17 = add64(a2, splat64(220u64 as u64));
	v18 = lda_u32(v17, v3);
	v19 = bsl_r(v3, { let w0 = words2(a3); let w1 = words2(v18); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v20 = add64(a0, splat64(184u64 as u64));
	v21 = lda_u64(v20, v3);
	v22 = i60641cf4445bcdf4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v21, v19);
	v23 = lda_u32(v17, v3);
	v26 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v23, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v28, v29) = (v3, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v53 = clt_r(v29, v26);
				v54 = and_r(v28, v53);
				v55 = any(&v54);
				if v55 {
					v59 = bsl_r(v54, mul_r(v29, splat(2u32 as u32)), v29);
					(v28, v29) = (v54, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v32 = add64(a2, splat64(232u64 as u64));
			v33 = lda_u64(v20, v3);
			v34 = lda_u32(v17, v3);
			v36 = i2c1933eb29735edb(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v32, v33, v22, bsl_r(v3, { let w0 = words2(a3); let w1 = words2(v34); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])));
			v37 = ib285aeb0cec1d8f4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, 0u64, 0u32, v36);
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<2, 4>(shr64(v36, (32u64 as u32) % 64));
			v45 = i55feff20254e6ee7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, a1, v38, v29, add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))));
			v46 = lo::<2, 4>(v37);
			v48 = cne_r(v46, splat(0u32 as u32));
			v49 = and_r(v3, v48);
			v50 = any(&v49);
			if v50 {
				{ let a = l64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2])))); let xs = words2(v46); let ys = [0; 8]; let b = bits(&v49); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v68 = lo::<2, 4>(shr64(v37, (32u64 as u32) % 64));
		v70 = cne_r(v68, splat(0u32 as u32));
		v71 = and_r(v3, v70);
		v72 = any(&v71);
		if v72 {
			{ let a = l64(add64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(4u64 as u64))); let xs = words2(v68); let ys = [0; 8]; let b = bits(&v71); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_stats_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i919bcc74dcd9d443(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	'b3: {
		v2 = k;
		v8 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v9 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, a1, a2, true);
		v11 = fla((cx.fp as u64).wrapping_add(55296), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(55296), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v14 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v16);
		v18 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v19 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v20 = fla((cx.fp as u64).wrapping_add(23296), 64);
		ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v17, v19);
		v22 = fla((cx.fp as u64).wrapping_add(38400), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(38400), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v25);
		v27 = fla((cx.fp as u64).wrapping_add(35328), 64);
		cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v29 = ld_u64(((cx.fp as u64).wrapping_add(35328)) as *const u8, iota(0), 64);
		v31 = lda_u32(add64(v29, splat64(8u64 as u64)), v2);
		v33 = cne_r(v31, splat(0u32 as u32));
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = fla((cx.fp as u64).wrapping_add(25600), 288);
			i4f7198cbb9c7c7ec(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v34, v8, splat64(v26 as u64));
			v39 = fla((cx.fp as u64).wrapping_add(60416), 288);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(60416), &v34, 288);
			v41 = fla((cx.fp as u64).wrapping_add(35328), 288);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(25600), &v34, 288);
			v43 = fla((cx.fp as u64).wrapping_add(35340), 288);
			v44 = ld_u32(((cx.fp as u64).wrapping_add(35340)) as *const u8, iota(0), 288);
			v45 = fla((cx.fp as u64).wrapping_add(35352), 288);
			v46 = ld_u32(((cx.fp as u64).wrapping_add(35352)) as *const u8, iota(0), 288);
			v47 = mul_r(v44, v46);
			v48 = fla((cx.fp as u64).wrapping_add(35344), 288);
			v49 = ld_u32(((cx.fp as u64).wrapping_add(35344)) as *const u8, iota(0), 288);
			v50 = fla((cx.fp as u64).wrapping_add(35356), 288);
			v51 = ld_u32(((cx.fp as u64).wrapping_add(35356)) as *const u8, iota(0), 288);
			v53 = add_r(v47, mul_r(v49, v51));
			v54 = fla((cx.fp as u64).wrapping_add(35348), 288);
			v55 = ld_u32(((cx.fp as u64).wrapping_add(35348)) as *const u8, iota(0), 288);
			v56 = fla((cx.fp as u64).wrapping_add(35360), 288);
			v57 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 288);
			v60 = bsl_r(v34, add_r(v53, mul_r(v55, v57)), splat(0u32 as u32));
			v63 = v60;
			break 'b3;
		} else {
			v63 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v63;
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i91ff269466203a33(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i7eaa7a1029ad34c9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_t_ld`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i922ac44491f9db11(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: u32;
	let mut v29: u64;
	let mut v35: u64;
	let mut v33: u64;
	let mut v36: R<4>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = cat_w(a1, R([vdupq_n_u32(0); 2]));
			v18 = i5378f4d03e8bca98(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v15, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
			if ((a3 >= 8u32)) {
				v23 = v18;
				break 'b5;
			} else {
				'b8: {
					v26 = 8u32.wrapping_mul(a3);
					if ((v26 >= 64u32)) {
						v29 = (!0u64);
						v35 = v29;
						break 'b8;
					} else {
						v33 = 1u64.wrapping_shl(((v26 as u64)) as u32).wrapping_sub(1u64);
						v35 = v33;
						break 'b8;
					}
				}
				v36 = and_r(v18, splat64(v35 as u64));
				v23 = v36;
				break 'b5;
			}
		} else {
			v21 = i7810da58c679e4dd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1, a2, a3);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `k0_atom`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i92a18fa731e0293c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>, a6: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: i64;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	'b5: {
		v0 = k;
		v13 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v14 = id622a1ba942dadc7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v13, splat64(a6 as u64));
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
				v23 = cat_w(a2, R([vdupq_n_u32(0); 2]));
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
				i0b2e63885baafec8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, v22, v23, v24, v25, a4, v26);
				v28 = ic57b51518eb804c6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = ibbf47ed196d4875d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, a2, a3, v28, a6);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `k0_pass_place_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i92b42863985cf93a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: i64;
	let mut v154: u32;
	let mut v155: R<4>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<4>;
	let mut v161: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: R<2>;
	let mut v185: u32;
	v9 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(53248);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v9, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v9, v102);
		v104 = bic_r(v9, v103);
		v105 = any(&v104);
		if v105 {
			'b14: {
				v116 = fla((cx.fp as u64).wrapping_add(28928), 4);
				{ let i = words2(iota(0)); stj_u32(v104, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(28928)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v118 = fla((cx.fp as u64).wrapping_add(19968), 272);
				v119 = fla((cx.fp as u64).wrapping_add(28672), 4);
				v120 = i0b67686090976f1e(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v104, splat64(v57 as u64), v71, v74, v85, v118, v119);
				v122 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v104, v57, v122);
				v124 = (cx.fp as u64).wrapping_add(36352);
				core::ptr::copy((v57 as u64) as *const u8, (v124 as u64) as *mut u8, 176);
				v126 = (((v74 as u64)) as *const u64).read_unaligned();
				v128 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v104, v124, ((v126 as u32)));
				v130 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v131 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v104, v57, v130);
				v133 = (((v128.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v134 = (v133 as u32);
				v135 = fla((cx.fp as u64).wrapping_add(30464), 152);
				zrob((cx.fp as u64).wrapping_add(30464), &v104, 152);
				zro(at((cx.fp as u64).wrapping_add(30464), iota(0), 152), &v104, 36);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30464)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v139 = fla((cx.fp as u64).wrapping_add(30500), 152);
				zro(at((cx.fp as u64).wrapping_add(30500), iota(0), 152), &v104, 36);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30500)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v142 = fla((cx.fp as u64).wrapping_add(30536), 152);
				zro(at((cx.fp as u64).wrapping_add(30536), iota(0), 152), &v104, 72);
				{ let i = words2(iota(0)); stj_u64(v104, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(30536)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v145 = fla((cx.fp as u64).wrapping_add(30608), 152);
				{ let i = words2(iota(0)); stj_u8(v104, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(30608)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v147 = fla((cx.fp as u64).wrapping_add(30612), 152);
				v149 = (((v74.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v104, splat(((v149 as i32)) as u32), |j| (((cx.fp as u64).wrapping_add(30612)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				if v105 {
					v154 = 0u32;
					'l13: loop {
						v155 = add64(v135, splat64(36u64 as u64));
						v156 = (v154 as u64);
						v157 = v156.wrapping_mul(4u64);
						v158 = add64(v155, splat64(v157 as u64));
						v161 = 420u32.wrapping_add(4u32.wrapping_mul(v134.wrapping_add(1u32)));
						v165 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v85), splat(v154 as u32))));
						v168 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v104, v165), 1);
						{ let i = words2(iota(0)); stj_u32(v104, v168, |j| (((cx.fp as u64).wrapping_add(30464).wrapping_add(36u64).wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						v170 = add64(v135, splat64(72u64 as u64));
						v171 = v156.wrapping_mul(8u64);
						v172 = add64(v170, splat64(v171 as u64));
						v177 = (((v71.wrapping_add((((4u32.wrapping_add(v154) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v178 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v104, v57, v177);
						{ let i = words2(iota(0)); stj_u64(v104, splat64(v178 as u64), |j| (((cx.fp as u64).wrapping_add(30464).wrapping_add(72u64).wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						if v105 {
							v185 = v154.wrapping_add(1u32);
							if v105 {
								if ((v185 < 9u32)) {
									v154 = v185;
									continue 'l13;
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
			}
			v181 = ie1280d050b91c1a0(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v104, v118, v135, v120, v116);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_digests_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i92c054a9227d3a0d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v122 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v66, v69, false);
			v124 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v127 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v129);
			v131 = fla((cx.fp as u64).wrapping_add(21204), 216);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
			v133 = fla((cx.fp as u64).wrapping_add(36864), 64);
			ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v130, v132);
			v135 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v138 = (((v128 as u64)) as *const u32).read_unaligned();
			v139 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v7);
			v149 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i1a16796d905d1a2f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, splat64(v143 as u64), v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			idb8052e2fbbaabe4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v121, v127, v140, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `wv_mode`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i930fa96eda3a6553(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v164: u32;
	let mut v167: R<4>;
	'b3: {
		v6 = k;
		v26 = add_r(a5, splat(12u32 as u32));
		v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v26), 1);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = (((a1.wrapping_add(40u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v34), 1);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = i39501e95d467e2cd(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v65, v82), 1);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = i39501e95d467e2cd(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, splat64(((v33 as i64)) as u64)));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v120, v83), 1);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = i39501e95d467e2cd(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, splat64(((v33 as i64)) as u64)));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					'b22: {
						v159 = bic_r(v115, v157);
						if ((v33 == 0u32)) {
							v164 = 0u32;
							break 'b22;
						} else {
							v164 = 3u32;
							break 'b22;
						}
					}
					v167 = bsl_w(v159, splat64((((v164 as u64)).wrapping_shl(32u64 as u32)) as u64), v158);
					v69 = v167;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `consolidate_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i931e453140bc5d1e(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i387975f2ab26626a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_price`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i933f22a7c70f15d2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u32) -> R<4> {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	v3 = k;
	(v13, v14, v15) = (v3, a1, splat64(0u64 as u64));
	'l1: loop {
		v16 = any(&v13);
		if v16 {
			v19 = cne_r(v14, splat(4294967295u32 as u32));
			v20 = and_r(v13, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v24 = fla((cx.fp as u64).wrapping_add(6912), 80);
					v25 = fla((cx.fp as u64).wrapping_add(9472), 80);
					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v20, a0, v14);
					v27 = fla((cx.fp as u64).wrapping_add(22016), 80);
					cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v20, 80);
					cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v20, 80);
					v31 = (((a2 as u32)) & 15u32);
					v32 = fla((cx.fp as u64).wrapping_add(6976), 80);
					v33 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v34 = v33;
					v35 = and_r(v20, v34);
					v36 = bic_r(v20, v34);
					v37 = (a3 > 0u32);
					if v37 {
						v40 = ld_u64(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 80);
						v45 = lda_u64(add64(v40, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v31)) as u64)) as u64)), v35);
						v47 = bsl_r(v35, ne64(v45, splat64(0u64 as u64)), splat(if v37 { u32::MAX } else { 0 }));
						v50 = v47;
						break 'b8;
					} else {
						v50 = splat(if v37 { u32::MAX } else { 0 });
						break 'b8;
					}
				}
				'b11: {
					v51 = and_r(v50, splat(1));
					v52 = any(&v36);
					if v52 {
						v54 = i74e5e1911926a7ca(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v36, v24, splat64(a2 as u64), splat(a3 as u32));
						v56 = bsl_r(v36, and_r(v54, splat(1)), v51);
						v59 = v56;
						break 'b11;
					} else {
						v59 = v51;
						break 'b11;
					}
				}
				v61 = cne_r(v59, R([vdupq_n_u32(0); 2]));
				v62 = bic_r(v20, v61);
				v63 = fla((cx.fp as u64).wrapping_add(6960), 80);
				v64 = ld_u32(((cx.fp as u64).wrapping_add(6960)) as *const u8, iota(0), 80);
				v65 = fla((cx.fp as u64).wrapping_add(6956), 80);
				v66 = ld_u32(((cx.fp as u64).wrapping_add(6956)) as *const u8, iota(0), 80);
				v71 = bsl_w(v20, add64(v15, bsl_w(v62, cat_w(sub_r(v64, v66), R([vdupq_n_u32(0); 2])), splat64(1u64 as u64))), v15);
				v72 = fla((cx.fp as u64).wrapping_add(6964), 80);
				v73 = ld_u32(((cx.fp as u64).wrapping_add(6964)) as *const u8, iota(0), 80);
				v74 = bsl_r(v20, v73, v14);
				(v13, v14, v15) = (v20, v74, v71);
				continue 'l1;
			} else {
				return v15;
			}
		} else {
			return v15;
		}
	}
}

/// `consolidate_places_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9386528fa978f218(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	'b3: {
		v2 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v12 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, a1, a2, true);
		v14 = fla((cx.fp as u64).wrapping_add(82432), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(82432), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v17 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v23 = fla((cx.fp as u64).wrapping_add(23296), 64);
		ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(65536), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(65536), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v28);
		v30 = fla((cx.fp as u64).wrapping_add(62464), 64);
		cpyb((cx.fp as u64).wrapping_add(62464), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(62464)) as *const u8, iota(0), 64);
		v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v2);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = bic_r(v2, v36);
		v38 = any(&v37);
		if v38 {
			cpyb((cx.fp as u64).wrapping_add(62464), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v41 = ld_u64(((cx.fp as u64).wrapping_add(62464)) as *const u8, iota(0), 64);
			v43 = lda_u32(add64(v41, splat64(0u64 as u64)), v37);
			v44 = fla((cx.fp as u64).wrapping_add(25600), 216);
			id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v11);
			v46 = fla((cx.fp as u64).wrapping_add(78336), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(78336), &v37, 216);
			v48 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v49 = fla((cx.fp as u64).wrapping_add(32512), 216);
			id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(78336), &v37, 216);
			v53 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v54 = add_r(v48, v53);
			cpyb((cx.fp as u64).wrapping_add(62464), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v56 = ld_u64(((cx.fp as u64).wrapping_add(62464)) as *const u8, iota(0), 64);
			v58 = lda_u32(add64(v56, splat64(4u64 as u64)), v37);
			v59 = mul_r(v54, v58);
			v61 = cgt_r(v43, v59);
			v62 = bic_r(v37, v61);
			v63 = bsl_r(v62, v59, v43);
			v64 = fla((cx.fp as u64).wrapping_add(39424), 216);
			id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(78336), &v37, 216);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 216);
			v68 = fla((cx.fp as u64).wrapping_add(46336), 480);
			i8eb80cf5d282fc4b(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v11, splat64(v29 as u64));
			v70 = fla((cx.fp as u64).wrapping_add(99840), 480);
			cpyb((cx.fp as u64).wrapping_add(46336), (cx.fp as u64).wrapping_add(99840), &v37, 480);
			v73 = ld_u32(((cx.fp as u64).wrapping_add(46336).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v75 = mul_r(v67, add_r(v73, splat(1u32 as u32)));
			v77 = cgt_r(v63, v75);
			v78 = bic_r(v37, v77);
			v79 = bsl_r(v78, v75, v63);
			v80 = fla((cx.fp as u64).wrapping_add(7608), 216);
			v81 = ld_u64(((cx.fp as u64).wrapping_add(7608)) as *const u8, iota(0), 216);
			v82 = i466ff9a96d4d96c9(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v37, v81);
			cpyb((cx.fp as u64).wrapping_add(62464), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v84 = ld_u64(((cx.fp as u64).wrapping_add(62464)) as *const u8, iota(0), 64);
			v86 = lda_u32(add64(v84, splat64(4u64 as u64)), v37);
			v87 = mul_r(v82, v86);
			v89 = cgt_r(v79, v87);
			v90 = bic_r(v37, v89);
			v92 = bsl_r(v37, bsl_r(v90, v87, v79), splat(0u32 as u32));
			v95 = v92;
			break 'b3;
		} else {
			v95 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v95;
}

/// `fx_hi`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i93f0d5fede1df078(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v55: R<2>;
	'b3: {
		v0 = k;
		v14 = (l64(a0)[first(&v0) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(8u64 as u64));
			v21 = lda_u64(v20, v0);
			v27 = lda_u32(add64(v21, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
			v29 = lda_u32(add64(a0, splat64(52u64 as u64)), v0);
			v30 = ceq_r(v29, splat(2u32 as u32));
			v31 = v30;
			v32 = and_r(v0, v31);
			v34 = lda_u32(add64(a0, splat64(44u64 as u64)), v32);
			v36 = and_r(v30, ceq_r(v34, splat(1u32 as u32)));
			v37 = v36;
			v38 = and_r(v0, v37);
			v40 = lda_u32(add64(a0, splat64(40u64 as u64)), v38);
			v43 = and_r(v36, cne_r(v40, splat(0u32 as u32)));
			v44 = and_r(v0, v43);
			v45 = bic_r(v0, v43);
			v46 = lda_u64(v20, v44);
			v51 = lda_u32(add64(v46, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v44);
			v53 = sub_r(v27, bsl_r(v45, splat(0u32 as u32), v51));
			v57 = v53;
			break 'b3;
		} else {
			v55 = i6dac8d13784095f0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, a1);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i93f156121de181a3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: bool;
	let mut v30: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i6e441ac99b16c07b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v18 = (((v16 as i64)) as u32);
			v19 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, a2, splat(v18 as u32));
			v20 = fla((cx.fp as u64).wrapping_add(14592), 80);
			i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v19);
			v22 = fla((cx.fp as u64).wrapping_add(26624), 80);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
			v24 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v20, splat(v18 as u32), splat(a5 as u32));
			icaed4f7083d17845(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v24, 1u64);
			v26 = any(&v1);
			if v26 {
				v30 = v14.wrapping_add(1u32);
				if v26 {
					if ((v30 < a7)) {
						v14 = v30;
						continue 'l3;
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
}

/// `po_search`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i944e1440e61755eb(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v14: R<2>;
	let mut v19: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v121: bool;
	let mut v94: R<4>;
	let mut v98: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v102: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v201: R<2>;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v216: R<4>;
	let mut v220: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v540: R<2>;
	let mut v545: R<4>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v231: bool;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v233: R<2>;
	let mut v537: R<2>;
	let mut v560: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v567: R<4>;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v562: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v278: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<4>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v280: R<2>;
	let mut v581: R<2>;
	let mut v583: R<2>;
	let mut v590: bool;
	let mut v272: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v597: R<4>;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v592: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v314: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v611: R<2>;
	let mut v613: R<2>;
	let mut v615: R<2>;
	let mut v624: R<4>;
	let mut v625: R<2>;
	let mut v626: bool;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v349: bool;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v634: u32;
	let mut v635: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v340: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v636: u64;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v644: R<2>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v649: R<2>;
	let mut v653: R<4>;
	let mut v657: R<2>;
	let mut v660: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v662: u32;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v533: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v406: R<4>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v420: R<4>;
	let mut v421: R<4>;
	let mut v422: u64;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: u64;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v435: R<4>;
	let mut v439: R<4>;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v457: R<4>;
	let mut v458: R<4>;
	let mut v459: R<4>;
	let mut v460: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v466: R<4>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<4>;
	let mut v476: R<4>;
	let mut v478: R<4>;
	let mut v479: R<4>;
	let mut v482: R<4>;
	let mut v484: R<4>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v497: R<4>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v501: R<4>;
	let mut v503: R<4>;
	let mut v504: R<4>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v511: R<4>;
	let mut v515: R<4>;
	let mut v516: R<4>;
	let mut v520: R<4>;
	let mut v521: R<4>;
	let mut v526: R<4>;
	v6 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v33, v34, v35, v36, v37) = (v6, splat(0u32 as u32), v14, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v38 = any(&v33);
			if v38 {
				v47 = lda_u32(add64(a1, splat64(52u64 as u64)), v33);
				v49 = clt_r(v34, v47);
				v50 = and_r(v33, v49);
				v51 = any(&v50);
				if v51 {
					'b11: {
						v57 = ne64(and_r(shrv64(a2, and_r(lo::<2, 4>(cat_w(v34, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
						v58 = v57;
						v59 = bic_r(v50, v58);
						v60 = any(&v59);
						if v60 {
							v63 = ib6ef4b873c1521b7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v59, a0, a1, v34);
							v65 = bsl_r(v59, ceq_r(v63, R([vdupq_n_u32(0); 2])), v57);
							v68 = v65;
							break 'b11;
						} else {
							v68 = v57;
							break 'b11;
						}
					}
					'b20: {
						v69 = v68;
						v70 = and_r(v50, v69);
						v71 = bic_r(v50, v70);
						v72 = bic_r(v71, v35);
						v73 = any(&v72);
						if v73 {
							v76 = ceq_r(v36, splat(12u32 as u32));
							v77 = and_r(v72, v76);
							v78 = bsl_r(v77, splat(if false { u32::MAX } else { 0 }), v37);
							v79 = orr_r(v35, v77);
							v80 = bic_r(v72, v70);
							v81 = bic_r(v80, v79);
							v82 = any(&v81);
							if v82 {
								v94 = add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v36), R([vdupq_n_u32(0); 2])));
								sta_u8(v94, v81, and_r(v34, splat(0xff)));
								v98 = bsl_r(v81, add_r(v36, splat(1u32 as u32)), v36);
								(v85, v86, v87) = (v79, v98, v78);
								break 'b20;
							} else {
								(v85, v86, v87) = (v79, v36, v78);
								break 'b20;
							}
						} else {
							(v85, v86, v87) = (v35, v36, v37);
							break 'b20;
						}
					}
					v88 = bic_r(v50, v85);
					v89 = any(&v88);
					if v89 {
						v102 = bsl_r(v88, add_r(v34, splat(1u32 as u32)), v34);
						(v33, v34, v35, v36, v37) = (v88, v102, v85, v86, v87);
						continue 'l1;
					} else {
						(v40, v41, v42) = (v85, v86, v87);
						break 'b6;
					}
				} else {
					(v40, v41, v42) = (v35, v36, v37);
					break 'b6;
				}
			} else {
				(v40, v41, v42) = (v35, v36, v37);
				break 'b6;
			}
		}
		'b14: {
			v43 = bic_r(v6, v40);
			v44 = any(&v43);
			if v44 {
				v106 = clt_r(v41, splat(2u32 as u32));
				v107 = and_r(v43, v106);
				v108 = bsl_r(v107, splat(if false { u32::MAX } else { 0 }), v42);
				v109 = orr_r(v40, v107);
				v110 = bic_r(v43, v109);
				v111 = any(&v110);
				if v111 {
					v116 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v41.0[r], vdupq_n_u32(31))))));
					(v119, v120) = (v110, splat(0u32 as u32));
					'l17: loop {
						'b27: {
							v121 = any(&v119);
							if v121 {
								v139 = clt_r(v120, v116);
								v140 = and_r(v119, v139);
								v141 = any(&v140);
								if v141 {
									sta_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v120)), R([vdupq_n_u32(0); 2]))), v140, splat64(18446744073709551615u64 as u64));
									v149 = bic_r(v140, v109);
									v150 = any(&v149);
									if v150 {
										v154 = bsl_r(v149, add_r(v120, splat(1u32 as u32)), v120);
										(v119, v120) = (v149, v154);
										continue 'l17;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v123 = fla((cx.fp as u64).wrapping_add(10496), 8);
						{ let i = words2(iota(0)); stj_u64(v110, a2, |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v125 = fla((cx.fp as u64).wrapping_add(10752), 8);
						{ let i = words2(iota(0)); stj_u64(v110, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v127 = fla((cx.fp as u64).wrapping_add(11008), 8);
						{ let i = words2(iota(0)); stj_u64(v110, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v129 = i8df4c003bb176b55(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v110, a0, a1, v123, v125, v127);
						v131 = ceq_r(v129, R([vdupq_n_u32(0); 2]));
						v132 = and_r(v110, v131);
						v133 = bsl_r(v132, splat(if false { u32::MAX } else { 0 }), v108);
						v134 = orr_r(v109, v132);
						v135 = bic_r(v110, v134);
						v136 = any(&v135);
						if v136 {
							v157 = ld64n((cx.fp as u64).wrapping_add(10496) as u64);
							v158 = ifcf21c28188f78d9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v135, a3, a4, v41, v157);
							v160 = add_r(a4, mul_r(splat(24u32 as u32), v158));
							v162 = add64(a3, cat_w(v160, R([vdupq_n_u32(0); 2])));
							v163 = ld64n((cx.fp as u64).wrapping_add(10752) as u64);
							sta_u64(v162, v135, v163);
							v167 = add64(a3, cat_w(add_r(v160, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
							v168 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
							sta_u64(v167, v135, v168);
							v172 = add64(a3, cat_w(add_r(v160, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
							v173 = ld64n((cx.fp as u64).wrapping_add(10496) as u64);
							sta_u64(v172, v135, v173);
							v175 = add_r(a4, splat(98304u32 as u32));
							sta_u32(add64(a3, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v158)), R([vdupq_n_u32(0); 2]))), v135, splat(4294967295u32 as u32));
							(v183, v184, v185, v186) = (v135, v158, v134, v133);
							'l32: loop {
								'b37: {
									v187 = any(&v183);
									if v187 {
										v195 = clt_r(v184, v116);
										v196 = and_r(v183, v195);
										v197 = any(&v196);
										if v197 {
											'b43: {
												v201 = add_r(a4, mul_r(splat(24u32 as u32), v184));
												v204 = lda_u64(add64(a3, cat_w(v201, R([vdupq_n_u32(0); 2]))), v196);
												v206 = eq64(v204, splat64(18446744073709551615u64 as u64));
												v207 = and_r(v196, v206);
												v208 = bic_r(v196, v207);
												v209 = bic_r(v208, v185);
												v210 = any(&v209);
												if v210 {
													v216 = lda_u64(add64(a3, cat_w(add_r(v201, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v209);
													v220 = lda_u64(add64(a3, cat_w(add_r(v201, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v209);
													(v228, v229, v230) = (v209, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
													'l42: loop {
														'b53: {
															v231 = any(&v228);
															if v231 {
																v236 = clt_r(v229, v41);
																v237 = and_r(v228, v236);
																v238 = any(&v237);
																if v238 {
																	'b62: {
																		v245 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v229), R([vdupq_n_u32(0); 2]))), v237);
																		v246 = v245;
																		v249 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v184.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v229.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																		v254 = and_r(v249, eq64(and_r(shrv64(v220, and_r(lo::<2, 4>(cat_w(v245, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v255 = v254;
																		v256 = and_r(v237, v255);
																		v257 = any(&v256);
																		if v257 {
																			v260 = ie9233b07fcbd8188(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v256, a0, a1, v246, v220);
																			v261 = bsl_r(v256, v260, v254);
																			v264 = v261;
																			break 'b62;
																		} else {
																			v264 = v254;
																			break 'b62;
																		}
																	}
																	v265 = v264;
																	v266 = and_r(v237, v265);
																	v267 = bsl_r(v266, splat(if true { u32::MAX } else { 0 }), v230);
																	v268 = bic_r(v237, v185);
																	v269 = any(&v268);
																	if v269 {
																		v272 = bsl_r(v268, add_r(v229, splat(1u32 as u32)), v229);
																		(v228, v229, v230) = (v268, v272, v267);
																		continue 'l42;
																	} else {
																		v233 = v267;
																		break 'b53;
																	}
																} else {
																	v233 = v230;
																	break 'b53;
																}
															} else {
																v233 = v230;
																break 'b53;
															}
														}
														(v275, v276, v277) = (v209, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
														'l58: loop {
															'b72: {
																v278 = any(&v275);
																if v278 {
																	v283 = clt_r(v276, v41);
																	v284 = and_r(v275, v283);
																	v285 = any(&v284);
																	if v285 {
																		'b84: {
																			v292 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v276), R([vdupq_n_u32(0); 2]))), v284);
																			v293 = v292;
																			v296 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v184.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v276.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v302 = orr_r(v296, ne64(and_r(shrv64(v220, and_r(lo::<2, 4>(cat_w(v292, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v303 = and_r(v284, v302);
																			v304 = bic_r(v284, v303);
																			v305 = bic_r(v304, v185);
																			v306 = any(&v305);
																			if v306 {
																				'b90: {
																					v309 = v233;
																					v310 = and_r(v305, v309);
																					v311 = any(&v310);
																					if v311 {
																						v318 = ie9233b07fcbd8188(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v310, a0, a1, v293, v220);
																						v320 = bsl_r(v310, ceq_r(v318, R([vdupq_n_u32(0); 2])), v233);
																						v323 = v320;
																						break 'b90;
																					} else {
																						v323 = v233;
																						break 'b90;
																					}
																				}
																				v324 = v323;
																				v325 = and_r(v305, v324);
																				v326 = orr_r(v303, v325);
																				v327 = bic_r(v305, v326);
																				v328 = bic_r(v327, v185);
																				v329 = any(&v328);
																				if v329 {
																					v331 = fla((cx.fp as u64).wrapping_add(13824), 4);
																					v332 = i41dbef932c7a4c07(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v328, a0, a1, v293, v220, v331);
																					v334 = cne_r(v332, splat(0u32 as u32));
																					v335 = and_r(v328, v334);
																					v336 = bsl_r(v335, splat(if true { u32::MAX } else { 0 }), v277);
																					v314 = v336;
																					break 'b84;
																				} else {
																					v314 = v277;
																					break 'b84;
																				}
																			} else {
																				v314 = v277;
																				break 'b84;
																			}
																		}
																		v315 = bic_r(v284, v185);
																		v316 = any(&v315);
																		if v316 {
																			v340 = bsl_r(v315, add_r(v276, splat(1u32 as u32)), v276);
																			(v275, v276, v277) = (v315, v340, v314);
																			continue 'l58;
																		} else {
																			v280 = v314;
																			break 'b72;
																		}
																	} else {
																		v280 = v277;
																		break 'b72;
																	}
																} else {
																	v280 = v277;
																	break 'b72;
																}
															}
															if v210 {
																(v345, v346, v347, v348) = (v209, splat(0u32 as u32), v185, v186);
																'l85: loop {
																	v349 = any(&v345);
																	if v349 {
																		v352 = clt_r(v346, v41);
																		v353 = and_r(v345, v352);
																		v354 = any(&v353);
																		if v354 {
																			'b108: {
																				v361 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v346), R([vdupq_n_u32(0); 2]))), v353);
																				v362 = v361;
																				v365 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v184.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v346.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v366 = cat_w(v361, R([vdupq_n_u32(0); 2]));
																				v371 = orr_r(v365, ne64(and_r(shrv64(v220, and_r(lo::<2, 4>(v366), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v372 = and_r(v353, v371);
																				v373 = bic_r(v353, v372);
																				v374 = bic_r(v373, v347);
																				v375 = any(&v374);
																				if v375 {
																					'b111: {
																						v378 = v233;
																						v379 = and_r(v374, v378);
																						v380 = any(&v379);
																						if v380 {
																							v388 = ie9233b07fcbd8188(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v379, a0, a1, v362, v220);
																							v390 = bsl_r(v379, ceq_r(v388, R([vdupq_n_u32(0); 2])), v233);
																							v393 = v390;
																							break 'b111;
																						} else {
																							v393 = v233;
																							break 'b111;
																						}
																					}
																					v394 = v393;
																					v395 = and_r(v374, v394);
																					v396 = orr_r(v372, v395);
																					v397 = bic_r(v374, v396);
																					v398 = bic_r(v397, v347);
																					v399 = any(&v398);
																					if v399 {
																						'b122: {
																							v401 = v280;
																							v402 = and_r(v398, v401);
																							v403 = any(&v402);
																							if v403 {
																								v406 = fla((cx.fp as u64).wrapping_add(13824), 4);
																								v407 = i41dbef932c7a4c07(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v402, a0, a1, v362, v220, v406);
																								v409 = bsl_r(v402, ceq_r(v407, splat(0u32 as u32)), v280);
																								v412 = v409;
																								break 'b122;
																							} else {
																								v412 = v280;
																								break 'b122;
																							}
																						}
																						v413 = v412;
																						v414 = and_r(v398, v413);
																						v415 = orr_r(v396, v414);
																						v416 = bic_r(v398, v415);
																						v417 = bic_r(v416, v347);
																						v418 = any(&v417);
																						if v418 {
																							'b127: {
																								v420 = fla((cx.fp as u64).wrapping_add(14080), 48);
																								v421 = fla((cx.fp as u64).wrapping_add(15616), 48);
																								v422 = (l64(a0)[first(&v417) & 7] as u64);
																								v424 = eq64(a0, splat64(v422 as u64));
																								v425 = bic_r(v417, v424);
																								v426 = (l64(a1)[first(&v417) & 7] as u64);
																								v428 = eq64(a1, splat64(v426 as u64));
																								v429 = bic_r(v417, v428);
																								v430 = orr_r(v425, v429);
																								v431 = any(&v430);
																								if v431 {
																									i9024cf8dc5f0be3e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, a0, a1, v362, v220);
																									v435 = fla((cx.fp as u64).wrapping_add(33280), 48);
																									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(33280), &v417, 48);
																									break 'b127;
																								} else {
																									i49fe19507baeefb2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, v422, v426, v362, v220);
																									v439 = fla((cx.fp as u64).wrapping_add(33280), 48);
																									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(33280), &v417, 48);
																									break 'b127;
																								}
																							}
																							cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(15616), &v417, 48);
																							v443 = fla((cx.fp as u64).wrapping_add(14124), 48);
																							v444 = ld_u32(((cx.fp as u64).wrapping_add(14124)) as *const u8, iota(0), 48);
																							v446 = ceq_r(v444, splat(0u32 as u32));
																							v447 = and_r(v417, v446);
																							v448 = bsl_r(v447, splat(if false { u32::MAX } else { 0 }), v348);
																							v449 = orr_r(v347, v447);
																							v450 = bic_r(v417, v415);
																							v451 = bic_r(v450, v449);
																							v452 = any(&v451);
																							if v452 {
																								'b132: {
																									v454 = fla((cx.fp as u64).wrapping_add(17152), 8);
																									v455 = ib8acb4dddd003053(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v451, v420, v204, v216);
																									{ let i = words2(iota(0)); stj_u64(v451, v455, |j| (((cx.fp as u64).wrapping_add(17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v457 = fla((cx.fp as u64).wrapping_add(17408), 8);
																									v458 = fla((cx.fp as u64).wrapping_add(14088), 48);
																									v459 = ld_u64(((cx.fp as u64).wrapping_add(14088)) as *const u8, iota(0), 48);
																									v460 = ge64(splat64(4294967295u64 as u64), v216);
																									v463 = and_r(v460, ge64(splat64(4294967295u64 as u64), v459));
																									v464 = and_r(v451, v463);
																									v466 = shr64(mul64(v216, v459), (16u64 as u32) % 64);
																									v467 = bic_r(v451, v415);
																									v468 = bic_r(v467, v464);
																									v469 = any(&v468);
																									if v469 {
																										v473 = ge64(v216, v459);
																										v474 = bic_r(v468, v473);
																										v475 = bsl_w(v474, v459, v216);
																										v476 = bsl_w(v474, v216, v459);
																										v478 = ifadd7b84a7a7633c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v468, shr64(v475, (16u64 as u32) % 64), v476);
																										v479 = bsl_w(v468, v478, v466);
																										v482 = v479;
																										break 'b132;
																									} else {
																										v482 = v466;
																										break 'b132;
																									}
																								}
																								{ let i = words2(iota(0)); stj_u64(v451, v482, |j| (((cx.fp as u64).wrapping_add(17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v484 = fla((cx.fp as u64).wrapping_add(17664), 8);
																								{ let i = words2(iota(0)); stj_u64(v451, orr_r(v220, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v366), splat(63)))), |j| (((cx.fp as u64).wrapping_add(17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v488 = i8df4c003bb176b55(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v451, a0, a1, v484, v454, v457);
																								v490 = ceq_r(v488, R([vdupq_n_u32(0); 2]));
																								v491 = and_r(v451, v490);
																								v492 = bsl_r(v491, splat(if false { u32::MAX } else { 0 }), v448);
																								v493 = orr_r(v449, v491);
																								v494 = bic_r(v467, v493);
																								v495 = any(&v494);
																								if v495 {
																									v497 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																									v498 = ifcf21c28188f78d9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v494, a3, a4, v41, v497);
																									v500 = add_r(a4, mul_r(splat(24u32 as u32), v498));
																									v501 = ld64n((cx.fp as u64).wrapping_add(17152) as u64);
																									v503 = add64(a3, cat_w(v500, R([vdupq_n_u32(0); 2])));
																									v504 = lda_u64(v503, v494);
																									v506 = lt64(v501, v504);
																									v507 = and_r(v494, v506);
																									v508 = any(&v507);
																									if v508 {
																										v511 = ld64n((cx.fp as u64).wrapping_add(17152) as u64);
																										sta_u64(v503, v507, v511);
																										v515 = add64(a3, cat_w(add_r(v500, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v516 = ld64n((cx.fp as u64).wrapping_add(17408) as u64);
																										sta_u64(v515, v507, v516);
																										v520 = add64(a3, cat_w(add_r(v500, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
																										v521 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																										sta_u64(v520, v507, v521);
																										v526 = add64(a3, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v498)), R([vdupq_n_u32(0); 2])));
																										sta_u32(v526, v507, orr_r(v184, R(core::array::from_fn(|r| vshlq_u32(v346.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
																										(v383, v384) = (v493, v492);
																										break 'b108;
																									} else {
																										(v383, v384) = (v493, v492);
																										break 'b108;
																									}
																								} else {
																									(v383, v384) = (v493, v492);
																									break 'b108;
																								}
																							} else {
																								(v383, v384) = (v449, v448);
																								break 'b108;
																							}
																						} else {
																							(v383, v384) = (v347, v348);
																							break 'b108;
																						}
																					} else {
																						(v383, v384) = (v347, v348);
																						break 'b108;
																					}
																				} else {
																					(v383, v384) = (v347, v348);
																					break 'b108;
																				}
																			}
																			v385 = bic_r(v353, v383);
																			v386 = any(&v385);
																			if v386 {
																				v533 = bsl_r(v385, add_r(v346, splat(1u32 as u32)), v346);
																				(v345, v346, v347, v348) = (v385, v533, v383, v384);
																				continue 'l85;
																			} else {
																				(v223, v224) = (v383, v384);
																				break 'b43;
																			}
																		} else {
																			(v223, v224) = (v347, v348);
																			break 'b43;
																		}
																	} else {
																		(v223, v224) = (v347, v348);
																		break 'b43;
																	}
																}
															} else {
																(v223, v224) = (v185, v186);
																break 'b43;
															}
														}
													}
												} else {
													(v223, v224) = (v185, v186);
													break 'b43;
												}
											}
											v225 = bic_r(v196, v223);
											v226 = any(&v225);
											if v226 {
												v537 = bsl_r(v225, add_r(v184, splat(1u32 as u32)), v184);
												(v183, v184, v185, v186) = (v225, v537, v223, v224);
												continue 'l32;
											} else {
												(v189, v190) = (v223, v224);
												break 'b37;
											}
										} else {
											(v189, v190) = (v185, v186);
											break 'b37;
										}
									} else {
										(v189, v190) = (v185, v186);
										break 'b37;
									}
								}
								v191 = bic_r(v135, v189);
								v192 = any(&v191);
								if v192 {
									v540 = sub_r(v116, splat(1u32 as u32));
									v545 = lda_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v540)), R([vdupq_n_u32(0); 2]))), v191);
									v547 = eq64(v545, splat64(18446744073709551615u64 as u64));
									v548 = and_r(v191, v547);
									v549 = bsl_r(v548, splat(if false { u32::MAX } else { 0 }), v190);
									v550 = orr_r(v189, v548);
									v551 = bic_r(v191, v550);
									v552 = any(&v551);
									if v552 {
										(v557, v558, v559) = (v551, v540, splat(0u32 as u32));
										'l50: loop {
											'b61: {
												v560 = any(&v557);
												if v560 {
													v567 = add64(a3, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v558)), R([vdupq_n_u32(0); 2])));
													v568 = lda_u32(v567, v557);
													v570 = cne_r(v568, splat(4294967295u32 as u32));
													v571 = and_r(v557, v570);
													v572 = any(&v571);
													if v572 {
														v576 = bsl_r(v571, add_r(v559, splat(1u32 as u32)), v559);
														v577 = bic_r(v571, v550);
														v578 = any(&v577);
														if v578 {
															v581 = lda_u32(v567, v577);
															v583 = bsl_r(v577, and_r(v581, splat(65535u32 as u32)), v558);
															(v557, v558, v559) = (v577, v583, v576);
															continue 'l50;
														} else {
															v562 = v576;
															break 'b61;
														}
													} else {
														v562 = v559;
														break 'b61;
													}
												} else {
													v562 = v559;
													break 'b61;
												}
											}
											(v586, v587, v588, v589) = (v551, v540, v562, splat64(0u64 as u64));
											'l67: loop {
												'b81: {
													v590 = any(&v586);
													if v590 {
														v597 = add64(a3, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v587)), R([vdupq_n_u32(0); 2])));
														v598 = lda_u32(v597, v586);
														v600 = cne_r(v598, splat(4294967295u32 as u32));
														v601 = and_r(v586, v600);
														v602 = any(&v601);
														if v602 {
															v605 = add_r(a4, splat(114688u32 as u32));
															v606 = lda_u32(v597, v601);
															v611 = lda_u8(add64(a3, cat_w(add_r(v605, R(core::array::from_fn(|r| vshlq_u32(v606.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v601);
															v613 = bsl_r(v601, sub_r(v588, splat(1u32 as u32)), v588);
															v615 = lda_u32(add64(a1, splat64(56u64 as u64)), v601);
															sta_u8(add64(a5, cat_w(add_r(add_r(v615, splat(24u32 as u32)), v613), R([vdupq_n_u32(0); 2]))), v601, v611);
															v624 = bsl_w(v601, orr_r(v589, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v611, R([vdupq_n_u32(0); 2]))), splat(63)))), v589);
															v625 = bic_r(v601, v550);
															v626 = any(&v625);
															if v626 {
																v629 = lda_u32(v597, v625);
																v631 = bsl_r(v625, and_r(v629, splat(65535u32 as u32)), v587);
																(v586, v587, v588, v589) = (v625, v631, v613, v624);
																continue 'l67;
															} else {
																v592 = v624;
																break 'b81;
															}
														} else {
															v592 = v589;
															break 'b81;
														}
													} else {
														v592 = v589;
														break 'b81;
													}
												}
												'b96: {
													if v552 {
														(v634, v635) = (0u32, v562);
														'l95: loop {
															'b105: {
																v636 = (v634 as u64);
																v640 = eq64(and_r(shr64(v592, (v636 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v641 = and_r(v551, v640);
																v642 = any(&v641);
																if v642 {
																	v649 = lda_u32(add64(a1, splat64(56u64 as u64)), v641);
																	v653 = add64(a5, cat_w(add_r(add_r(v649, splat(24u32 as u32)), v635), R([vdupq_n_u32(0); 2])));
																	sta_u8(v653, v641, splat(((v634 as u8)) as u32));
																	v657 = bsl_r(v641, add_r(v635, splat(1u32 as u32)), v635);
																	v660 = v657;
																	break 'b105;
																} else {
																	v660 = v635;
																	break 'b105;
																}
															}
															if v552 {
																v662 = v634.wrapping_add(1u32);
																if v552 {
																	if ((v662 < 64u32)) {
																		(v634, v635) = (v662, v660);
																		continue 'l95;
																	} else {
																		break 'b96;
																	}
																} else {
																	break 'b96;
																}
															} else {
																break 'b96;
															}
														}
													} else {
														break 'b96;
													}
												}
												v644 = bsl_r(v551, splat(if true { u32::MAX } else { 0 }), v549);
												v114 = v644;
												break 'b14;
											}
										}
									} else {
										v114 = v549;
										break 'b14;
									}
								} else {
									v114 = v190;
									break 'b14;
								}
							}
						} else {
							v114 = v133;
							break 'b14;
						}
					}
				} else {
					v114 = v108;
					break 'b14;
				}
			} else {
				v114 = v42;
				break 'b14;
			}
		}
		return v114;
	}
}

