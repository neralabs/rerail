//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64722998af639158(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v81: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v201: R<2>;
	let mut v202: u64;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v228: R<2>;
	let mut v232: R<2>;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v250: R<2>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v259: R<2>;
	let mut v260: u64;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: u64;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	v7 = k;
	v46 = (l64(a3)[first(&v7)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v7, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 99840);
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v7, v60);
		v62 = bic_r(v7, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words1(v58)[first(&v62)] as u32);
				v68 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v77 = lda_u32(add64(a3, splat64(16u64 as u64)), v62);
				v81 = bsl_w(v62, add64(splat64(a2 as u64), cat_w(mul_r(v58, v77), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v87 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v89 = bsl_w(v62, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v62, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(16u32 as u32)), a28);
				v95 = lda_u32(a3, v62);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v62);
				v101 = cge_r(v94, v100);
				v102 = v101;
				v103 = bic_r(v62, v102);
				v104 = any(&v103);
				if v104 {
					v108 = lda_u32(add64(v91, splat64(360u64 as u64)), v103);
					v109 = cne_r(v108, splat(0u32 as u32));
					v110 = v109;
					v111 = bic_r(v103, v110);
					v113 = lda_u32(add64(v91, splat64(364u64 as u64)), v111);
					v116 = bsl_r(v103, orr_r(v109, cne_r(v113, splat(0u32 as u32))), v101);
					v119 = v116;
					break 'b7;
				} else {
					v119 = v101;
					break 'b7;
				}
			}
			v120 = v119;
			v121 = and_r(v62, v120);
			v122 = orr_r(v61, v121);
			v123 = bic_r(v62, v122);
			v124 = any(&v123);
			if v124 {
				'b12: {
					v126 = fla(cx.fp as u64 + 19968, 208);
					v127 = fla(cx.fp as u64 + 26624, 208);
					v128 = (l64(v75)[first(&v123)] as u64);
					v129 = (l64(v81)[first(&v123)] as u64);
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v52, v128, v129, true);
					v131 = fla(cx.fp as u64 + 102400, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102400), iota(0), 208), &v123, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v123, 208);
					v134 = fla(cx.fp as u64 + 33280, 64);
					v135 = add64(v75, splat64(4u64 as u64));
					v136 = lda_u32(v135, v123);
					v137 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v52, v136);
					v138 = fla(cx.fp as u64 + 20172, 208);
					v139 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v140 = fla(cx.fp as u64 + 35328, 64);
					v141 = (l64(v137)[first(&v123)] as u64);
					v143 = eq64(v137, splat64(v141 as u64));
					v144 = bic_r(v123, v143);
					v145 = any(&v144);
					if v145 {
						i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v137, v139);
						v149 = fla(cx.fp as u64 + 86016, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v123, 64);
						break 'b12;
					} else {
						i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v141, v139);
						v153 = fla(cx.fp as u64 + 86016, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v123, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v123, 64);
					v157 = lda_u32(v135, v123);
					v158 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v52, v157);
					v159 = fla(cx.fp as u64 + 37632, 104);
					v161 = lda_u32(add64(v75, splat64(12u64 as u64)), v123);
					v162 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v52, v161);
					v163 = fla(cx.fp as u64 + 82944, 64);
					cpy(at((cx.fp as u64 + 82944), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v123, 64);
					v165 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
					v167 = lda_u32(add64(v165, splat64(4u64 as u64)), v123);
					v168 = fla(cx.fp as u64 + 40960, 104);
					v169 = (l64(v162)[first(&v123)] as u64);
					v171 = eq64(v162, splat64(v169 as u64));
					v172 = bic_r(v123, v171);
					v173 = (l64(v126)[first(&v123)] as u64);
					v175 = eq64(v126, splat64(v173 as u64));
					v176 = bic_r(v123, v175);
					v177 = orr_r(v172, v176);
					v178 = any(&v177);
					if v178 {
						iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v162, v126, v167);
						v181 = fla(cx.fp as u64 + 108544, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 108544), iota(0), 104), &v123, 104);
						break 'b15;
					} else {
						ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v169, v173, v167);
						v185 = fla(cx.fp as u64 + 108544, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 108544), iota(0), 104), &v123, 104);
						break 'b15;
					}
				}
				'b20: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v123, 104);
					v189 = fla(cx.fp as u64 + 82944, 208);
					cpy(at((cx.fp as u64 + 82944), iota(0), 208), at((cx.fp as u64 + 19968), iota(0), 208), &v123, 208);
					v191 = fla(cx.fp as u64 + 83128, 208);
					v192 = ld_u64(((cx.fp as u64 + 83128)) as *const u8, iota(0), 208);
					v194 = lda_u32(add64(v192, splat64(0u64 as u64)), v123);
					v197 = clt_r(v94, add_r(v194, splat(8u32 as u32)));
					v198 = and_r(v123, v197);
					v199 = any(&v198);
					if v199 {
						'b21: {
							v201 = fla(cx.fp as u64 + 44288, 280);
							v202 = (l64(v126)[first(&v198)] as u64);
							v204 = eq64(v126, splat64(v202 as u64));
							v205 = bic_r(v198, v204);
							v206 = (l64(v158)[first(&v198)] as u64);
							v208 = eq64(v158, splat64(v206 as u64));
							v209 = bic_r(v198, v208);
							v210 = orr_r(v205, v209);
							v211 = any(&v210);
							if v211 {
								ica496d2d0a534d4b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v198, v126, v158);
								v218 = fla(cx.fp as u64 + 107008, 280);
								cpy(at((cx.fp as u64 + 44288), iota(0), 280), at((cx.fp as u64 + 107008), iota(0), 280), &v198, 280);
								break 'b21;
							} else {
								i59f3395b3e642d83(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v198, v202, v206);
								v222 = fla(cx.fp as u64 + 107008, 280);
								cpy(at((cx.fp as u64 + 44288), iota(0), 280), at((cx.fp as u64 + 107008), iota(0), 280), &v198, 280);
								break 'b21;
							}
						}
						i04911acd4c5ea76e(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v198, v158, v159, v201, v94);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				'b24: {
					v214 = fla(cx.fp as u64 + 53248, 216);
					v215 = any(&v176);
					if v215 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v126);
						v228 = fla(cx.fp as u64 + 98304, 216);
						cpy(at((cx.fp as u64 + 53248), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v123, 216);
						break 'b24;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v173);
						v232 = fla(cx.fp as u64 + 98304, 216);
						cpy(at((cx.fp as u64 + 53248), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v123, 216);
						break 'b24;
					}
				}
				'b27: {
					v235 = ld_u32(((cx.fp as u64 + 53248)) as *const u8, iota(0), 216);
					v236 = fla(cx.fp as u64 + 60160, 216);
					if v215 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v126);
						v239 = fla(cx.fp as u64 + 98304, 216);
						cpy(at((cx.fp as u64 + 60160), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v123, 216);
						break 'b27;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v123, v173);
						v243 = fla(cx.fp as u64 + 98304, 216);
						cpy(at((cx.fp as u64 + 60160), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v123, 216);
						break 'b27;
					}
				}
				v247 = ld_u32(((cx.fp as u64 + 60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v248 = add_r(v235, v247);
				cpy(at((cx.fp as u64 + 82944), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v123, 64);
				v250 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
				v252 = lda_u32(add64(v250, splat64(4u64 as u64)), v123);
				v255 = clt_r(v94, mul_r(v248, v252));
				v256 = and_r(v123, v255);
				v257 = any(&v256);
				if v257 {
					'b32: {
						v259 = fla(cx.fp as u64 + 67072, 472);
						v260 = (l64(v126)[first(&v256)] as u64);
						v262 = eq64(v126, splat64(v260 as u64));
						v263 = bic_r(v256, v262);
						v264 = (l64(v158)[first(&v256)] as u64);
						v266 = eq64(v158, splat64(v264 as u64));
						v267 = bic_r(v256, v266);
						v268 = orr_r(v263, v267);
						v269 = any(&v268);
						if v269 {
							icd90bafd3a7bf594(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v256, v126, v158);
							v273 = fla(cx.fp as u64 + 119808, 472);
							cpy(at((cx.fp as u64 + 67072), iota(0), 472), at((cx.fp as u64 + 119808), iota(0), 472), &v256, 472);
							break 'b32;
						} else {
							i2a5175db0ec3e0bc(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v256, v260, v264);
							v277 = fla(cx.fp as u64 + 119808, 472);
							cpy(at((cx.fp as u64 + 67072), iota(0), 472), at((cx.fp as u64 + 119808), iota(0), 472), &v256, 472);
							break 'b32;
						}
					}
					v280 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v281 = fla(cx.fp as u64 + 37656, 104);
					v282 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v283 = fla(cx.fp as u64 + 37660, 104);
					v284 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
					v286 = lda_u32(add64(v280, splat64(36u64 as u64)), v256);
					v288 = cne_r(v286, splat(0u32 as u32));
					v289 = bic_r(v256, v288);
					i36afd837af21aeb5(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v256, v158, v159, v259, bsl_r(v289, v282, v284), v94);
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
	} else {
		i3bd3bee34a11b6cf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `order_passes_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i647645d77a4e5eb2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v196: R<1>;
	let mut v173: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u32;
	v5 = k;
	v34 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v44 = (l64(a3)[first(&v5)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v5, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			(v66, v67, v68, v69) = (v59, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
			'l5: loop {
				'b10: {
					v70 = any(&v66);
					if v70 {
						v74 = lda_u32(add64(a3, splat64(8u64 as u64)), v66);
						v76 = clt_r(v67, v74);
						v77 = and_r(v66, v76);
						v78 = any(&v77);
						if v78 {
							'b15: {
								v84 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v86 = mul64(cat_w(v84, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v87 = add64(splat64(a4 as u64), v86);
								v88 = add64(splat64(a5 as u64), v86);
								v89 = lda_u32(a3, v77);
								v94 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v89), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v77);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v96 = v95;
								v97 = bic_r(v77, v96);
								v98 = any(&v97);
								if v98 {
									v102 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v97, v84), 4);
									v103 = cne_r(v102, splat(0u32 as u32));
									v104 = v103;
									v105 = bic_r(v97, v104);
									v107 = ld_u32(base_on(&v105, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v105, v84), 4);
									v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
									v113 = v110;
									break 'b15;
								} else {
									v113 = v95;
									break 'b15;
								}
							}
							'b18: {
								v114 = v113;
								v115 = and_r(v77, v114);
								v116 = any(&v115);
								if v116 {
									v118 = (l64(v87)[first(&v115)] as u64);
									i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
									v122 = v115;
									break 'b18;
								} else {
									v122 = v34;
									break 'b18;
								}
							}
							'b23: {
								v123 = bic_r(v77, v122);
								v124 = bic_r(v123, v58);
								v125 = any(&v124);
								if v125 {
									'b24: {
										v127 = add64(a3, splat64(12u64 as u64));
										v128 = lda_u32(v127, v124);
										v132 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v128), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v133 = add64(a3, splat64(16u64 as u64));
										v134 = lda_u32(v133, v124);
										v137 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v134), R([vdupq_n_u32(0); 1])));
										v138 = (l64(v132)[first(&v124)] as u64);
										v139 = (l64(v137)[first(&v124)] as u64);
										v140 = (l64(v87)[first(&v124)] as u64);
										v141 = (l64(v88)[first(&v124)] as u64);
										v142 = ibfdf0980cd34a156(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
										v143 = lda_u32(a3, v124);
										v147 = add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v148 = v142;
										v149 = and_r(v124, v148);
										v150 = bic_r(v124, v148);
										v152 = bsl_r(v150, splat(0u32 as u32), bsl_r(v149, splat(1u32 as u32), v68));
										sta_u32(v147, v124, v152);
										v154 = any(&v149);
										if v154 {
											v162 = lda_u32(a3, v149);
											v166 = add64(v87, mul64(cat_w(add_r(splat(160u32 as u32), v162), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v167 = lda_u32(v166, v149);
											sta_u32(v166, v149, add_r(v167, splat(1u32 as u32)));
											break 'b24;
										} else {
											break 'b24;
										}
									}
									'b29: {
										if v154 {
											v173 = lda_u32(v127, v149);
											v177 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v173), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v178 = lda_u32(v133, v149);
											v181 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v178), R([vdupq_n_u32(0); 1])));
											v182 = (l64(v177)[first(&v149)] as u64);
											v183 = (l64(v181)[first(&v149)] as u64);
											v184 = (l64(v87)[first(&v149)] as u64);
											v185 = (l64(v88)[first(&v149)] as u64);
											v186 = i4dbfca027cbb3c64(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
											v187 = bsl_r(v149, v186, v69);
											v190 = v187;
											break 'b29;
										} else {
											v190 = v69;
											break 'b29;
										}
									}
									v191 = bsl_r(v150, splat(0u32 as u32), v190);
									v192 = (words1(v191)[first(&v124)] as u32);
									i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
									(v157, v158) = (v152, v191);
									break 'b23;
								} else {
									(v157, v158) = (v68, v69);
									break 'b23;
								}
							}
							v159 = bic_r(v77, v58);
							v160 = any(&v159);
							if v160 {
								v196 = bsl_r(v159, add_r(v67, splat(1u32 as u32)), v67);
								(v66, v67, v68, v69) = (v159, v196, v157, v158);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				}
				if v60 {
					i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i7760c8ed52d8fc2e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i647d65eeae57c84d(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<1, 2>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 1]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 1]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 1]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i2d129028b4e3d9df(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `ch_view_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64bb8c7be52631c8(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v7: R<1>;
	let mut v15: i64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v31: R<1>;
	let mut v53: R<1>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	v1 = k;
	v6 = 0u32;
	v7 = R([vdupq_n_u32(0); 1]);
	v15 = 0i64;
	(v18, v19, v20, v21, v22, v23, v24, v25, v26) = (v1, splat(0u32 as u32), splat64(v15 as u64), splat64(v15 as u64), splat(v6 as u32), splat(v6 as u32), splat(v6 as u32), splat(v6 as u32), v7);
	'l1: loop {
		'b6: {
			v27 = any(&v18);
			if v27 {
				v35 = clt_r(v19, splat(7u32 as u32));
				v36 = and_r(v18, v35);
				v37 = any(&v36);
				if v37 {
					'b9: {
						v41 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v19));
						v43 = add64(splat64(a0 as u64), cat_w(v41, R([vdupq_n_u32(0); 1])));
						v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v36, v41), 1);
						v46 = bsl_w(v36, cat_w(v44, R([vdupq_n_u32(0); 1])), v20);
						v47 = ne64(v46, splat64((0i64 as i64) as u64));
						v48 = v47;
						v49 = and_r(v36, v48);
						v50 = any(&v49);
						if v50 {
							v53 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v49, v41), 1);
							v55 = bsl_w(v49, cat_w(v53, R([vdupq_n_u32(0); 1])), v21);
							v57 = bsl_r(v49, eq64(v55, a1), v47);
							(v60, v61) = (v57, v55);
							break 'b9;
						} else {
							(v60, v61) = (v47, v21);
							break 'b9;
						}
					}
					'b12: {
						v62 = v60;
						v63 = and_r(v36, v62);
						v64 = any(&v63);
						if v64 {
							v67 = ceq_r(v19, splat(0u32 as u32));
							v68 = and_r(v63, v67);
							v69 = bic_r(v63, v67);
							v70 = bsl_r(v68, splat(5u32 as u32), v22);
							v71 = ceq_r(v19, splat(2u32 as u32));
							v74 = orr_r(v71, ceq_r(v19, splat(3u32 as u32)));
							v75 = and_r(v69, v74);
							v76 = bic_r(v69, v74);
							v78 = bsl_r(v76, splat(3u32 as u32), bsl_r(v75, splat(4u32 as u32), v23));
							v79 = bsl_r(v69, v78, v70);
							v80 = bsl_r(v63, v79, v24);
							v82 = bsl_r(v63, ceq_r(v80, a2), v60);
							(v85, v86, v87, v88) = (v82, v79, v78, v80);
							break 'b12;
						} else {
							(v85, v86, v87, v88) = (v60, v22, v23, v24);
							break 'b12;
						}
					}
					v89 = v85;
					v90 = and_r(v36, v89);
					v91 = bsl_r(v90, v19, v25);
					v92 = orr_r(v26, v90);
					v93 = bic_r(v36, v92);
					v94 = any(&v93);
					if v94 {
						v97 = bsl_r(v93, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21, v22, v23, v24, v25, v26) = (v93, v97, v46, v61, v86, v87, v88, v91, v92);
						continue 'l1;
					} else {
						(v29, v30) = (v92, v91);
						break 'b6;
					}
				} else {
					(v29, v30) = (v26, v25);
					break 'b6;
				}
			} else {
				(v29, v30) = (v26, v25);
				break 'b6;
			}
		}
		v31 = bic_r(v1, v29);
		return bsl_r(v31, splat(4294967295u32 as u32), v30);
	}
}

