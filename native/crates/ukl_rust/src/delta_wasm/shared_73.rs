//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_source_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifd33ef4a14fd018a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v56: u64;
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
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: R<4>;
	let mut v199: R<4>;
	let mut v200: R<2>;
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
	let mut v211: R<2>;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v246: R<2>;
	let mut v249: u32;
	let mut v250: u64;
	let mut v251: u64;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v274: u32;
	let mut v275: u64;
	let mut v276: u64;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v286: R<2>;
	v13 = k;
	v56 = 0u64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v124 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v110, v63, v123);
			v126 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v127 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v110, v63, v126);
			v129 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v133 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v129 as u32), v91), splat(3u32 as u32))));
			v136 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v110, v133), 1);
			v137 = (((v80 as u64)) as *const u32).read_unaligned();
			v140 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v136.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
			v141 = and_r(v110, v140);
			v142 = orr_r(v109, v141);
			v143 = bic_r(v110, v142);
			v144 = any(&v143);
			if v144 {
				v147 = v77.wrapping_add(20u64);
				v148 = (((v147 as u64)) as *const u32).read_unaligned();
				v149 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v143, v63, v148);
				v150 = i0d44c202ff2ec7f0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v143, v124, v149, v127, v91, v137, 1u32);
				v152 = ceq_r(v150, splat(4294967295u32 as u32));
				v153 = and_r(v143, v152);
				v154 = orr_r(v142, v153);
				v155 = bic_r(v143, v154);
				v156 = any(&v155);
				if v156 {
					'b17: {
						v159 = (cx.fp as u64).wrapping_add(21248);
						v160 = v77.wrapping_add(24u64);
						v161 = (((v160 as u64)) as *const u32).read_unaligned();
						v162 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v161);
						v164 = (((v77.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v165 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v164);
						v167 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v171 = (((v77.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v172 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v171);
						v173 = (cx.fp as u64).wrapping_add(23040);
						i25af0ca7ff695dab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v77, v162, v165, 8u32, v167, v169, v172);
						v175 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v175 as u64) as *const u8, (v173 as u64) as *mut u8, 56);
						core::ptr::copy((v173 as u64) as *const u8, (v159 as u64) as *mut u8, 56);
						v178 = if9575a5c5830a4eb(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v124, v127, v91, v137);
						v179 = v178;
						v180 = and_r(v155, v179);
						v181 = bic_r(v155, v179);
						v182 = any(&v180);
						if v182 {
							v186 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v187 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v180, v63, v186);
							v190 = v187;
							break 'b17;
						} else {
							v190 = v56;
							break 'b17;
						}
					}
					'b20: {
						v191 = any(&v181);
						if v191 {
							v194 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v195 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v181, v63, v194);
							v196 = bsl_w(v181, splat64(v195 as u64), splat64(v190 as u64));
							v199 = v196;
							break 'b20;
						} else {
							v199 = splat64(v190 as u64);
							break 'b20;
						}
					}
					v200 = and_r(v136, splat(268435455u32 as u32));
					v201 = v77.wrapping_add(8u64);
					v202 = (((v201 as u64)) as *const u32).read_unaligned();
					v203 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v202);
					v204 = v77.wrapping_add(12u64);
					v205 = (((v204 as u64)) as *const u32).read_unaligned();
					v206 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v205);
					v207 = (((v147 as u64)) as *const u32).read_unaligned();
					v208 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v207);
					v209 = (((v160 as u64)) as *const u32).read_unaligned();
					v210 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v209);
					v211 = i4687ce2df722b394(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v124, v203, v206, v208, v210, v159, v127, v91, v150, 1u32);
					v212 = (((v201 as u64)) as *const u32).read_unaligned();
					v213 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v212);
					v214 = (((v204 as u64)) as *const u32).read_unaligned();
					v215 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v214);
					v216 = (((v147 as u64)) as *const u32).read_unaligned();
					v217 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v216);
					v218 = (((v160 as u64)) as *const u32).read_unaligned();
					v219 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v218);
					v220 = i771dd6502ed05185(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, splat64(v63 as u64), splat64(v124 as u64), splat64(v213 as u64), splat64(v215 as u64), splat64(v217 as u64), splat64(v219 as u64), splat64(v159 as u64), splat64(v127 as u64), v91, v150, 1u32, v199, v200);
					v221 = add_r(v200, v220);
					(v223, v224) = (v155, v221);
					'l21: loop {
						'b26: {
							v225 = any(&v223);
							if v225 {
								v236 = clt_r(v224, add_r(v200, v211));
								v237 = and_r(v223, v236);
								v238 = any(&v237);
								if v238 {
									ic5025efb400a39d6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v237, v199, v224);
									v242 = bic_r(v237, v154);
									v243 = any(&v242);
									if v243 {
										v246 = add_r(v224, splat(1u32 as u32));
										(v223, v224) = (v242, v246);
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
							v227 = ceq_r(v178, R([vdupq_n_u32(0); 2]));
							v229 = and_r(v227, cne_r(v220, splat(0u32 as u32)));
							v230 = v229;
							v231 = and_r(v155, v230);
							v232 = any(&v231);
							if v232 {
								v249 = (((v160 as u64)) as *const u32).read_unaligned();
								v250 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v231, v63, v249);
								v251 = v250.wrapping_add(328u64);
								v252 = { let a = [(v251 as u64); 8]; let xs = words2(v220); let ys = [0; 8]; let b = bits(&v231); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v255 = clt_r(add_r(v252, v220), v252);
								v256 = and_r(v231, v255);
								v257 = any(&v256);
								if v257 {
									{ let b = bits(&v256); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v251.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b33;
								} else {
									break 'b33;
								}
							} else {
								break 'b33;
							}
						}
						'b36: {
							if v232 {
								v265 = ic5e03dee3924ecce(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v231, v124, v150);
								v266 = bsl_r(v231, v265, v229);
								v269 = v266;
								break 'b36;
							} else {
								v269 = v229;
								break 'b36;
							}
						}
						v270 = v269;
						v271 = and_r(v155, v270);
						v272 = any(&v271);
						if v272 {
							v274 = (((v160 as u64)) as *const u32).read_unaligned();
							v275 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v271, v63, v274);
							v276 = v275.wrapping_add(376u64);
							v277 = { let a = [(v276 as u64); 8]; let xs = words2(v220); let ys = [0; 8]; let b = bits(&v271); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v280 = clt_r(add_r(v277, v220), v277);
							v281 = and_r(v271, v280);
							v282 = any(&v281);
							if v282 {
								{ let b = bits(&v281); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v276.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifd730bc23a8d4b58(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i89c39d3e401e9a13(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_pscan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ife0f8afb458103c5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = icb47151174cbb918(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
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

/// `ukl_ld_window`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ife290dc6785afce4(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v67: R<4>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 2]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 2])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<2, 4>(cat_w(v49, R([vdupq_n_u32(0); 2]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 2]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `state_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ife2a0604df7fff10(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(v21, v22, v23, v24, v25, v26, v27) = (v0, a1, splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v21);
					if v28 {
						v34 = cne_r(v22, splat(4294967295u32 as u32));
						v35 = and_r(v21, v34);
						v36 = any(&v35);
						if v36 {
							'b12: {
								v39 = fla((cx.fp as u64).wrapping_add(8960), 80);
								v40 = (l64(a0)[first(&v35) & 7] as u64);
								v42 = eq64(a0, splat64(v40 as u64));
								v43 = bic_r(v35, v42);
								v44 = any(&v43);
								if v44 {
									i4645fe5f6341f6c1(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v35, a0, v22);
									v48 = fla((cx.fp as u64).wrapping_add(20992), 80);
									cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v35, 80);
									break 'b12;
								} else {
									i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v35, v40, v22);
									v52 = fla((cx.fp as u64).wrapping_add(20992), 80);
									cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v35, 80);
									break 'b12;
								}
							}
							v56 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
							v58 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v60 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v61 = bsl_r(v35, v56, v23);
							v62 = bsl_r(v35, v58, v24);
							v63 = bsl_r(v35, v60, v25);
							v65 = cge_r(a2, v61);
							v66 = and_r(v35, v65);
							v68 = clt_r(a2, v62);
							v69 = bic_r(v66, v68);
							v71 = bsl_r(v66, bsl_r(v69, splat(4294967295u32 as u32), v22), v26);
							v72 = orr_r(v27, v66);
							v73 = bic_r(v35, v72);
							v74 = bsl_r(v73, v63, v22);
							(v21, v22, v23, v24, v25, v26, v27) = (v73, v74, v61, v62, v63, v71, v72);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v30 = bic_r(v0, v27);
				v31 = bsl_r(v30, splat(4294967295u32 as u32), v26);
				v19 = v31;
				break 'b4;
			}
		} else {
			v17 = i97b1f2ec80379b3b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `sk_label_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ife4f0e1dc3a9ba46(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			i29c3ff29dd082446(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v17 = i05f1bc95d8effd0a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `layer_part`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifec28fd3821a5f42(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v15 = add64(a0, splat64(8u64 as u64));
			v16 = lda_u64(v15, v1);
			v18 = lda_u32(add64(v16, splat64(8u64 as u64)), v1);
			v19 = lda_u64(v15, v1);
			v20 = i5df56efb806d8142(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v19);
			(v26, v27, v28) = (v1, v18, v20);
			'l3: loop {
				'b9: {
					v29 = any(&v26);
					if v29 {
						v37 = clt_r(v27, v28);
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v43 = R(core::array::from_fn(|r| vshlq_u32(add_r(v27, v28).0[r], vdupq_n_s32(-1))));
							v44 = lda_u64(v15, v38);
							v45 = i133d5d784c23d34f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v38, v44, 0u32, v43, splat(0u32 as u32), 0u64);
							v48 = lt64s(v45, a1);
							v49 = and_r(v38, v48);
							v50 = bic_r(v38, v48);
							v52 = bsl_r(v49, add_r(v43, splat(1u32 as u32)), v27);
							v53 = bsl_r(v50, v43, v28);
							(v26, v27, v28) = (v38, v52, v53);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v31 = clt_r(v27, v20);
					v32 = v31;
					v33 = and_r(v1, v32);
					v34 = any(&v33);
					if v34 {
						v56 = lda_u64(v15, v33);
						v57 = i133d5d784c23d34f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v33, v56, 0u32, v27, splat(0u32 as u32), 0u64);
						v60 = bsl_r(v33, eq64(v57, a1), v31);
						v63 = v60;
						break 'b12;
					} else {
						v63 = v31;
						break 'b12;
					}
				}
				v64 = v63;
				v65 = bic_r(v1, v64);
				v66 = bsl_r(v65, splat(4294967295u32 as u32), v27);
				v24 = v66;
				break 'b4;
			}
		} else {
			v22 = i0cef4f17f618b1fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `wv_cell`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifecf3adcce4499a8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: i64;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v219: u64;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: i64;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v241: R<4>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v252: u64;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v275: R<4>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: R<2>;
	let mut v288: R<4>;
	let mut v293: u64;
	let mut v295: R<2>;
	let mut v300: R<2>;
	let mut v302: R<4>;
	let mut v303: R<2>;
	let mut v289: R<2>;
	let mut v291: R<4>;
	'b5: {
		v2 = k;
		v33 = ceq_r(a5, splat(0u32 as u32));
		v34 = and_r(v2, v33);
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v39 = ceq_r(a3, splat(6u32 as u32));
			v40 = and_r(v35, v39);
			v41 = a1.wrapping_add(16u64);
			v42 = (((base_on(&v40, (v41 as u64)) as u64)) as *const u64).read_unaligned();
			v43 = ceq_r(a5, splat(1u32 as u32));
			v44 = v43;
			v45 = bic_r(v40, v44);
			v46 = bsl_r(v45, splat(324u32 as u32), splat(320u32 as u32));
			v49 = ld_u32(base_on(&v40, 0u64.wrapping_add((v42 as u64))), ix_on(v40, v46), 1);
			v51 = bsl_w(v40, cat_w(v49, R([vdupq_n_u32(0); 2])), a2);
			v52 = orr_r(v34, v40);
			v53 = bic_r(v35, v52);
			v54 = any(&v53);
			if v54 {
				'b8: {
					v59 = cle_r(a3, splat(1u32 as u32));
					v60 = ceq_r(a5, splat(2u32 as u32));
					v62 = and_r(v59, v60);
					v63 = and_r(v53, v62);
					v64 = any(&v63);
					if v64 {
						v68 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						v69 = a1.wrapping_add(8u64);
						v70 = (((v69 as u64)) as *const u64).read_unaligned();
						v71 = a1.wrapping_add(40u64);
						v72 = (((v69 as u64)) as *const u64).read_unaligned();
						v73 = ice38525a99021318(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v63, v70, v71, v72, a4);
						v75 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v73));
						v78 = ld_u32((0u64.wrapping_add((v68 as u64))) as *const u8, ix_on(v63, v75), 1);
						v81 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v78, splat(65535u32 as u32))));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v81), 1);
						v86 = bsl_w(v63, cat_w(v84, R([vdupq_n_u32(0); 2])), v51);
						v87 = orr_r(v52, v63);
						(v90, v91) = (v87, v86);
						break 'b8;
					} else {
						(v90, v91) = (v52, v51);
						break 'b8;
					}
				}
				v92 = bic_r(v53, v90);
				v93 = any(&v92);
				if v93 {
					'b13: {
						v95 = ceq_r(a3, splat(0u32 as u32));
						v96 = ceq_r(a5, splat(3u32 as u32));
						v98 = and_r(v95, v96);
						v99 = and_r(v92, v98);
						v100 = any(&v99);
						if v100 {
							v103 = a1.wrapping_add(8u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							v105 = a1.wrapping_add(40u64);
							v106 = (((v103 as u64)) as *const u64).read_unaligned();
							v107 = ib82a2f60989276a1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v99, v104, v105, v106, a4);
							v109 = bsl_w(v99, cat_w(v107, R([vdupq_n_u32(0); 2])), v91);
							v110 = orr_r(v90, v99);
							(v113, v114) = (v110, v109);
							break 'b13;
						} else {
							(v113, v114) = (v90, v91);
							break 'b13;
						}
					}
					v115 = bic_r(v92, v113);
					v116 = any(&v115);
					if v116 {
						'b18: {
							v120 = and_r(v95, ceq_r(a5, splat(4u32 as u32)));
							v121 = and_r(v115, v120);
							v122 = any(&v121);
							if v122 {
								v125 = a1.wrapping_add(8u64);
								v126 = (((v125 as u64)) as *const u64).read_unaligned();
								v127 = a1.wrapping_add(40u64);
								v128 = (((v125 as u64)) as *const u64).read_unaligned();
								v129 = ibab55ca5b5d3b5fc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v121, v126, v127, v128, a4);
								v131 = bsl_w(v121, cat_w(v129, R([vdupq_n_u32(0); 2])), v114);
								v132 = orr_r(v113, v121);
								(v135, v136) = (v132, v131);
								break 'b18;
							} else {
								(v135, v136) = (v113, v114);
								break 'b18;
							}
						}
						v137 = bic_r(v115, v135);
						v138 = any(&v137);
						if v138 {
							'b23: {
								v140 = ceq_r(a3, splat(2u32 as u32));
								v141 = ceq_r(a3, splat(3u32 as u32));
								v144 = and_r(orr_r(v140, v141), v43);
								v145 = and_r(v137, v144);
								v146 = any(&v145);
								if v146 {
									v149 = a1.wrapping_add(8u64);
									v150 = (((v149 as u64)) as *const u64).read_unaligned();
									v151 = a1.wrapping_add(40u64);
									v152 = (((v149 as u64)) as *const u64).read_unaligned();
									v153 = i4ad5cef0bd4ff348(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v145, v150, v151, v152, a4);
									v155 = ceq_r(v153, splat(4294967295u32 as u32));
									v156 = bic_r(v145, v155);
									v157 = bsl_r(v156, v153, splat(4294967295u32 as u32));
									v159 = ceq_r(v157, splat(4294967295u32 as u32));
									v160 = bic_r(v145, v159);
									v161 = ((-1i64 as i32) as i64);
									v164 = bsl_w(v145, bsl_w(v160, cat_w(v157, R([vdupq_n_u32(0); 2])), splat64(v161 as u64)), v136);
									v165 = orr_r(v135, v145);
									(v168, v169) = (v165, v164);
									break 'b23;
								} else {
									(v168, v169) = (v135, v136);
									break 'b23;
								}
							}
							v170 = bic_r(v137, v168);
							v171 = any(&v170);
							if v171 {
								'b28: {
									v174 = and_r(v140, v60);
									v175 = and_r(v170, v174);
									v176 = any(&v175);
									if v176 {
										v180 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
										v181 = a1.wrapping_add(8u64);
										v182 = (((v181 as u64)) as *const u64).read_unaligned();
										v183 = a1.wrapping_add(40u64);
										v184 = (((v181 as u64)) as *const u64).read_unaligned();
										v185 = ice38525a99021318(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v175, v182, v183, v184, a4);
										v187 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v185));
										v190 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v175, v187), 1);
										v196 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v190, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v199 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v175, v196), 1);
										v201 = bsl_w(v175, cat_w(v199, R([vdupq_n_u32(0); 2])), v169);
										v202 = orr_r(v168, v175);
										(v205, v206) = (v202, v201);
										break 'b28;
									} else {
										(v205, v206) = (v168, v169);
										break 'b28;
									}
								}
								v207 = bic_r(v170, v205);
								v208 = any(&v207);
								if v208 {
									'b35: {
										v211 = and_r(v141, v96);
										v212 = and_r(v207, v211);
										v213 = any(&v212);
										if v213 {
											'b36: {
												v216 = a1.wrapping_add(8u64);
												v217 = (((v216 as u64)) as *const u64).read_unaligned();
												v218 = a1.wrapping_add(40u64);
												v219 = (((v216 as u64)) as *const u64).read_unaligned();
												v220 = i4ad5cef0bd4ff348(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v212, v217, v218, v219, a4);
												v222 = ceq_r(v220, splat(4294967295u32 as u32));
												v223 = bic_r(v212, v222);
												v224 = bsl_r(v223, v220, splat(4294967295u32 as u32));
												v226 = ceq_r(v224, splat(4294967295u32 as u32));
												v227 = bic_r(v212, v226);
												v228 = ((-1i64 as i32) as i64);
												v229 = any(&v227);
												if v229 {
													v237 = i86f5e56711304012(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v227, a1, v224, a4);
													v238 = bsl_w(v227, v237, splat64(v228 as u64));
													v241 = v238;
													break 'b36;
												} else {
													v241 = splat64(v228 as u64);
													break 'b36;
												}
											}
											v242 = bsl_w(v212, v241, v206);
											v243 = orr_r(v205, v212);
											(v232, v233) = (v243, v242);
											break 'b35;
										} else {
											(v232, v233) = (v205, v206);
											break 'b35;
										}
									}
									v234 = bic_r(v207, v232);
									v235 = any(&v234);
									if v235 {
										'b41: {
											v247 = and_r(ceq_r(a3, splat(4u32 as u32)), v60);
											v248 = and_r(v234, v247);
											v249 = any(&v248);
											if v249 {
												v252 = (((v41 as u64)) as *const u64).read_unaligned();
												v254 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v257 = ld_u32((0u64.wrapping_add((v252 as u64))) as *const u8, ix_on(v248, v254), 1);
												v259 = bsl_w(v248, cat_w(v257, R([vdupq_n_u32(0); 2])), v233);
												v260 = orr_r(v232, v248);
												(v263, v264) = (v260, v259);
												break 'b41;
											} else {
												(v263, v264) = (v232, v233);
												break 'b41;
											}
										}
										v265 = bic_r(v234, v263);
										v266 = any(&v265);
										if v266 {
											'b48: {
												v270 = and_r(ceq_r(a3, splat(5u32 as u32)), v60);
												v271 = and_r(v265, v270);
												v272 = any(&v271);
												if v272 {
													v275 = fla((cx.fp as u64).wrapping_add(1536), 8);
													{ let i = words2(iota(0)); stj_u64(v271, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v277 = ia83ce4fe1829da8b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v271, splat64(a1 as u64), a4, v275);
													v278 = v277;
													v279 = and_r(v271, v278);
													v280 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
													v281 = bsl_w(v279, v280, v264);
													v282 = orr_r(v263, v279);
													v283 = bic_r(v271, v282);
													v284 = any(&v283);
													if v284 {
														v293 = (((v41 as u64)) as *const u64).read_unaligned();
														v295 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v300 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v293 as u64))) as *const u8, ix_on(v283, v295), 1);
														v302 = bsl_w(v283, cat_w(v300, R([vdupq_n_u32(0); 2])), v281);
														v303 = orr_r(v282, v283);
														(v287, v288) = (v303, v302);
														break 'b48;
													} else {
														(v287, v288) = (v282, v281);
														break 'b48;
													}
												} else {
													(v287, v288) = (v263, v264);
													break 'b48;
												}
											}
											v289 = bic_r(v265, v287);
											v291 = bsl_w(v289, cat_w(a4, R([vdupq_n_u32(0); 2])), v288);
											v57 = v291;
											break 'b5;
										} else {
											v57 = v264;
											break 'b5;
										}
									} else {
										v57 = v233;
										break 'b5;
									}
								} else {
									v57 = v206;
									break 'b5;
								}
							} else {
								v57 = v169;
								break 'b5;
							}
						} else {
							v57 = v136;
							break 'b5;
						}
					} else {
						v57 = v114;
						break 'b5;
					}
				} else {
					v57 = v91;
					break 'b5;
				}
			} else {
				v57 = v51;
				break 'b5;
			}
		} else {
			v57 = a2;
			break 'b5;
		}
	}
	return v57;
}

/// `wv_xfits`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iff108ef09f0e193b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v28: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	(v20, v21, v22, v23) = (v2, 0u32, splat(if v18 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v31 = add64(a0, splat64(176u64 as u64));
				v32 = lda_u64(v31, v20);
				v36 = lda_u32(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v20);
				v38 = clt_r(splat(v21 as u32), v36);
				v39 = and_r(v20, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						v46 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v21))) as u32));
						v47 = lda_u64(v31, v39);
						v50 = lda_u32(add64(v47, cat_w(v46, R([vdupq_n_u32(0); 2]))), v39);
						v52 = ceq_r(v50, splat(3u32 as u32));
						v53 = and_r(v39, v52);
						v54 = bic_r(v39, v52);
						v55 = any(&v53);
						if v55 {
							v58 = add64(a0, splat64(184u64 as u64));
							v59 = lda_u64(v58, v53);
							v60 = i36db29720640152a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a0, v59, a2, a3, a4, splat(v21 as u32));
							v61 = lda_u64(v58, v53);
							v62 = lda_u64(v31, v53);
							v66 = lda_u32(add64(v62, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
							v69 = i36db29720640152a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a0, v61, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v71 = ne64(v60, v69);
							v72 = and_r(v53, v71);
							v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v22);
							v74 = orr_r(v23, v72);
							(v77, v78) = (v73, v74);
							break 'b9;
						} else {
							(v77, v78) = (v22, v23);
							break 'b9;
						}
					}
					'b14: {
						v79 = any(&v54);
						if v79 {
							'b15: {
								v81 = i2cf69a097b4a6d8e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, a1, v21);
								v82 = v81;
								v83 = and_r(v54, v82);
								v84 = any(&v83);
								if v84 {
									v93 = lda_u64(add64(a0, splat64(184u64 as u64)), v83);
									v94 = i36db29720640152a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v83, a0, v93, a2, a3, a4, splat(v21 as u32));
									v95 = i5363c732c8315af5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v83, a0, a1, v21);
									v97 = bsl_r(v83, ne64(v94, v95), v81);
									v100 = v97;
									break 'b15;
								} else {
									v100 = v81;
									break 'b15;
								}
							}
							v101 = v100;
							v102 = and_r(v54, v101);
							v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v77);
							v104 = orr_r(v78, v102);
							(v87, v88) = (v104, v103);
							break 'b14;
						} else {
							(v87, v88) = (v78, v77);
							break 'b14;
						}
					}
					v89 = bic_r(v39, v87);
					v90 = any(&v89);
					if v90 {
						v106 = v21.wrapping_add(1u32);
						(v20, v21, v22, v23) = (v89, v106, v88, v87);
						continue 'l1;
					} else {
						(v26, v27) = (v87, v88);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v2, v26);
		return bsl_r(v28, splat(if true { u32::MAX } else { 0 }), v27);
	}
}

/// `cache_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iff17553a6dcc2a7f(cx: Cx, k: R<2>, a0: R<2>, a1: u32, a2: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 2]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<2, 4>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `doc_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iff3c5d90e538f0dc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<2>;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	v3 = k;
	v9 = (cx.fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v16);
	v18 = (cx.fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (cx.fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(20224), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v13.wrapping_add(((v14 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20224)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(20232), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v17.wrapping_add(((v19 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20232)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(20240), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v24 as u64), |j| (((cx.fp as u64).wrapping_add(20240)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(20248), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v27 as u64), |j| (((cx.fp as u64).wrapping_add(20248)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(20256), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(20256)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v42 = ld_u64(((cx.fp as u64).wrapping_add(20232)) as *const u8, iota(0), 176);
	ic2440c71df356882(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v3, v42, splat64(v21 as u64), add64(v28, splat64(40u64 as u64)));
	v45 = fla((cx.fp as u64).wrapping_add(26112), 176);
	cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(20224), &v3, 176);
	v47 = fla((cx.fp as u64).wrapping_add(7168), 176);
	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(26112), &v3, 176);
	v49 = fla((cx.fp as u64).wrapping_add(12800), 176);
	cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(7168), &v3, 176);
	return ;
}

/// `cache_commit_commit`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iff7314e8b3a293c7(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	iad92bb177bb050db(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iff93b1bf65c7c391(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: i64;
	let mut v21: i64;
	let mut v23: u32;
	let mut v30: u8;
	let mut v31: u32;
	let mut v34: u32;
	let mut v43: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	'b3: {
		v0 = k;
		v15 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v21 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v23 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((a2 < 64u32)) {
			v30 = (((v15.wrapping_add(((v17.wrapping_add(1960u32).wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
			v31 = (v30 as u32);
			v34 = v31;
			break 'b3;
		} else {
			v34 = 255u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v34 != 255u32)) {
			v43 = splat(v34 as u32);
			break 'b6;
		} else {
			v38 = if1921d117d110576(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, a1, a2);
			v39 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v23, v38, 2u32);
			v40 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v23, v38, 3u32);
			v41 = i5ca7312a24d48d31(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, splat64(v19 as u64), splat64(v21 as u64), v39, v40);
			v43 = v41;
			break 'b6;
		}
	}
	return v43;
}

/// `order_rank_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iffd946e2141b8960(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v4: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v105: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: u32;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<4>;
	v4 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v4, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v4, v94);
		v96 = bic_r(v4, v95);
		v97 = any(&v96);
		if v97 {
			v108 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v109 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i9edf1ef5a3f4dcfe(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v49, v63, v66);
			v111 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v96, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v96, 144);
			v115 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(44u64)) as *const u8, iota(0), 144);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(108u64)) as *const u8, iota(0), 144);
			v119 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v120 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v49, v119);
			v121 = i91b2b16d9a8d6513(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v108);
			v122 = (((cx.fp as u64).wrapping_add(24576).wrapping_add(108u64).wrapping_add(first(&v96) as u64 * 144)) as *const u32).read_unaligned();
			v123 = if6aa73bad8e0d7a5(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v108, v122, v77);
			v125 = add_r(v121, mul_r(splat(4u32 as u32), v123));
			v127 = add64(splat64(v120 as u64), cat_w(v125, R([vdupq_n_u32(0); 2])));
			{ let i = words2(v125); stj_u32(v96, add_r(v115, v77), |j| ((0u64.wrapping_add((v120 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

