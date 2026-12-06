//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_source_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaab456fe9e7cd866(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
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
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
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
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v246: R<1>;
	let mut v249: u32;
	let mut v250: u64;
	let mut v251: u64;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v274: u32;
	let mut v275: u64;
	let mut v276: u64;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v286: R<1>;
	v13 = k;
	v56 = 0u64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a5, a3, v69);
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
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v110, v63, v123);
			v126 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v110, v63, v126);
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
				v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v143, v63, v148);
				v150 = i5fb876f8ac967a10(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v143, v124, v149, v127, v91, v137, 1u32);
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
						v162 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v161);
						v164 = (((v77.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v165 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v164);
						v167 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v171 = (((v77.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v172 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v171);
						v173 = (cx.fp as u64).wrapping_add(23040);
						i0ec8fdd2d15a0caa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v77, v162, v165, 8u32, v167, v169, v172);
						v175 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v175 as u64) as *const u8, (v173 as u64) as *mut u8, 56);
						core::ptr::copy((v173 as u64) as *const u8, (v159 as u64) as *mut u8, 56);
						v178 = i472e3da6c54709c7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v124, v127, v91, v137);
						v179 = v178;
						v180 = and_r(v155, v179);
						v181 = bic_r(v155, v179);
						v182 = any(&v180);
						if v182 {
							v186 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v180, v63, v186);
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
							v195 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v181, v63, v194);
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
					v203 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v202);
					v204 = v77.wrapping_add(12u64);
					v205 = (((v204 as u64)) as *const u32).read_unaligned();
					v206 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v205);
					v207 = (((v147 as u64)) as *const u32).read_unaligned();
					v208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v207);
					v209 = (((v160 as u64)) as *const u32).read_unaligned();
					v210 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v209);
					v211 = i7e561f4eeba4c2b2(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v124, v203, v206, v208, v210, v159, v127, v91, v150, 1u32);
					v212 = (((v201 as u64)) as *const u32).read_unaligned();
					v213 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v212);
					v214 = (((v204 as u64)) as *const u32).read_unaligned();
					v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v214);
					v216 = (((v147 as u64)) as *const u32).read_unaligned();
					v217 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v216);
					v218 = (((v160 as u64)) as *const u32).read_unaligned();
					v219 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v218);
					v220 = ieb78f6b7f600eddc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, splat64(v63 as u64), splat64(v124 as u64), splat64(v213 as u64), splat64(v215 as u64), splat64(v217 as u64), splat64(v219 as u64), splat64(v159 as u64), splat64(v127 as u64), v91, v150, 1u32, v199, v200);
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
									ib4244bc04bf21cc1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v237, v199, v224);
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
							v227 = ceq_r(v178, R([vdupq_n_u32(0); 1]));
							v229 = and_r(v227, cne_r(v220, splat(0u32 as u32)));
							v230 = v229;
							v231 = and_r(v155, v230);
							v232 = any(&v231);
							if v232 {
								v249 = (((v160 as u64)) as *const u32).read_unaligned();
								v250 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v231, v63, v249);
								v251 = v250.wrapping_add(328u64);
								v252 = { let a = [(v251 as u64); 8]; let xs = words1(v220); let ys = [0; 8]; let b = bits(&v231); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v255 = clt_r(add_r(v252, v220), v252);
								v256 = and_r(v231, v255);
								v257 = any(&v256);
								if v257 {
									{ let b = bits(&v256); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v251.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
								v265 = i987106eee132ef8c(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v231, v124, v150);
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
							v275 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v271, v63, v274);
							v276 = v275.wrapping_add(376u64);
							v277 = { let a = [(v276 as u64); 8]; let xs = words1(v220); let ys = [0; 8]; let b = bits(&v271); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v280 = clt_r(add_r(v277, v220), v277);
							v281 = and_r(v271, v280);
							v282 = any(&v281);
							if v282 {
								{ let b = bits(&v281); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v276.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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

/// `wave_join_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaab9dc94af7f40a6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `text_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaf0c50499a994f2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(1536), 40);
	v11 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v13 = fla((cx.fp as u64).wrapping_add(8472), 40);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(8476), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(8480), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(8484), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(9728), 40);
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v25 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(2816), &v1, 40);
	v28 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v31 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v37 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v1, 40);
	(v41, v42, v43) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v44 = i2a1592d8d0f6af4d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v10);
		v45 = i2a1592d8d0f6af4d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v28);
		v47 = cne_r(v44, v45);
		v48 = and_r(v41, v47);
		v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v42);
		v50 = orr_r(v43, v48);
		v51 = bic_r(v41, v50);
		v53 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v44.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v54 = and_r(v51, v53);
		v56 = bsl_r(v54, ceq_r(v44, splat((-1i64 as i32) as u32)), v49);
		v57 = orr_r(v50, v54);
		v58 = bic_r(v41, v57);
		v59 = any(&v58);
		if v59 {
			(v41, v42, v43) = (v58, v56, v57);
			continue 'l1;
		} else {
			return v56;
		}
	}
}