/// `merge_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i650ee009b98d1339(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i7de12e8c3f919d47(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6577e2556d4c2c4f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i37e23a61ad822c08(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i4cd15956934750b6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_f16_width`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i658c0d836a1addb8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u32;
	v0 = k;
	v11 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v11.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32));
}

/// `order_seal_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65cdd55569d5c125(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 7424, 144);
	v8 = fla(cx.fp as u64 + 12032, 144);
	ic38ba8e2810aca40(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v10 = fla(cx.fp as u64 + 31744, 144);
	cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
	cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
	v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v15 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, splat(v14 as u32));
	v16 = fla(cx.fp as u64 + 7560, 144);
	v17 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v18 = v17;
	v19 = bic_r(v0, v18);
	return bsl_r(v19, splat(1u32 as u32), splat(0u32 as u32));
}

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65cfad2c0dd6a41d(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v45: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v47: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	'b4: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = (l64(a3)[first(&v4)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v27 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v26 as u32));
			v28 = (((a2 as u64)) as *const u64).read_unaligned();
			v30 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, splat(((v28 as u32)) as u32));
			v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v33 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v32 as u32));
			v35 = lda_u64(add64(v30, splat64(328u64 as u64)), v4);
			v36 = lo::<1, 2>(v35);
			(v42, v43, v44) = (v4, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v45 = any(&v42);
					if v45 {
						v55 = clt_r(v43, v36);
						v56 = and_r(v42, v55);
						v57 = any(&v56);
						if v57 {
							v64 = lda_u32(add64(v27, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1]))), v56);
							v66 = bsl_r(v56, add_r(v44, v64), v44);
							if v57 {
								v70 = bsl_r(v56, add_r(v43, splat(1u32 as u32)), v43);
								(v42, v43, v44) = (v56, v70, v66);
								continue 'l3;
							} else {
								v47 = v66;
								break 'b9;
							}
						} else {
							v47 = v44;
							break 'b9;
						}
					} else {
						v47 = v44;
						break 'b9;
					}
				}
				sta_u32(add64(v27, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v36)), R([vdupq_n_u32(0); 1]))), v4, v47);
				v40 = v36;
				break 'b4;
			}
		} else {
			v38 = i51882daf09f7f771(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v40 = v38;
			break 'b4;
		}
	}
	return v40;
}