/// `named_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab081855763a1d24(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v85: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v72: R<2>;
	let mut v75: u32;
	let mut v95: u32;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(7424), 12);
	zrob((cx.fp as u64).wrapping_add(7424), &v0, 12);
	v17 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v17, |j| (((cx.fp as u64).wrapping_add(7424)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(7428), 12);
	v21 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v21, |j| (((cx.fp as u64).wrapping_add(7428)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(7432), 12);
	v25 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64).wrapping_add(7432)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
	(v28, v29) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v30 = any(&v0);
			if v30 {
				v32 = 0u32;
				'l4: loop {
					'b10: {
						v33 = fla((cx.fp as u64).wrapping_add(8448), 32);
						v35 = ((v32 as u64)).wrapping_mul(8u64);
						v36 = add64(v33, splat64(v35 as u64));
						v37 = lda_u64(a1, v0);
						v38 = lo::<1, 2>(v37);
						v40 = ((v28 as u64)).wrapping_mul(4u64);
						v42 = ld_u32(((cx.fp as u64).wrapping_add(7424).wrapping_add((v40 as u64))) as *const u8, iota(0), 12);
						v43 = add_r(v42, splat(v32 as u32));
						v44 = i42b42911c2d0afc1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v38, a2);
						v45 = fla((cx.fp as u64).wrapping_add(17152), 80);
						v46 = (l64(a0)[first(&v0) & 7] as u64);
						v48 = eq64(a0, splat64(v46 as u64));
						v49 = bic_r(v0, v48);
						v50 = any(&v49);
						if v50 {
							i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v44);
							v65 = fla((cx.fp as u64).wrapping_add(29184), 80);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v0, 80);
							break 'b10;
						} else {
							ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, v46, v44);
							v69 = fla((cx.fp as u64).wrapping_add(29184), 80);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v0, 80);
							break 'b10;
						}
					}
					v72 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, v45, a2, v43);
					{ let i = words1(iota(0)); stj_u64(v0, v72, |j| (((cx.fp as u64).wrapping_add(8448).wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					if v30 {
						v75 = v32.wrapping_add(1u32);
						if v30 {
							if ((v75 < 4u32)) {
								v32 = v75;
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
		'b11: {
			v53 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
			v54 = lo::<1, 2>(v53);
			v55 = fla((cx.fp as u64).wrapping_add(8448), 32);
			v56 = fla((cx.fp as u64).wrapping_add(9472), 12);
			v57 = idda9e51145b02091(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v54, v55, v56);
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = any(&v59);
			if v60 {
				v85 = bsl_r(v59, orr_r(v29, splat(1u32.wrapping_shl(v28 as u32) as u32)), v29);
				v88 = add64(a3, splat64((((v28 as u64)).wrapping_mul(4u64)) as u64));
				v89 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 12);
				sta_u32(v88, v59, v89);
				v93 = v85;
				break 'b11;
			} else {
				v93 = v29;
				break 'b11;
			}
		}
		if v30 {
			v95 = v28.wrapping_add(1u32);
			if v30 {
				if ((v95 < 3u32)) {
					(v28, v29) = (v95, v93);
					continue 'l1;
				} else {
					return v93;
				}
			} else {
				return v93;
			}
		} else {
			return v93;
		}
	}
}

/// `order_fences`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab40d3926615721a(cx: Cx) {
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
	ia79fd59e44b2d7f6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab6719303f5a477a(cx: Cx) {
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
	i64caa2e23a891ed4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `drop_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabb7633e1010f5ed(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: bool;
	let mut v58: bool;
	let mut v46: u32;
	let mut v76: R<1>;
	let mut v60: R<1>;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v65: u64;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v104: u64;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v117: R<1>;
	let mut v119: u32;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: bool;
	let mut v188: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v194: R<1>;
	let mut v196: u64;
	let mut v197: R<1>;
	let mut v220: u32;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (0u32 < a1);
		if v20 {
			v22 = 0u32;
			'l3: loop {
				v23 = fla((cx.fp as u64).wrapping_add(18944), 8);
				v24 = (v22 as u64);
				v26 = a0.wrapping_add(v24.wrapping_mul(80u64));
				v27 = fla((cx.fp as u64).wrapping_add(19200), 8);
				i93d7eb7dc0115678(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v26, a2);
				v29 = fla((cx.fp as u64).wrapping_add(23552), 8);
				cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
				cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
				v32 = fla((cx.fp as u64).wrapping_add(1536), 260);
				v33 = v24.wrapping_mul(4u64);
				v34 = add64(v32, splat64(v33 as u64));
				v35 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v35, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v37 = fla((cx.fp as u64).wrapping_add(9984), 260);
				v38 = add64(v37, splat64(v33 as u64));
				v39 = fla((cx.fp as u64).wrapping_add(18948), 8);
				v40 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v40, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v42 = any(&v3);
				if v42 {
					v46 = v22.wrapping_add(1u32);
					if v42 {
						if ((v46 < a1)) {
							v22 = v46;
							continue 'l3;
						} else {
							(v54, v55, v56, v57) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
							break 'b4;
						}
					} else {
						(v54, v55, v56, v57) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
						break 'b4;
					}
				} else {
					(v54, v55, v56, v57) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
					break 'b4;
				}
			}
		} else {
			(v54, v55, v56, v57) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v58 = any(&v54);
			if v58 {
				if v20 {
					(v60, v61, v62) = (v54, 0u32, splat(4294967295u32 as u32));
					'l16: loop {
						'b26: {
							v63 = fla((cx.fp as u64).wrapping_add(1536), 260);
							v64 = (v61 as u64);
							v65 = v64.wrapping_mul(4u64);
							v66 = add64(v63, splat64(v65 as u64));
							v67 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v65 as u64))) as *const u8, iota(0), 260);
							v68 = fla((cx.fp as u64).wrapping_add(9984), 260);
							v70 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add((v65 as u64))) as *const u8, iota(0), 260);
							v71 = clt_r(v67, v70);
							v72 = v71;
							v73 = and_r(v60, v72);
							v74 = any(&v73);
							if v74 {
								'b32: {
									v90 = ceq_r(v62, splat(4294967295u32 as u32));
									v91 = v90;
									v92 = bic_r(v73, v91);
									v93 = any(&v92);
									if v93 {
										v104 = a0.wrapping_add(v64.wrapping_mul(80u64));
										v105 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v65 as u64))) as *const u8, iota(0), 260);
										v106 = cat_w(v62, R([vdupq_n_u32(0); 1]));
										v108 = add64(splat64(a0 as u64), mul64(v106, splat64(80u64 as u64)));
										v111 = lda_u32(add64(v63, mul64(v106, splat64(4u64 as u64))), v92);
										v112 = i1d273a1a99e3a4e7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v92, splat64(v104 as u64), v105, v108, v111);
										v113 = bsl_r(v92, v112, v90);
										v116 = v113;
										break 'b32;
									} else {
										v116 = v90;
										break 'b32;
									}
								}
								v117 = bsl_r(v73, v116, v71);
								v96 = v117;
								break 'b26;
							} else {
								v96 = v71;
								break 'b26;
							}
						}
						v97 = v96;
						v98 = and_r(v60, v97);
						v99 = bsl_r(v98, splat(v61 as u32), v62);
						v100 = bic_r(v60, v55);
						v101 = any(&v100);
						if v101 {
							v119 = v61.wrapping_add(1u32);
							if v101 {
								if ((v119 < a1)) {
									(v60, v61, v62) = (v100, v119, v99);
									continue 'l16;
								} else {
									v76 = v99;
									break 'b13;
								}
							} else {
								v76 = v99;
								break 'b13;
							}
						} else {
							v76 = v99;
							break 'b13;
						}
					}
				} else {
					v76 = splat(4294967295u32 as u32);
					break 'b13;
				}
			} else {
				v76 = splat(4294967295u32 as u32);
				break 'b13;
			}
		}
		'b23: {
			v77 = bic_r(v54, v55);
			v79 = ceq_r(v76, splat(4294967295u32 as u32));
			v80 = and_r(v77, v79);
			v81 = bsl_r(v80, v56, v57);
			v82 = orr_r(v55, v80);
			v83 = bic_r(v77, v82);
			v84 = any(&v83);
			if v84 {
				'b29: {
					v127 = fla((cx.fp as u64).wrapping_add(1536), 260);
					v128 = cat_w(v76, R([vdupq_n_u32(0); 1]));
					v130 = add64(v127, mul64(v128, splat64(4u64 as u64)));
					v131 = lda_u32(v130, v83);
					sta_u32(v130, v83, add_r(v131, splat(1u32 as u32)));
					v135 = add64(splat64(a0 as u64), mul64(v128, splat64(80u64 as u64)));
					v137 = cne_r(ld_u8((0u64.wrapping_add((a0 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v83, v76), 80), R([vdupq_n_u32(0); 1]));
					v138 = v137;
					v139 = and_r(v83, v138);
					v140 = any(&v139);
					if v140 {
						'b35: {
							v147 = fla((cx.fp as u64).wrapping_add(19968), 80);
							cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), v76, 80), &v139, 80);
							v149 = fla((cx.fp as u64).wrapping_add(20028), 80);
							v150 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
							v152 = ceq_r(v150, splat(4294967295u32 as u32));
							v153 = bic_r(v139, v152);
							v154 = any(&v153);
							if v154 {
								v164 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
								v165 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v153, v147, v131, v164);
								v166 = bsl_w(v153, v165, splat64((0i64 as i64) as u64));
								v169 = v166;
								break 'b35;
							} else {
								v169 = splat64((0i64 as i64) as u64);
								break 'b35;
							}
						}
						v171 = bsl_r(v139, ne64(v169, a2), v137);
						v157 = v171;
						break 'b29;
					} else {
						v157 = v137;
						break 'b29;
					}
				}
				v158 = v157;
				v159 = and_r(v83, v158);
				v160 = bic_r(v83, v159);
				v161 = bic_r(v160, v82);
				v162 = any(&v161);
				if v162 {
					v173 = ic226742667b587c0(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v161, a0, v76, a2, v131);
					v174 = v173;
					v175 = and_r(v161, v174);
					v176 = orr_r(v159, v175);
					v177 = bic_r(v161, v176);
					v178 = bic_r(v177, v82);
					v179 = any(&v178);
					if v179 {
						'b47: {
							if ((a3 != 0u64)) {
								(v190, v191) = (v178, 0u32);
								'l46: loop {
									'b52: {
										v192 = any(&v190);
										if v192 {
											v206 = ld_u32((0u64.wrapping_add((a0 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v190, v76), 80);
											v208 = clt_r(splat(v191 as u32), v206);
											v209 = and_r(v190, v208);
											v210 = any(&v209);
											if v210 {
												v213 = add_r(a4, v56);
												v214 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v209, v135, v131, splat(v191 as u32));
												i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v209, a3, v213, v191, v214);
												v216 = bic_r(v209, v82);
												v217 = any(&v216);
												if v217 {
													v220 = v191.wrapping_add(1u32);
													(v190, v191) = (v216, v220);
													continue 'l46;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
									v194 = add_r(a4, v56);
									v196 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v197 = mul_r(splat(4u32 as u32), v194);
									{ let i = words1(v197); stj_u32(v178, splat(a5 as u32), |j| ((0u64.wrapping_add((v196 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i934d7ae62d1de20a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v178, a3, v194, a5);
									break 'b47;
								}
							} else {
								break 'b47;
							}
						}
						v188 = bsl_r(v178, add_r(v56, splat(1u32 as u32)), v56);
						v143 = v188;
						break 'b23;
					} else {
						v143 = v56;
						break 'b23;
					}
				} else {
					v143 = v56;
					break 'b23;
				}
			} else {
				v143 = v56;
				break 'b23;
			}
		}
		v144 = bic_r(v54, v82);
		v145 = any(&v144);
		if v145 {
			(v54, v55, v56, v57) = (v144, v82, v143, v81);
			continue 'l4;
		} else {
			return v81;
		}
	}
}

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabbb8e7031fe9d17(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_digests_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabc98f8567713741(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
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
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v118: R<1>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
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
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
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
			i4a385651ab7ef82e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v52, v66, v69, true);
			v124 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v6, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v6, 216);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v52, v131);
			v133 = fla((cx.fp as u64).wrapping_add(36864), 64);
			icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v132, v128);
			v135 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v6, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v6);
			v149 = fla((cx.fp as u64).wrapping_add(42496), 104);
			ic37377137f88882b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, splat64(v143 as u64), v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v6, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v6, 104);
			iffb9e110725eedff(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v6, v121, v129, v140, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `po_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabe030e837e15ac3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v1 = k;
		v11 = lda_u64(a1, v1);
		v12 = add64(a1, splat64(24u64 as u64));
		v13 = lda_u64(v12, v1);
		v14 = add64(a1, splat64(32u64 as u64));
		v15 = lda_u64(v14, v1);
		v16 = lda_u64(v12, v1);
		v17 = lda_u64(v14, v1);
		v18 = i79f51798b8537245(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v16, v17, a2);
		v19 = ic1e8da0e16c0a9e8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v11, v13, v15, v18, splat(a3 as u32));
		sta_u64(a4, v1, splat64((0i64 as i64) as u64));
		v22 = ceq_r(v19, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = lda_u64(v12, v24);
			v29 = i625179b0e7735b7f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v24, a0, v27, cat_w(v19, R([vdupq_n_u32(0); 1])), a4);
			v30 = bsl_r(v24, v29, splat(0u32 as u32));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v33;
}

/// `wave_head_settle_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabe94d019c8145e1(cx: Cx) {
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i1ea8fe8b6b18964b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabfaeb2c2473ad4f(cx: Cx) {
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i371800e9a324574f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_semi_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac22728f601a5e11(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encruns`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac2a334744b5f214(cx: Cx) {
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
	ifffbf6ef355fb482(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac875c67b829b288(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v11: R<1>;
	let mut v18: R<1>;
	let mut v36: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u8;
	let mut v59: bool;
	let mut v53: u8;
	let mut v54: u32;
	let mut v56: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u8;
	let mut v67: bool;
	let mut v69: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: i64;
	let mut v96: u32;
	let mut v92: u64;
	let mut v93: bool;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: i64;
	let mut v113: bool;
	let mut v118: u32;
	let mut v171: u32;
	let mut v245: u64;
	let mut v247: bool;
	let mut v399: u32;
	let mut v401: bool;
	let mut v404: bool;
	let mut v119: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v172: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v251: R<1>;
	let mut v252: u64;
	let mut v253: bool;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v405: bool;
	let mut v178: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v254: u64;
	let mut v255: i64;
	let mut v256: u64;
	let mut v258: i64;
	let mut v259: bool;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v326: u64;
	let mut v331: u32;
	let mut v190: u64;
	let mut v191: u64;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v269: bool;
	let mut v272: bool;
	let mut v333: u64;
	let mut v297: bool;
	let mut v339: u32;
	let mut v347: u64;
	let mut v348: u64;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v294: bool;
	let mut v351: u64;
	let mut v352: u64;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v201: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v211: u64;
	let mut v212: u64;
	let mut v215: u64;
	let mut v218: u64;
	let mut v221: u64;
	let mut v222: u64;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v283: u64;
	let mut v231: u64;
	let mut v305: u64;
	let mut v362: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v372: u64;
	let mut v375: u64;
	let mut v376: u64;
	let mut v306: u64;
	let mut v307: i64;
	let mut v308: u64;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v315: u64;
	let mut v385: u64;
	'b3: {
		v11 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v36 = false;
		v39 = (cx.fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v39 as u64) as *mut u8, 0, 24);
		(((v39 as u64)) as *mut u64).write_unaligned(a1);
		v42 = (cx.fp as u64).wrapping_add(1288);
		(((v42 as u64)) as *mut u32).write_unaligned(a2);
		v44 = (cx.fp as u64).wrapping_add(1292);
		(((v44 as u64)) as *mut u32).write_unaligned(a3);
		v46 = (cx.fp as u64).wrapping_add(1296);
		(((v46 as u64)) as *mut u8).write_unaligned((true as u8));
		v48 = i1a290e22f3b18bfb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
		if ((((v48 as u32)) != 1u32)) {
			v59 = false;
			break 'b3;
		} else {
			v53 = i1a290e22f3b18bfb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
			v54 = (v53 as u32);
			icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, a0);
			v56 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
			(((a0 as u64)) as *mut u64).write_unaligned(v56);
			v61 = 0u32;
			'l4: loop {
				'b9: {
					v62 = a0.wrapping_add(80u64);
					v64 = v62.wrapping_add(((v61 as u64)));
					v65 = i1a290e22f3b18bfb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
					(((v64 as u64)) as *mut u8).write_unaligned(v65);
					v67 = any(&v11);
					if v67 {
						v69 = v61.wrapping_add(1u32);
						if v67 {
							if ((v69 < 256u32)) {
								v61 = v69;
								continue 'l4;
							} else {
								v77 = 0u32;
								break 'b9;
							}
						} else {
							v77 = 0u32;
							break 'b9;
						}
					} else {
						v77 = 0u32;
						break 'b9;
					}
				}
				'l9: loop {
					'b16: {
						v78 = a0.wrapping_add(336u64);
						v81 = v78.wrapping_add((((v77 as u64)).wrapping_mul(4u64)));
						v82 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
						v84 = (v82.wrapping_shr(1u64 as u32) as i64);
						(((v81 as u64)) as *mut i32).write_unaligned(((((v84 ^ (((((v82 & 1u64)) as i64)).wrapping_neg()))) as i32)));
						if v67 {
							v96 = v77.wrapping_add(1u32);
							if v67 {
								if ((v96 < 256u32)) {
									v77 = v96;
									continue 'l9;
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
					v92 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
					v93 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
					if ((!v93)) {
						v59 = false;
						break 'b3;
					} else {
						'b27: {
							if ((v54 == 0u32)) {
								if ((v92 > 64u64)) {
									(v111, v112) = (v18, false);
									break 'b27;
								} else {
									if ((0u64 < v92)) {
										v118 = 0u32;
										'l36: loop {
											v119 = a0.wrapping_add(1360u64);
											v122 = v119.wrapping_add((((v118 as u64)).wrapping_mul(16u64)));
											v123 = v122.wrapping_add(0u64);
											v124 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
											v126 = (v124.wrapping_shr(1u64 as u32) as i64);
											(((v123 as u64)) as *mut i64).write_unaligned(((v126 ^ (((((v124 & 1u64)) as i64)).wrapping_neg()))));
											v132 = v122.wrapping_add(8u64);
											v133 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
											(((v132 as u64)) as *mut i64).write_unaligned(((v133 as i64)));
											v136 = a0.wrapping_add(16u64);
											v137 = v118.wrapping_add(1u32);
											v138 = (v137 as u64);
											(((v136 as u64)) as *mut u64).write_unaligned(v138);
											if v67 {
												if v67 {
													if ((v138 < v92)) {
														v118 = v137;
														continue 'l36;
													} else {
														(v111, v112) = (v11, v36);
														break 'b27;
													}
												} else {
													(v111, v112) = (v11, v36);
													break 'b27;
												}
											} else {
												(v111, v112) = (v11, v36);
												break 'b27;
											}
										}
									} else {
										(v111, v112) = (v11, v36);
										break 'b27;
									}
								}
							} else {
								if ((v54 == 1u32)) {
									'b38: {
										v150 = a0.wrapping_add(24u64);
										v151 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
										v153 = (v151.wrapping_shr(1u64 as u32) as i64);
										(((v150 as u64)) as *mut i64).write_unaligned(((v153 ^ (((((v151 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											v171 = 0u32;
											'l37: loop {
												v172 = a0.wrapping_add(2384u64);
												(((v172.wrapping_add((((v171 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
												if v67 {
													v178 = v171.wrapping_add(1u32);
													if v67 {
														if ((v178 < 4096u32)) {
															v171 = v178;
															continue 'l37;
														} else {
															break 'b38;
														}
													} else {
														break 'b38;
													}
												} else {
													break 'b38;
												}
											}
										} else {
											break 'b38;
										}
									}
									'b59: {
										v165 = a0.wrapping_add(32u64);
										v166 = a0.wrapping_add(40u64);
										(((v166 as u64)) as *mut u64).write_unaligned(0u64);
										(((v165 as u64)) as *mut u64).write_unaligned(0u64);
										if ((0u64 < v92)) {
											(v186, v187, v188, v189) = (0u64, 0u64, v18, v36);
											'l58: loop {
												'b105: {
													'b93: {
														'b83: {
															v190 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
															v191 = v186.wrapping_add(v190);
															if ((v187 > 0u64)) {
																if ((v190 == 0u64)) {
																	break 'b93;
																} else {
																	break 'b83;
																}
															} else {
																break 'b83;
															}
														}
														if ((v191 >= 4096u64)) {
															break 'b93;
														} else {
															v211 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
															v212 = a0.wrapping_add(2384u64);
															v215 = v212.wrapping_add((((v191 as u64)).wrapping_mul(4u64)));
															(((v215 as u64)) as *mut u32).write_unaligned(((v211 as u32)));
															v218 = (((v165 as u64)) as *const u64).read_unaligned();
															(((v165 as u64)) as *mut u64).write_unaligned(v218.wrapping_add(1u64));
															v221 = v211.wrapping_mul(v211);
															v222 = (((v166 as u64)) as *const u64).read_unaligned();
															(((v166 as u64)) as *mut u64).write_unaligned(v222.wrapping_add(v221));
															(v226, v227) = (v188, v189);
															break 'b105;
														}
													}
													v201 = orr_r(v188, v11);
													(v226, v227) = (v201, false);
													break 'b105;
												}
												v228 = bic_r(v11, v226);
												v229 = any(&v228);
												if v229 {
													v231 = v187.wrapping_add(1u64);
													if v229 {
														if ((v231 < v92)) {
															(v186, v187, v188, v189) = (v191, v231, v226, v227);
															continue 'l58;
														} else {
															(v194, v195) = (v226, v227);
															break 'b59;
														}
													} else {
														(v194, v195) = (v226, v227);
														break 'b59;
													}
												} else {
													(v194, v195) = (v226, v227);
													break 'b59;
												}
											}
										} else {
											(v194, v195) = (v18, v36);
											break 'b59;
										}
									}
									v196 = bic_r(v11, v194);
									v197 = any(&v196);
									if v197 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v111, v112) = (v196, v195);
										break 'b27;
									} else {
										(v111, v112) = (v196, v195);
										break 'b27;
									}
								} else {
									if ((v54 == 2u32)) {
										'b51: {
											v245 = (cx.fp as u64).wrapping_add(2560);
											core::ptr::copy((v39 as u64) as *const u8, (v245 as u64) as *mut u8, 24);
											v247 = (0u64 < v92);
											if v247 {
												(v251, v252, v253) = (v18, 0u64, v36);
												'l50: loop {
													'b74: {
														v254 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
														v255 = (v254 as i64);
														v256 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
														v258 = (((v255 as u64)) as i64);
														v259 = (v258 >= (0i64 as i64));
														if v259 {
															v269 = (((v258 as u64)) < 4294967296u64);
															v272 = v269;
															break 'b74;
														} else {
															v272 = v259;
															break 'b74;
														}
													}
													'b96: {
														if ((!v272)) {
															v275 = orr_r(v251, v11);
															(v278, v279) = (v275, false);
															break 'b96;
														} else {
															(v278, v279) = (v251, v253);
															break 'b96;
														}
													}
													v280 = bic_r(v11, v278);
													v281 = any(&v280);
													if v281 {
														v283 = v252.wrapping_add(1u64);
														if v281 {
															if ((v283 < v92)) {
																(v251, v252, v253) = (v278, v283, v279);
																continue 'l50;
															} else {
																(v261, v262) = (v278, v279);
																break 'b51;
															}
														} else {
															(v261, v262) = (v278, v279);
															break 'b51;
														}
													} else {
														(v261, v262) = (v278, v279);
														break 'b51;
													}
												}
											} else {
												(v261, v262) = (v18, v36);
												break 'b51;
											}
										}
										v263 = bic_r(v11, v261);
										v264 = any(&v263);
										if v264 {
											'b86: {
												if ((v92 > 1024u64)) {
													break 'b86;
												} else {
													v297 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
													if ((!v297)) {
														break 'b86;
													} else {
														if v264 {
															i86ed16562d52500d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v263, a0);
															if v264 {
																if v247 {
																	v305 = 0u64;
																	'l126: loop {
																		v306 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v263, v245);
																		v307 = (v306 as i64);
																		v308 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v263, v245);
																		i9b72ac0fac2942ea(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v263, a0, v307, v308);
																		if v264 {
																			v315 = v305.wrapping_add(1u64);
																			if v264 {
																				if ((v315 < v92)) {
																					v305 = v315;
																					continue 'l126;
																				} else {
																					(v111, v112) = (v263, v262);
																					break 'b27;
																				}
																			} else {
																				(v111, v112) = (v263, v262);
																				break 'b27;
																			}
																		} else {
																			(v111, v112) = (v263, v262);
																			break 'b27;
																		}
																	}
																} else {
																	(v111, v112) = (v263, v262);
																	break 'b27;
																}
															} else {
																(v111, v112) = (v263, v262);
																break 'b27;
															}
														} else {
															(v111, v112) = (v263, v262);
															break 'b27;
														}
													}
												}
											}
											v294 = if any(&v263) { false } else { v262 };
											(v111, v112) = (v18, v294);
											break 'b27;
										} else {
											(v111, v112) = (v263, v262);
											break 'b27;
										}
									} else {
										if ((v54 == 3u32)) {
											'b65: {
												if ((!a4)) {
													v326 = (a0 as u64);
													v331 = 0u32;
													'l64: loop {
														v333 = ((v326 as u64)).wrapping_add(51536u64);
														(((v333.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v67 {
															v339 = v331.wrapping_add(1u32);
															if v67 {
																if ((v339 < 8192u32)) {
																	v331 = v339;
																	continue 'l64;
																} else {
																	break 'b65;
																}
															} else {
																break 'b65;
															}
														} else {
															break 'b65;
														}
													}
												} else {
													break 'b65;
												}
											}
											'b92: {
												if ((0u64 < v92)) {
													(v347, v348, v349, v350) = (0u64, 0u64, v18, v36);
													'l91: loop {
														'b127: {
															'b119: {
																'b112: {
																	v351 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
																	v352 = v347.wrapping_add(v351);
																	if ((v348 > 0u64)) {
																		if ((v351 == 0u64)) {
																			break 'b119;
																		} else {
																			break 'b112;
																		}
																	} else {
																		break 'b112;
																	}
																}
																if ((v352 >= 8192u64)) {
																	break 'b119;
																} else {
																	v372 = a0.wrapping_add(51536u64);
																	v375 = v372.wrapping_add((((v352 as u64)).wrapping_mul(4u64)));
																	v376 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
																	(((v375 as u64)) as *mut u32).write_unaligned(((v376 as u32)));
																	(v380, v381) = (v349, v350);
																	break 'b127;
																}
															}
															v362 = orr_r(v349, v11);
															(v380, v381) = (v362, false);
															break 'b127;
														}
														v382 = bic_r(v11, v380);
														v383 = any(&v382);
														if v383 {
															v385 = v348.wrapping_add(1u64);
															if v383 {
																if ((v385 < v92)) {
																	(v347, v348, v349, v350) = (v352, v385, v380, v381);
																	continue 'l91;
																} else {
																	(v355, v356) = (v380, v381);
																	break 'b92;
																}
															} else {
																(v355, v356) = (v380, v381);
																break 'b92;
															}
														} else {
															(v355, v356) = (v380, v381);
															break 'b92;
														}
													}
												} else {
													(v355, v356) = (v18, v36);
													break 'b92;
												}
											}
											v357 = bic_r(v11, v355);
											v358 = any(&v357);
											if v358 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v111, v112) = (v357, v356);
												break 'b27;
											} else {
												(v111, v112) = (v357, v356);
												break 'b27;
											}
										} else {
											v59 = false;
											break 'b3;
										}
									}
								}
							}
						}
						'b43: {
							v113 = ((((base_on(&v111, (v46 as u64)) as u64)) as *const u8).read_unaligned() != 0);
							if v113 {
								v399 = (((base_on(&v111, (v42 as u64)) as u64)) as *const u32).read_unaligned();
								v401 = if any(&v111) { ((v399 == a3)) } else { v113 };
								v404 = v401;
								break 'b43;
							} else {
								v404 = v113;
								break 'b43;
							}
						}
						v405 = if any(&v111) { v404 } else { v112 };
						v59 = v405;
						break 'b3;
					}
				}
			}
		}
	}
	return v59;
}

/// `kill_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac94a0dd01873465(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v35: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v91: R<1>;
	let mut v76: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v67: R<1>;
	v0 = k;
	v11 = mul_r(a4, splat(16u32 as u32));
	v13 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v11); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v11);
	v15 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v20 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), v11);
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, v11), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), a4);
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, a4), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v81 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v76)), R([vdupq_n_u32(0); 1]))), v71);
											v82 = i7d6963baa0c9fd67(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v91 = add_r(v31, a4);
						(v30, v31, v32) = (v39, v91, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `house_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad0a6a67fd98ae28(cx: Cx) {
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
	if0c7007291bdd0c4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad0e34ac31a6cb4c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v1 = k;
		v15 = id019b37391c994cc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32(add64(a2, splat64(324u64 as u64)), v18);
			v29 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v22, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v18);
			v30 = i0f7e21ef9d62801b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, splat(a4 as u32));
			v34 = lda_u32(add64(a0, cat_w(add_r(v30, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v53 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v44);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `bloom_x`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad16fd400158a96b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v62: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(splat(v23 as u32), v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64)) as u64)), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, splat(v23 as u32), v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25, v26) = (v58, v62, v51, v56, v57);
								continue 'l3;
							} else {
								(v29, v30) = (v57, v56);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v1, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v20 = v32;
				break 'b4;
			}
		} else {
			v18 = id15618642c4c58b0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `wave_gate_lowest`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad61be05000a8de6(cx: Cx) {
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
	i2bd93f7e82270b30(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `own_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad7cf7d49a82ab80(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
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
		v15 = i766f743a5479fe5f(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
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
					v33 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a3, a4, v32);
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
								v57 = (l64(a0)[first(&v51) & 7] as u64);
								v59 = eq64(a0, splat64(v57 as u64));
								v60 = bic_r(v51, v59);
								v61 = any(&v60);
								if v61 {
									i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v51, a0, v40);
									v65 = fla((cx.fp as u64).wrapping_add(24064), 80);
									cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v51, 80);
									break 'b15;
								} else {
									ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v51, v57, v40);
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
									v85 = id7bfea856823e73f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v81, v76, a3, a4);
									v87 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v85.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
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
									v93 = i1016ad30f1d8c140(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v82, v76, v37, a4);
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

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iada155d3822f1a93(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v35: R<1>;
	let mut v39: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v42: R<1>;
	'b3: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v18 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v3);
		v20 = ceq_r(v18, splat(17u32 as u32));
		v21 = and_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i3a2cb76820321a4c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v21, a0, a1, a2, a3);
			(v27, v28) = (v21, v24);
			break 'b3;
		} else {
			(v27, v28) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b7: {
		v29 = bic_r(v3, v27);
		v30 = any(&v29);
		if v30 {
			v32 = i9c24c56b0853f7bb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v29, a0, a1, a2, a3);
			(v37, v38) = (v29, v32);
			'l6: loop {
				'b12: {
					v39 = any(&v37);
					if v39 {
						v47 = ne64(and_r(v38, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v48 = and_r(v37, v47);
						v49 = any(&v48);
						if v49 {
							v53 = i9c24c56b0853f7bb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v48, a0, a1, a2, (lo::<1, 2>(v38)));
							v54 = bsl_w(v48, v53, v38);
							(v37, v38) = (v48, v54);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_r(v29, (lo::<1, 2>(v38)), v28);
				v35 = v42;
				break 'b7;
			}
		} else {
			v35 = v28;
			break 'b7;
		}
	}
	return v35;
}