/// `phase_gone`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i662fa589104b7dae(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v2: R<1>;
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
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	v2 = k;
	v15 = (l64(a0)[first(&v2)] as u64);
	v17 = eq64(a0, splat64(v15 as u64));
	v18 = bic_r(v2, v17);
	v19 = (l64(a1)[first(&v2)] as u64);
	v21 = eq64(a1, splat64(v19 as u64));
	v22 = bic_r(v2, v21);
	v23 = orr_r(v18, v22);
	v24 = (l64(a2)[first(&v2)] as u64);
	v26 = eq64(a2, splat64(v24 as u64));
	v27 = bic_r(v2, v26);
	v28 = orr_r(v23, v27);
	v29 = any(&v28);
	if v29 {
		'b5: {
			v31 = lda_u64(a1, v2);
			v32 = lda_u64(a1, v2);
			v34 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
			v36 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
			v38 = lda_u32(add64(v32, splat64(28u64 as u64)), v2);
			v40 = cne_r(v38, splat(0u32 as u32));
			v41 = bic_r(v2, v40);
			v42 = bsl_r(v41, v34, v36);
			v47 = lda_u32(add64(v31, cat_w(add_r(v42, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v2);
			v48 = fla(cx.fp as u64 + 9472, 24);
			v49 = lda_u64(a1, v2);
			v51 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
			v52 = mul_r(splat(4u32 as u32), v47);
			v56 = lda_u32(add64(v49, cat_w(add_r(v51, v52), R([vdupq_n_u32(0); 1]))), v2);
			v57 = fla(cx.fp as u64 + 10240, 24);
			v58 = any(&v22);
			if v58 {
				ibe6f33311c6df925(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, a1, v56);
				v63 = fla(cx.fp as u64 + 14848, 24);
				cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 14848), iota(0), 24), &v2, 24);
				break 'b5;
			} else {
				ia9d9429c8a750a62(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, v19, v56);
				v67 = fla(cx.fp as u64 + 14848, 24);
				cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 14848), iota(0), 24), &v2, 24);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 9472), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v2, 24);
		v71 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 24);
		v72 = sub_r(a3, v71);
		v73 = fla(cx.fp as u64 + 9488, 24);
		v74 = ld_u32(((cx.fp as u64 + 9488)) as *const u8, iota(0), 24);
		v76 = cge_r(v72, v74);
		v77 = and_r(v2, v76);
		v78 = bic_r(v2, v77);
		v79 = any(&v78);
		if v79 {
			v81 = add64(a2, splat64(352u64 as u64));
			v82 = lda_u64(v81, v78);
			v83 = lo::<1, 2>(v82);
			v84 = fla(cx.fp as u64 + 9492, 24);
			v85 = ld_u32(((cx.fp as u64 + 9492)) as *const u8, iota(0), 24);
			v86 = add_r(v85, v72);
			v87 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 24);
			v88 = i379e14d825c44dab(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v78, a0, a1, v87);
			v89 = add_r(v83, splat(40u32 as u32));
			v91 = iea608c86bb6d0027(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v78, a2, v89, v86, 0u32, v88);
			v92 = lda_u64(v81, v78);
			v93 = lo::<1, 2>(v92);
			v94 = ld_u32(((cx.fp as u64 + 9492)) as *const u8, iota(0), 24);
			v95 = add_r(v94, v72);
			v96 = lda_u64(a1, v78);
			v98 = lda_u32(add64(a1, splat64(44u64 as u64)), v78);
			v102 = lda_u32(add64(v96, cat_w(add_r(v98, v52), R([vdupq_n_u32(0); 1]))), v78);
			v103 = add_r(v93, splat(40u32 as u32));
			v105 = iea608c86bb6d0027(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v78, a2, v103, v95, 1u32, cat_w(v102, R([vdupq_n_u32(0); 1])));
			return ;
		} else {
			return ;
		}
	} else {
		i9d445b42adc4d6cd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, v19, v24, a3);
		return ;
	}
}

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i666f177301fa1ec9(cx: Cx) {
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
	i87ef0975f295f7e7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66d9d6540d64797d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v7: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(8u64 as u64));
			v18 = lda_u64(v17, v0);
			v19 = add64(a0, splat64(32u64 as u64));
			v20 = lda_u64(v17, v0);
			v21 = i9f909af927b9a5b0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v18, v19, v20, a1);
			(v27, v28, v29, v30, v31) = (v0, v21, splat(v7 as u32), splat(v7 as u32), v4);
			'l3: loop {
				'b9: {
					v32 = any(&v27);
					if v32 {
						v40 = cne_r(v28, splat(4294967295u32 as u32));
						v41 = and_r(v27, v40);
						v42 = any(&v41);
						if v42 {
							v45 = i747f1a55178382c6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v41, a0, v28);
							v49 = bsl_r(v41, R(core::array::from_fn(|r| vshlq_u32(and_r(v45, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v29);
							v51 = ceq_r(v49, splat(a2 as u32));
							v52 = and_r(v41, v51);
							v53 = bsl_r(v52, v28, v30);
							v54 = orr_r(v31, v52);
							v55 = bic_r(v41, v54);
							v56 = any(&v55);
							if v56 {
								v59 = i3569417f05bf2a7d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v55, a0, a1, v28);
								v60 = bsl_r(v55, v59, v28);
								(v27, v28, v29, v30, v31) = (v55, v60, v49, v53, v54);
								continue 'l3;
							} else {
								(v34, v35) = (v54, v53);
								break 'b9;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b9;
						}
					} else {
						(v34, v35) = (v31, v30);
						break 'b9;
					}
				}
				v36 = bic_r(v0, v34);
				v37 = bsl_r(v36, splat(4294967295u32 as u32), v35);
				v25 = v37;
				break 'b4;
			}
		} else {
			v23 = i4b88d5e2cf83f373(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i676ddad2b0faa440(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v193: u32;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: u64;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: u64;
	let mut v245: u32;
	let mut v247: R<2>;
	let mut v250: u64;
	let mut v251: u32;
	let mut v253: u64;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v275: u32;
	let mut v276: u32;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v286: R<1>;
	let mut v290: R<1>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v303: R<1>;
	let mut v306: R<2>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v340: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v488: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v353: u32;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v400: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v361: R<1>;
	let mut v364: R<2>;
	let mut v408: bool;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v557: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v374: R<2>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v561: R<1>;
	let mut v567: R<1>;
	let mut v573: R<1>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v579: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v432: u32;
	let mut v433: R<2>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v410: R<1>;
	let mut v412: u32;
	let mut v414: R<2>;
	let mut v419: R<2>;
	let mut v420: i32;
	let mut v424: R<1>;
	let mut v449: bool;
	let mut v445: R<1>;
	let mut v586: R<2>;
	let mut v618: R<1>;
	let mut v619: R<2>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v440: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v602: R<1>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v606: R<1>;
	let mut v624: bool;
	let mut v469: u32;
	let mut v470: R<2>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v451: R<1>;
	let mut v454: R<2>;
	let mut v612: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v477: R<1>;
	let mut v636: u32;
	let mut v637: R<2>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v644: R<1>;
	let mut v647: u32;
	let mut v648: u32;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v662: R<1>;
	let mut v668: R<1>;
	let mut v670: R<2>;
	let mut v675: R<2>;
	let mut v676: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v682: R<1>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v699: R<1>;
	let mut v700: R<2>;
	let mut v701: R<1>;
	let mut v702: R<2>;
	let mut v704: R<1>;
	v13 = k;
	v43 = 0u32;
	v72 = (l64(a3)[first(&v13)] as u64);
	v74 = eq64(a3, splat64(v72 as u64));
	v75 = bic_r(v13, v74);
	v76 = any(&v75);
	if v76 {
		v78 = (cx.fp as u64 + 7936);
		v79 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v81 = (cx.fp as u64 + 49664);
		{ let f = [(v81 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v79 as u64) as *mut u8, 176); }
		{ let f = [(v79 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v78 as u64) as *mut u8, 176); }
		v84 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
		v86 = ceq_r(v84, splat(4294967295u32 as u32));
		v87 = and_r(v13, v86);
		v88 = bic_r(v13, v87);
		v89 = any(&v88);
		if v89 {
			'b7: {
				v93 = (words1(v84)[first(&v88)] as u32);
				v94 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v88, a5, a3, v93);
				v96 = lda_u32(add64(a3, splat64(12u64 as u64)), v88);
				v101 = bsl_w(v88, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v84, v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v103 = lda_u32(add64(a3, splat64(16u64 as u64)), v88);
				v107 = bsl_w(v88, add64(splat64(a2 as u64), cat_w(mul_r(v84, v103), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v113 = mul64(cat_w(mul_r(v84, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v115 = bsl_w(v88, add64(splat64(a4 as u64), v113), splat64(a4 as u64));
				v117 = bsl_w(v88, add64(splat64(a5 as u64), v113), splat64(a5 as u64));
				v120 = add_r(mul_r(sub_r(splat(a27 as u32), v94), splat(16u32 as u32)), a28);
				v121 = lda_u32(a3, v88);
				v126 = lda_u32(add64(v115, mul64(cat_w(add_r(splat(0u32 as u32), v121), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v88);
				v127 = cge_r(v120, v126);
				v128 = v127;
				v129 = bic_r(v88, v128);
				v130 = any(&v129);
				if v130 {
					v134 = lda_u32(add64(v117, splat64(360u64 as u64)), v129);
					v135 = cne_r(v134, splat(0u32 as u32));
					v136 = v135;
					v137 = bic_r(v129, v136);
					v139 = lda_u32(add64(v117, splat64(364u64 as u64)), v137);
					v142 = bsl_r(v129, orr_r(v135, cne_r(v139, splat(0u32 as u32))), v127);
					v145 = v142;
					break 'b7;
				} else {
					v145 = v127;
					break 'b7;
				}
			}
			v146 = v145;
			v147 = and_r(v88, v146);
			v148 = orr_r(v87, v147);
			v149 = bic_r(v88, v148);
			v150 = any(&v149);
			if v150 {
				v153 = lda_u32(add64(v101, splat64(0u64 as u64)), v149);
				v154 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v153);
				v156 = lda_u32(add64(v101, splat64(8u64 as u64)), v149);
				v157 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v156);
				v159 = lda_u32(add64(v101, splat64(12u64 as u64)), v149);
				v160 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v159);
				v162 = lda_u32(add64(v101, splat64(52u64 as u64)), v149);
				v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v162);
				v165 = lda_u32(add64(v101, splat64(4u64 as u64)), v149);
				v166 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v165);
				v168 = lda_u32(add64(v101, splat64(16u64 as u64)), v149);
				v169 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v168);
				v170 = add64(v166, splat64(324u64 as u64));
				v171 = lda_u32(v170, v149);
				v178 = lda_u32(add64(v166, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v171, v120), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v149);
				v181 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v178.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v182 = and_r(v149, v181);
				v183 = orr_r(v148, v182);
				v184 = bic_r(v149, v183);
				v185 = any(&v184);
				if v185 {
					v188 = lda_u32(v107, v184);
					v190 = lda_u32(add64(v107, splat64(12u64 as u64)), v184);
					v191 = (words1(v188)[first(&v184)] as u32);
					v192 = i4609d0600a9abb35(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v184, v154, v163, v166, v120, v191);
					v193 = (words1(v190)[first(&v184)] as u32);
					v194 = i60097e27797a604e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v184, v154, v163, v166, v120, v191, v193);
					v195 = cne_r(v194, splat(4294967295u32 as u32));
					v197 = and_r(v195, cne_r(v194, splat(4294967294u32 as u32)));
					v199 = and_r(v197, cne_r(v194, splat(4294967293u32 as u32)));
					v203 = ceq_r(and_r(v199, cne_r(v194, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v204 = and_r(v184, v203);
					v205 = orr_r(v183, v204);
					v206 = bic_r(v184, v205);
					v207 = any(&v206);
					if v207 {
						'b16: {
							v210 = lda_u32(v170, v206);
							v217 = lda_u32(add64(v166, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v210, v120), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v206);
							v218 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v154, v217, v188);
							v219 = and_r(v178, splat(268435455u32 as u32));
							v223 = lda_u32(add64(v154, cat_w(add_r(v218, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v206);
							v224 = fla(cx.fp as u64 + 23552, 48);
							v225 = add64(v101, splat64(56u64 as u64));
							v226 = lda_u32(v225, v206);
							v227 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v78, v226);
							v228 = add64(v101, splat64(60u64 as u64));
							v229 = lda_u32(v228, v206);
							v230 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v78, v229);
							v231 = fla(cx.fp as u64 + 25088, 48);
							v232 = (l64(v227)[first(&v206)] as u64);
							v234 = eq64(v227, splat64(v232 as u64));
							v235 = bic_r(v206, v234);
							v236 = (l64(v230)[first(&v206)] as u64);
							v238 = eq64(v230, splat64(v236 as u64));
							v239 = bic_r(v206, v238);
							v240 = orr_r(v235, v239);
							v241 = any(&v240);
							if v241 {
								v244 = (l64(v101)[first(&v206)] as u64);
								v245 = (words1(v190)[first(&v206)] as u32);
								ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v244, v227, v230, 5u32, v245, 2u32);
								v247 = fla(cx.fp as u64 + 35840, 48);
								cpy(at((cx.fp as u64 + 25088), iota(0), 48), at((cx.fp as u64 + 35840), iota(0), 48), &v206, 48);
								break 'b16;
							} else {
								v250 = (l64(v101)[first(&v206)] as u64);
								v251 = (words1(v190)[first(&v206)] as u32);
								i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v250, v232, v236, 5u32, v251, 2u32);
								v253 = (cx.fp as u64 + 35840);
								cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v253 as u64); 16], &v206, 48);
								break 'b16;
							}
						}
						'b21: {
							cpy(at((cx.fp as u64 + 23552), iota(0), 48), at((cx.fp as u64 + 25088), iota(0), 48), &v206, 48);
							v258 = add_r(mul_r(v190, splat(8u32 as u32)), v194);
							v260 = lda_u32(add64(v163, splat64(324u64 as u64)), v206);
							v266 = lda_u32(add64(v163, cat_w(add_r(add_r(v260, mul_r(splat(128u32 as u32), v258)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v206);
							v267 = cne_r(v266, splat(0u32 as u32));
							v268 = (words1(v188)[first(&v206)] as u32);
							v269 = ib51c13b9a277e5a2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v154, v163, v166, v120, v268);
							v271 = cne_r(v269, splat(4294967295u32 as u32));
							v272 = and_r(v206, v271);
							v273 = any(&v272);
							if v273 {
								v275 = (words1(v188)[first(&v272)] as u32);
								v276 = (words1(v190)[first(&v272)] as u32);
								v277 = i8835c8145712edc5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v272, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v169, v120, v275, v276);
								v279 = ceq_r(v277, splat(4294967295u32 as u32));
								v280 = and_r(v272, v279);
								v281 = orr_r(v205, v280);
								v282 = bic_r(v272, v281);
								v283 = any(&v282);
								if v283 {
									'b27: {
										v290 = mul_r(splat(4u32 as u32), v277);
										v296 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v290, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v282);
										v297 = cat_w(v296, R([vdupq_n_u32(0); 1]));
										v303 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v290, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v282);
										v306 = add64(v297, sx64(v303));
										v307 = cne_r(v219, splat(268435455u32 as u32));
										v310 = and_r(v307, cne_r(v219, splat(268435454u32 as u32)));
										v311 = and_r(v282, v310);
										v312 = any(&v311);
										if v312 {
											v319 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(5u32 as u32), v194), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v311);
											v320 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v311, v78, v319);
											(v338, v339) = (v311, splat(0u32 as u32));
											'l26: loop {
												'b38: {
													v340 = any(&v338);
													if v340 {
														v348 = clt_r(v339, v223);
														v349 = and_r(v338, v348);
														v350 = any(&v349);
														if v350 {
															v353 = (words1(v339)[first(&v349)] as u32);
															v354 = i2b192c62b250a168(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v349, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v353);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v349, v320, v219, v339, v354);
															v356 = bic_r(v349, v281);
															v357 = any(&v356);
															if v357 {
																v361 = bsl_r(v356, add_r(v339, splat(1u32 as u32)), v339);
																(v338, v339) = (v356, v361);
																continue 'l26;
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
												'b50: {
													v342 = bic_r(v311, v281);
													v343 = v267;
													v344 = and_r(v342, v343);
													v345 = any(&v344);
													if v345 {
														v364 = i1c311b6b4d9b76b0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v344, splat64(v78 as u64), v154, v163, v224, v166, v120);
														i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v344, v320, v219, v223, v364);
														break 'b50;
													} else {
														break 'b50;
													}
												}
												v369 = eq64(v297, splat64((0i64 as i64) as u64));
												v370 = bic_r(v342, v369);
												v372 = bsl_r(v370, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v374 = lda_u64(add64(v320, splat64(600u64 as u64)), v342);
												v379 = add64(v320, add64(v374, cat_w(mul_r(splat(4u32 as u32), v219), R([vdupq_n_u32(0); 1]))));
												v380 = v372;
												sta_u32(v379, v342, v380);
												ie9c9af553fca5416(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v342, v320, v219, v380);
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
									v328 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v290, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v282);
									v329 = eq64(v297, v306);
									v332 = orr_r(v329, ceq_r(v328, splat(268435455u32 as u32)));
									v333 = and_r(v282, v332);
									v334 = orr_r(v281, v333);
									v335 = bic_r(v282, v334);
									v336 = any(&v335);
									if v336 {
										'b47: {
											v384 = (words1(v188)[first(&v335)] as u32);
											v385 = iaed565c1028d1bca(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v335, v154, v163, v166, v120, v384);
											v390 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(5u32 as u32), v385), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v335);
											v391 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v335, v78, v390);
											v393 = lt64s(splat64((0i64 as i64) as u64), v297);
											v394 = and_r(v335, v393);
											v395 = any(&v394);
											if v395 {
												(v406, v407) = (v394, splat(0u32 as u32));
												'l46: loop {
													'b60: {
														v408 = any(&v406);
														if v408 {
															v427 = clt_r(v407, v223);
															v428 = and_r(v406, v427);
															v429 = any(&v428);
															if v429 {
																v432 = (words1(v407)[first(&v428)] as u32);
																v433 = i2b192c62b250a168(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v428, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v432);
																i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v428, v391, v328, v407, v433);
																v435 = bic_r(v428, v334);
																v436 = any(&v435);
																if v436 {
																	v440 = bsl_r(v435, add_r(v407, splat(1u32 as u32)), v407);
																	(v406, v407) = (v435, v440);
																	continue 'l46;
																} else {
																	break 'b60;
																}
															} else {
																break 'b60;
															}
														} else {
															break 'b60;
														}
													}
													v410 = bic_r(v394, v334);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v410, v391, v328, v223, v297);
													v412 = ((-1i64 as i32) as u32);
													v414 = lda_u64(add64(v391, splat64(600u64 as u64)), v410);
													v419 = add64(v391, add64(v414, cat_w(mul_r(splat(4u32 as u32), v328), R([vdupq_n_u32(0); 1]))));
													v420 = (v412 as i32);
													sta_u32(v419, v410, splat(v420 as u32));
													ie9c9af553fca5416(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v410, v391, v328, splat(v420 as u32));
													v424 = bsl_r(v410, add_r(v328, splat(1u32 as u32)), v328);
													v400 = v424;
													break 'b47;
												}
											} else {
												v400 = v328;
												break 'b47;
											}
										}
										'b62: {
											v402 = lt64s(splat64((0i64 as i64) as u64), v306);
											v403 = and_r(v335, v402);
											v404 = any(&v403);
											if v404 {
												(v447, v448) = (v403, splat(0u32 as u32));
												'l61: loop {
													'b75: {
														v449 = any(&v447);
														if v449 {
															v464 = clt_r(v448, v223);
															v465 = and_r(v447, v464);
															v466 = any(&v465);
															if v466 {
																v469 = (words1(v448)[first(&v465)] as u32);
																v470 = i2b192c62b250a168(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v465, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v469);
																i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v465, v391, v400, v448, v470);
																v472 = bic_r(v465, v334);
																v473 = any(&v472);
																if v473 {
																	v477 = bsl_r(v472, add_r(v448, splat(1u32 as u32)), v448);
																	(v447, v448) = (v472, v477);
																	continue 'l61;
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
													v451 = bic_r(v403, v334);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v451, v391, v400, v223, v306);
													v454 = lda_u64(add64(v391, splat64(600u64 as u64)), v451);
													sta_u32(add64(v391, add64(v454, cat_w(mul_r(splat(4u32 as u32), v400), R([vdupq_n_u32(0); 1])))), v451, splat((1i64 as i32) as u32));
													ie9c9af553fca5416(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v451, v391, v400, splat((1i64 as i32) as u32));
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										v445 = orr_r(v334, v335);
										v286 = v445;
										break 'b21;
									} else {
										v286 = v334;
										break 'b21;
									}
								} else {
									v286 = v281;
									break 'b21;
								}
							} else {
								v286 = v205;
								break 'b21;
							}
						}
						v287 = bic_r(v206, v286);
						v288 = any(&v287);
						if v288 {
							v481 = ceq_r(v219, splat(268435455u32 as u32));
							v482 = and_r(v287, v481);
							v483 = orr_r(v286, v482);
							v484 = bic_r(v287, v483);
							v485 = any(&v484);
							if v485 {
								'b41: {
									v488 = lda_u32(v170, v484);
									v495 = lda_u32(add64(v166, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v488, v120), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v484);
									v497 = v495;
									v498 = v267;
									v499 = and_r(v484, v498);
									v500 = fla(cx.fp as u64 + 23584, 48);
									v501 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
									v503 = and_r(v267, cne_r(v501, splat(0u32 as u32)));
									v504 = v503;
									v505 = and_r(v484, v504);
									v506 = any(&v505);
									if v506 {
										v509 = fla(cx.fp as u64 + 27392, 128);
										v510 = i1dfea0e7e059bd3a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v505, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v509);
										break 'b41;
									} else {
										break 'b41;
									}
								}
								'b57: {
									v513 = v497;
									v515 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v513.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v516 = and_r(v484, v515);
									v517 = any(&v516);
									if v517 {
										'b63: {
											v519 = lda_u32(v225, v516);
											v520 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v516, v78, v519);
											v521 = i20d392265146014c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v516, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v192);
											v522 = mul_r(splat(8u32 as u32), v219);
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, v192);
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, v521);
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(0u32 as u32));
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(268435455u32 as u32));
											v551 = add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
											v552 = and_r(v516, v504);
											v553 = bic_r(v516, v504);
											v554 = any(&v552);
											if v554 {
												v561 = mul_r(splat(8u32 as u32), v192);
												v567 = lda_u32(add64(v163, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v561, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v552);
												v573 = lda_u32(add64(v163, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v561, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v552);
												v575 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v552, v78, v567, v521, sub_r(v573, splat(1u32 as u32)));
												v576 = lo::<1, 2>(v575);
												v579 = v576;
												break 'b63;
											} else {
												v579 = splat(v43 as u32);
												break 'b63;
											}
										}
										'b76: {
											sta_u32(v551, v516, bsl_r(v553, splat(0u32 as u32), v579));
											v586 = add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
											sta_u32(v586, v516, bsl_r(v553, splat(0u32 as u32), splat(1u32 as u32)));
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(0u32 as u32));
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(0u32 as u32));
											if v554 {
												v602 = lda_u32(v228, v552);
												v603 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v552, v78, v602);
												v604 = fla(cx.fp as u64 + 27392, 128);
												v606 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												i0d54ebe099b31d2d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v552, splat64(v78 as u64), v163, v224, v603, v194, v604, v223, splat(if false { u32::MAX } else { 0 }), orr_r(v606, add_r(v219, splat(1u32 as u32))));
												break 'b76;
											} else {
												break 'b76;
											}
										}
										v612 = orr_r(v483, v516);
										v557 = v612;
										break 'b57;
									} else {
										v557 = v483;
										break 'b57;
									}
								}
								v558 = bic_r(v484, v557);
								v559 = any(&v558);
								if v559 {
									v618 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(5u32 as u32), v194), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v558);
									v619 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v558, v78, v618);
									(v622, v623) = (v558, splat(0u32 as u32));
									'l72: loop {
										'b83: {
											v624 = any(&v622);
											if v624 {
												v631 = clt_r(v623, v223);
												v632 = and_r(v622, v631);
												v633 = any(&v632);
												if v633 {
													v636 = (words1(v623)[first(&v632)] as u32);
													v637 = i2b192c62b250a168(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v632, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v636);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v632, v619, v219, v623, v637);
													v639 = bic_r(v632, v557);
													v640 = any(&v639);
													if v640 {
														v644 = bsl_r(v639, add_r(v623, splat(1u32 as u32)), v623);
														(v622, v623) = (v639, v644);
														continue 'l72;
													} else {
														break 'b83;
													}
												} else {
													break 'b83;
												}
											} else {
												break 'b83;
											}
										}
										'b88: {
											v626 = and_r(v558, v498);
											v627 = bic_r(v558, v498);
											v628 = any(&v626);
											if v628 {
												v647 = (words1(v188)[first(&v626)] as u32);
												v648 = (words1(v190)[first(&v626)] as u32);
												v649 = icc7f4f4b1f205633(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v154, v163, v166, v120, v647, v648);
												v650 = i6cc983606bc636df(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v169, v120, v218, v649, v647, v648);
												v653 = v650;
												break 'b88;
											} else {
												v653 = splat(v43 as u32);
												break 'b88;
											}
										}
										'b91: {
											v654 = bsl_r(v627, splat(4294967295u32 as u32), v653);
											if v628 {
												v662 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v654), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v626);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v619, v219, v223, cat_w(sub_r(splat(4294967295u32 as u32), v662), R([vdupq_n_u32(0); 1])));
												break 'b91;
											} else {
												break 'b91;
											}
										}
										'b94: {
											v668 = v513;
											v670 = lda_u64(add64(v619, splat64(600u64 as u64)), v558);
											v675 = add64(v619, add64(v670, cat_w(mul_r(splat(4u32 as u32), v219), R([vdupq_n_u32(0); 1]))));
											v676 = v668;
											sta_u32(v675, v558, v676);
											ie9c9af553fca5416(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v558, v619, v219, v676);
											v679 = and_r(v558, v504);
											v680 = any(&v679);
											if v680 {
												v682 = lda_u32(v228, v679);
												v683 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, v78, v682);
												v684 = fla(cx.fp as u64 + 27392, 128);
												v685 = i20d392265146014c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v192);
												v686 = cne_r(v685, splat(4294967295u32 as u32));
												v687 = R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												i0d54ebe099b31d2d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, splat64(v78 as u64), v163, v224, v683, v194, v684, v223, v686, orr_r(v687, add_r(v219, splat(1u32 as u32))));
												break 'b94;
											} else {
												break 'b94;
											}
										}
										v695 = and_r(v503, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v513.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v696 = and_r(v558, v695);
										v697 = any(&v696);
										if v697 {
											v699 = lda_u32(v228, v696);
											v700 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v696, v78, v699);
											v701 = lda_u32(v225, v696);
											v702 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v696, v78, v701);
											v704 = lda_u32(add64(v702, splat64(360u64 as u64)), v696);
											ib5bd39bcad519a13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v696, v700, v704, v194, v619, v219);
											return ;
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
					} else {
						return ;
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
	} else {
		i22e08dc87e90e747(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v72, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `ic_data`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67c9e58c44ecfbae(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `semi_change_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67e4f029bb15c4b4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_seed_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67e74911f573232d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v17: R<1>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v95: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v198: u64;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v243: u64;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v240: R<1>;
	v17 = k;
	v60 = (l64(a3)[first(&v17)] as u64);
	v62 = eq64(a3, splat64(v60 as u64));
	v63 = bic_r(v17, v62);
	v64 = any(&v63);
	if v64 {
		v66 = (cx.fp as u64 + 7936);
		v67 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v69 = (cx.fp as u64 + 39424);
		{ let f = [(v69 as u64); 16]; core::ptr::copy(f[first(&v17)] as *const u8, (v67 as u64) as *mut u8, 176); }
		{ let f = [(v67 as u64); 16]; core::ptr::copy(f[first(&v17)] as *const u8, (v66 as u64) as *mut u8, 176); }
		v72 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v17, a5, a3, a27);
		v74 = ceq_r(v72, splat(4294967295u32 as u32));
		v75 = and_r(v17, v74);
		v76 = bic_r(v17, v75);
		v77 = any(&v76);
		if v77 {
			'b7: {
				v81 = (words1(v72)[first(&v76)] as u32);
				v82 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v76, a5, a3, v81);
				v84 = lda_u32(add64(a3, splat64(12u64 as u64)), v76);
				v89 = bsl_w(v76, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v72, v84), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v91 = lda_u32(add64(a3, splat64(16u64 as u64)), v76);
				v95 = bsl_w(v76, add64(splat64(a2 as u64), cat_w(mul_r(v72, v91), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v101 = mul64(cat_w(mul_r(v72, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v103 = bsl_w(v76, add64(splat64(a4 as u64), v101), splat64(a4 as u64));
				v105 = bsl_w(v76, add64(splat64(a5 as u64), v101), splat64(a5 as u64));
				v108 = add_r(mul_r(sub_r(splat(a27 as u32), v82), splat(16u32 as u32)), a28);
				v109 = lda_u32(a3, v76);
				v114 = lda_u32(add64(v103, mul64(cat_w(add_r(splat(0u32 as u32), v109), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v76);
				v115 = cge_r(v108, v114);
				v116 = v115;
				v117 = bic_r(v76, v116);
				v118 = any(&v117);
				if v118 {
					v122 = lda_u32(add64(v105, splat64(360u64 as u64)), v117);
					v123 = cne_r(v122, splat(0u32 as u32));
					v124 = v123;
					v125 = bic_r(v117, v124);
					v127 = lda_u32(add64(v105, splat64(364u64 as u64)), v125);
					v130 = bsl_r(v117, orr_r(v123, cne_r(v127, splat(0u32 as u32))), v115);
					v133 = v130;
					break 'b7;
				} else {
					v133 = v115;
					break 'b7;
				}
			}
			v134 = v133;
			v135 = and_r(v76, v134);
			v136 = orr_r(v75, v135);
			v137 = bic_r(v76, v136);
			v138 = any(&v137);
			if v138 {
				'b13: {
					v141 = lda_u32(add64(v89, splat64(12u64 as u64)), v137);
					v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, v66, v141);
					v144 = lda_u32(add64(v95, splat64(4u64 as u64)), v137);
					v146 = cne_r(v144, splat(0u32 as u32));
					v147 = and_r(v137, v146);
					v148 = any(&v147);
					if v148 {
						sta_u32(add64(v142, splat64(320u64 as u64)), v147, splat(0u32 as u32));
						sta_u32(add64(v142, splat64(324u64 as u64)), v147, splat(0u32 as u32));
						sta_u64(add64(v142, splat64(328u64 as u64)), v147, splat64(0u64 as u64));
						sta_u64(add64(v142, splat64(336u64 as u64)), v147, splat64(0u64 as u64));
						sta_u64(add64(v142, splat64(344u64 as u64)), v147, splat64(0u64 as u64));
						v161 = add64(v142, splat64(352u64 as u64));
						v163 = lda_u32(add64(v95, splat64(12u64 as u64)), v147);
						v165 = cne_r(v163, splat(0u32 as u32));
						v166 = bic_r(v147, v165);
						sta_u32(v161, v147, bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)));
						sta_u32(add64(v142, splat64(356u64 as u64)), v147, splat(0u32 as u32));
						sta_u32(add64(v142, splat64(360u64 as u64)), v147, splat(0u32 as u32));
						v173 = add64(v142, splat64(364u64 as u64));
						v175 = lda_u32(add64(v95, splat64(8u64 as u64)), v147);
						v177 = ceq_r(v175, splat(1u32 as u32));
						v178 = bic_r(v147, v177);
						sta_u32(v173, v147, bsl_r(v178, splat(1u32 as u32), splat(0u32 as u32)));
						sta_u32(add64(v142, splat64(368u64 as u64)), v147, splat(0u32 as u32));
						sta_u32(add64(v142, splat64(372u64 as u64)), v147, splat(0u32 as u32));
						(v220, v221) = (v147, splat(0u32 as u32));
						'l12: loop {
							v222 = any(&v220);
							if v222 {
								v225 = clt_r(v221, splat(16u32 as u32));
								v226 = and_r(v220, v225);
								v227 = any(&v226);
								if v227 {
									sta_u32(add64(v142, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v221)), R([vdupq_n_u32(0); 1]))), v226, splat(0u32 as u32));
									v235 = bic_r(v226, v136);
									v236 = any(&v235);
									if v236 {
										v240 = bsl_r(v235, add_r(v221, splat(1u32 as u32)), v221);
										(v220, v221) = (v235, v240);
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v188 = lda_u32(add64(v89, splat64(0u64 as u64)), v137);
				v189 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, v66, v188);
				v191 = lda_u32(add64(v95, splat64(8u64 as u64)), v137);
				v193 = lda_u32(add64(v89, splat64(4u64 as u64)), v137);
				v194 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, v66, v193);
				v196 = lda_u32(add64(v89, splat64(20u64 as u64)), v137);
				v197 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, v66, v196);
				v198 = (l64(v189)[first(&v137)] as u64);
				v199 = (l64(v194)[first(&v137)] as u64);
				v200 = (l64(v142)[first(&v137)] as u64);
				v201 = (l64(v197)[first(&v137)] as u64);
				v202 = (words1(v191)[first(&v137)] as u32);
				v203 = id13e494baf48569e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, v198, v199, v200, v201, v202);
				v205 = lda_u32(add64(v189, splat64(496u64 as u64)), v137);
				v206 = add_r(splat(4u32 as u32), v205);
				v210 = cat_w(add_r(splat(384u32 as u32), mul_r(mul_r(splat(4u32 as u32), v206), splat(v203 as u32))), R([vdupq_n_u32(0); 1]));
				v211 = (l64(v105)[first(&v137)] as u64);
				v212 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v137, v211, 2u32, v210);
				v214 = ceq_r(v212, R([vdupq_n_u32(0); 1]));
				v215 = and_r(v137, v214);
				v216 = orr_r(v136, v215);
				v217 = bic_r(v137, v216);
				v218 = any(&v217);
				if v218 {
					v243 = (l64(v105)[first(&v217)] as u64);
					v244 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v217, v243, 4u32, splat64(384u64 as u64));
					v246 = ceq_r(v244, R([vdupq_n_u32(0); 1]));
					v247 = and_r(v217, v246);
					v248 = orr_r(v216, v247);
					v249 = bic_r(v217, v248);
					v250 = any(&v249);
					if v250 {
						v254 = lda_u32(add64(v89, splat64(8u64 as u64)), v249);
						v255 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v249, v66, v254);
						v257 = lda_u32(add64(v89, splat64(16u64 as u64)), v249);
						v258 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v249, v66, v257);
						sta_u32(add64(v255, splat64(320u64 as u64)), v249, splat(v203 as u32));
						sta_u32(add64(v255, splat64(324u64 as u64)), v249, v206);
						sta_u32(add64(v258, splat64(320u64 as u64)), v249, splat(0u32 as u32));
						sta_u32(add64(v258, splat64(324u64 as u64)), v249, v206);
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
		} else {
			return ;
		}
	} else {
		i3d08984a53a67935(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v17, a0, a1, a2, v60, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i683ec206abc36246(cx: Cx) {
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
	i2b6f49ffd0530cac(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

